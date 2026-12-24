//! The command as someone uses it.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Place(PathBuf);
impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(arguments: &[&Path]) -> Output {
    let program = env!("CARGO_BIN_EXE_analytify-legacy");
    Command::new(program).args(arguments).output().unwrap()
}

#[test]
fn it_counts_first_and_writes_only_when_asked() {
    let place = Place(std::env::temp_dir().join(format!("legacy-{}", std::process::id())));
    fs::create_dir_all(&place.0).unwrap();
    let old = place.0.join("old.jsonl");
    let archive = place.0.join("analytify-1.json");
    let rows = [
        r#"{"row":"account","account":"secret-name","today":"2026-05-09"}"#,
        r#"{"row":"play","account":"secret-name","song":"a","utc_ms":1777788000000,"offset":120}"#,
        r#"{"row":"item","item":{"kind":"song","id":"a","title":"Uferlicht","artists":[],"seconds":1,"explicit":false}}"#,
    ];
    fs::write(&old, rows.join("\n")).unwrap();

    let counted = run(&[&old]);
    assert!(counted.status.success());
    let shown = String::from_utf8(counted.stdout).unwrap();
    assert!(shown.contains("plays: 1"));
    assert!(!shown.contains("secret") && !shown.contains("Uferlicht"));
    assert!(!archive.exists());

    assert!(run(&[&old, &place.0]).status.success());
    let text = fs::read_to_string(&archive).unwrap();
    assert_eq!(
        analytify_storage::Archive::parse(&text)
            .unwrap()
            .plays
            .len(),
        1
    );
    #[cfg(unix)]
    {
        let mode =
            std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&archive).unwrap().permissions());
        assert_eq!(mode & 0o077, 0, "nobody else may read it");
    }
    // An earlier result is never replaced.
    assert!(!run(&[&old, &place.0]).status.success());
    assert!(!run(&[]).status.success());
    assert!(!run(&[&place.0.join("missing")]).status.success());
}
