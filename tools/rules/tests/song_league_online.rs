//! `deploy/song-league.sh` brings the package from GitHub to the server.
//!
//! `ssh`, `curl` and `getent` are made up. Commands for the server run on this computer instead.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

const SSH: &str =
    "#!/usr/bin/env bash\necho called >> ssh-called\nTMPDIR=$PWD/server bash -c \"${*: -1}\"\n";
const GETENT: &str = r#"#!/usr/bin/env bash
case "$2" in
  analytify.dynv6.net) echo "192.0.2.1 STREAM" ;;
  league.example) echo "192.0.2.1 STREAM" ;;
  elsewhere.example) echo "192.0.2.9 STREAM" ;;
  *) exit 2 ;;
esac
"#;
/// Answers like a server that knows nobody, or not at all.
const CURL: &str = r#"#!/usr/bin/env bash
[[ -z "${SILENT:-}" ]] || exit 7
printf '{"error":"signed-out"}'
"#;

fn computer(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("league-online-{name}"));
    let _ = fs::remove_dir_all(&folder);
    for inside in ["bin", "server", "package"] {
        fs::create_dir_all(folder.join(inside)).unwrap();
    }
    for (tool, text) in [
        ("ssh", SSH),
        ("getent", GETENT),
        ("curl", CURL),
        ("sleep", "#!/bin/sh\n"),
    ] {
        let tool = folder.join("bin").join(tool);
        fs::write(&tool, text).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let script = "echo \"$1\" > \"$(dirname \"$0\")/../../installed\"\n";
    fs::write(folder.join("package/on-server.sh"), script).unwrap();
    folder
}

fn run(folder: &Path, address: &str, silent: &str) -> Output {
    let path = std::env::var("PATH").unwrap();
    Command::new("bash")
        .arg(format!("{ROOT}/deploy/song-league.sh"))
        .arg("package")
        .current_dir(folder)
        .env("PATH", format!("{}:{path}", folder.join("bin").display()))
        .env("ADDRESS", address)
        .env("SILENT", silent)
        .envs([("SSH_KEY", "x"), ("HOST_KEYS", "x"), ("DEPLOY_USER", "x")])
        .output()
        .unwrap()
}

#[test]
fn the_package_is_installed_at_its_address() {
    let folder = computer("fine");
    let output = run(&folder, "league.example", "");
    assert!(output.status.success(), "{output:?}");
    let installed = fs::read_to_string(folder.join("installed")).unwrap();
    assert_eq!(installed, "league.example\n");
}

#[test]
fn an_address_that_leads_elsewhere_changes_nothing() {
    let folder = computer("elsewhere");
    for address in [
        "elsewhere.example",
        "nowhere.example",
        "",
        "x';touch y;'.z",
        "analytify.dynv6.net",
    ] {
        let output = run(&folder, address, "");
        assert!(!output.status.success(), "{address}");
        assert!(!folder.join("ssh-called").exists(), "{address}");
        // The log is public.
        assert!(!format!("{output:?}").contains("192.0.2."), "{output:?}");
    }
}

#[test]
fn a_league_that_does_not_answer_from_outside_is_a_problem() {
    let output = run(&computer("silent"), "league.example", "yes");
    assert!(!output.status.success(), "{output:?}");
}

/// Building runs a lot of other code, so only the last job holds the key of the server.
#[test]
fn only_the_installation_holds_the_key_and_it_starts_by_hand() {
    let text = fs::read_to_string(format!("{ROOT}/.github/workflows/song-league.yml")).unwrap();
    let (before, install) = text.split_once("\n  install:\n").unwrap();
    assert!(!before.contains("secrets.") && !before.contains("environment:"));
    assert!(before.contains("workflow_dispatch:"));
    assert!(!before.contains("push:") && !before.contains("schedule:"));
    assert!(install.contains("needs: [checks, quality, server, app]"));
    assert!(install.contains("if: github.ref == 'refs/heads/main'"));
    assert!(install.contains("environment: production"));
    assert!(install.contains("persist-credentials: false"));
}
