//! `deploy/server.sh` brings the server from GitHub to its computer, and `deploy/old-data.sh` the
//! data of the previous Analytify.
//!
//! `ssh`, `curl` and `psql` are made up. Commands for the server run on this computer instead.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

const SSH: &str = r#"#!/usr/bin/env bash
case "${*: -1}" in
  *import.sh) cat > imported; echo "New: 1 plays" ;;
  *) TMPDIR=$PWD/server bash -c "${*: -1}" ;;
esac
"#;
/// Answers like a server that knows nobody, or not at all.
const CURL: &str = r#"#!/usr/bin/env bash
[[ -z "${SILENT:-}" ]] || exit 7
printf '{"error":"signed-out"}'
"#;
/// The database answers at the second address, breaks off or refuses.
const PSQL: &str = r#"#!/usr/bin/env bash
[[ "$PGPASSWORD" == hidden && "$1" == *aws-1-* ]] || { echo "secret address" >&2; exit 2; }
echo "Uferlicht"
exit "${BREAKS_OFF:-0}"
"#;

fn computer(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sync-online-{name}"));
    let _ = fs::remove_dir_all(&folder);
    for inside in ["bin", "server", "package", "temporary"] {
        fs::create_dir_all(folder.join(inside)).unwrap();
    }
    let sleep = "#!/bin/sh\n";
    for (tool, text) in [
        ("ssh", SSH),
        ("curl", CURL),
        ("psql", PSQL),
        ("sleep", sleep),
    ] {
        let tool = folder.join("bin").join(tool);
        fs::write(&tool, text).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let script = "echo yes > \"$(dirname \"$0\")/../../installed\"\n";
    fs::write(folder.join("package/on-server.sh"), script).unwrap();
    folder
}

fn run(folder: &Path, script: &str, arguments: &[&str], set: (&str, &str)) -> Output {
    let path = std::env::var("PATH").unwrap();
    Command::new("bash")
        .arg(format!("{ROOT}/deploy/{script}"))
        .args(arguments)
        .current_dir(folder)
        .env("PATH", format!("{}:{path}", folder.join("bin").display()))
        .env("TMPDIR", folder.join("temporary"))
        .envs([("SSH_KEY", "x"), ("HOST_KEYS", "x"), ("DEPLOY_USER", "x")])
        .env("DATABASE_PASSWORD", "hidden")
        .env(set.0, set.1)
        .output()
        .unwrap()
}

#[test]
fn the_server_is_installed_and_has_to_answer_from_outside() {
    let folder = computer("fine");
    let output = run(&folder, "server.sh", &["package"], ("SILENT", ""));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(folder.join("installed")).unwrap(),
        "yes\n"
    );
    let output = run(&folder, "server.sh", &["package"], ("SILENT", "yes"));
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn old_data_goes_straight_to_the_server_and_only_counts_are_shown() {
    let folder = computer("old");
    let output = run(&folder, "old-data.sh", &[], ("SILENT", ""));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(folder.join("imported")).unwrap(),
        "Uferlicht\n"
    );
    let said = format!("{output:?}");
    assert!(
        said.contains("New: 1 plays") && !said.contains("Uferlicht"),
        "{said}"
    );
    assert_eq!(fs::read_dir(folder.join("temporary")).unwrap().count(), 0);
}

#[test]
fn half_an_export_is_not_imported() {
    for set in [("BREAKS_OFF", "1"), ("DATABASE_PASSWORD", "wrong")] {
        let folder = computer(set.1);
        let output = run(&folder, "old-data.sh", &[], set);
        assert!(!output.status.success(), "{output:?}");
        assert!(!folder.join("imported").exists());
        assert!(
            !format!("{output:?}").contains("secret address"),
            "{output:?}"
        );
        assert_eq!(fs::read_dir(folder.join("temporary")).unwrap().count(), 0);
    }
}
