//! `deploy/system-notices.sh` adds the copyright files of the system libraries to the AppImage.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../deploy/system-notices.sh"
);

/// A made-up system in which `dpkg-query` knows who brings along `libone.so.1`.
fn system(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("notices-{name}"));
    let _ = fs::remove_dir_all(&folder);
    for inside in ["app/usr/lib/deeper", "docs/one", "docs/two", "bin"] {
        fs::create_dir_all(folder.join(inside)).unwrap();
    }
    fs::write(folder.join("docs/one/copyright"), "Ada").unwrap();
    fs::write(folder.join("docs/two/copyright"), "Bo").unwrap();
    let query = folder.join("bin/dpkg-query");
    fs::write(
        &query,
        r#"#!/usr/bin/env bash
case "$2" in
  */libone.so.1) echo "one:amd64, one:i386: /usr/lib/x86_64-linux-gnu/libone.so.1" ;;
  */libtwo.so) echo "two:amd64: /usr/lib/x86_64-linux-gnu/libtwo.so" ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&query, fs::Permissions::from_mode(0o755)).unwrap();
    folder
}

fn run(system: &Path) -> (bool, String) {
    let path = format!(
        "{}:{}",
        system.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new("bash")
        .arg(SCRIPT)
        .arg(system.join("app"))
        .env("PATH", path)
        .env("DOCS", system.join("docs"))
        .output()
        .unwrap();
    let said = String::from_utf8(output.stderr).unwrap();
    (output.status.success(), said)
}

#[test]
fn every_library_brings_its_copyright_file() {
    let system = system("all");
    fs::write(system.join("app/usr/lib/libone.so.1"), "").unwrap();
    fs::write(system.join("app/usr/lib/deeper/libtwo.so"), "").unwrap();
    assert_eq!(run(&system), (true, String::new()));
    let copied = |name: &str| {
        let file = format!("app/usr/share/doc/{name}/copyright");
        fs::read_to_string(system.join(file)).unwrap()
    };
    assert_eq!((copied("one"), copied("two")), ("Ada".into(), "Bo".into()));
}

#[test]
fn a_library_without_a_copyright_file_stops_the_package() {
    let system = system("unknown");
    fs::write(system.join("app/usr/lib/libone.so.1"), "").unwrap();
    fs::write(system.join("app/usr/lib/libstranger.so.3"), "").unwrap();
    let (passed, said) = run(&system);
    assert!(!passed);
    assert!(said.contains("libstranger.so.3"), "{said}");

    fs::remove_file(system.join("app/usr/lib/libstranger.so.3")).unwrap();
    fs::remove_file(system.join("docs/one/copyright")).unwrap();
    let (passed, said) = run(&system);
    assert!(!passed);
    assert!(said.contains("libone.so.1"), "{said}");
}

#[test]
fn an_app_without_any_library_is_a_mistake() {
    assert!(!run(&system("empty")).0);
}
