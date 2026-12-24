//! `deploy/web.sh` publishes the website and goes back to the previous version.
//!
//! `ssh` and `curl` are made up. Commands for the server run in a folder of this computer instead.

use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/web.sh");
const COMMIT: &str = "0123456789012345678901234567890123456789";
const NEW: &str = "web-0123456789012345678901234567890123456789-7-1";
const OLD: &str = "web-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-6-1";

/// The last argument of `ssh` is the command. The one that sets up the server is left out.
const SSH: &str = r#"#!/usr/bin/env bash
if [[ "${*: -2}" == "bash -s" ]]; then cat > /dev/null; else bash -c "${*: -1}"; fi
"#;

/// Answers with what is live. With `BROKEN` the new version never answers.
const CURL: &str = r#"#!/usr/bin/env bash
address=${*: -1}; file=${address#https://*/}; file=${file%%\?*}
if [[ "$*" == *-fsSI* ]]; then echo "Content-Security-Policy: script-src 'wasm-unsafe-eval'"; exit; fi
if [[ -n "${BROKEN:-}" && "$file" == version.json ]]; then exit 22; fi
if [[ -f "$TARGET/$file" ]]; then cat "$TARGET/$file"; else cat "$TARGET/index.html"; fi
"#;

struct Server(PathBuf);

impl Server {
    /// A server with an older version online and a new build that waits next to it.
    fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("website-{name}"));
        let _ = fs::remove_dir_all(&folder);
        let old = folder.join("analytify-releases").join(OLD);
        for inside in [&folder.join("bin"), &old, &folder.join("build/assets")] {
            fs::create_dir_all(inside).unwrap();
        }
        let page = "<title>Analytify</title>";
        fs::write(old.join("index.html"), page).unwrap();
        fs::write(folder.join("build/index.html"), page).unwrap();
        fs::write(folder.join("build/assets/app.wasm"), "program").unwrap();
        for (tool, text) in [("ssh", SSH), ("curl", CURL), ("sleep", "#!/bin/sh\n")] {
            let tool = folder.join("bin").join(tool);
            fs::write(&tool, text).unwrap();
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        }
        symlink(&old, folder.join("live")).unwrap();
        Self(folder)
    }

    fn run(&self, arguments: &[&str], broken: &str) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new("bash")
            .arg(SCRIPT)
            .args(arguments)
            .current_dir(&self.0)
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .env("TARGET", self.0.join("live"))
            .env("BROKEN", broken)
            .env("GITHUB_OUTPUT", self.0.join("output"))
            .env("GITHUB_SHA", COMMIT)
            .env("GITHUB_RUN_ID", "7")
            .env("GITHUB_RUN_ATTEMPT", "1")
            .envs([("SSH_KEY", "x"), ("HOST_KEYS", "x"), ("DEPLOY_USER", "x")])
            .output()
            .unwrap()
    }

    /// The name of the version that visitors get.
    fn live(&self) -> String {
        let live = fs::read_link(self.0.join("live")).unwrap();
        live.file_name().unwrap().to_str().unwrap().into()
    }
}

#[test]
fn a_new_version_goes_online_and_names_the_previous_one() {
    let server = Server::new("new");
    let output = server.run(&["build"], "");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(server.live(), NEW);
    let said = fs::read_to_string(server.0.join("output")).unwrap();
    assert_eq!(said, format!("previous={OLD}\n"));
}

#[test]
fn a_version_that_does_not_answer_goes_offline_again() {
    let server = Server::new("silent");
    assert!(!server.run(&["build"], "yes").status.success());
    assert_eq!(server.live(), OLD);
}

#[test]
fn the_previous_version_can_come_back_later() {
    let server = Server::new("back");
    assert!(server.run(&["build"], "").status.success());
    let output = server.run(&["--back", OLD], "");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(server.live(), OLD);
}

#[test]
fn only_a_version_that_exists_comes_back() {
    let server = Server::new("unknown");
    assert!(server.run(&["build"], "").status.success());
    let missing = OLD.replace('a', "b");
    let outside = format!("../{OLD}");
    for name in ["", "x", "$(touch gone)", &outside, &missing] {
        let output = server.run(&["--back", name], "");
        assert!(!output.status.success(), "{name}: {output:?}");
        assert_eq!(server.live(), NEW, "{name}");
    }
    assert!(!server.0.join("gone").exists());
}

/// Someone else published in the meantime. Their version must stay.
#[test]
fn going_back_never_replaces_a_newer_version() {
    let server = Server::new("newer");
    assert!(server.run(&["build"], "").status.success());
    let newer = NEW.replace("-7-1", "-8-1");
    let folder = server.0.join("analytify-releases").join(&newer);
    fs::create_dir(&folder).unwrap();
    fs::remove_file(server.0.join("live")).unwrap();
    symlink(&folder, server.0.join("live")).unwrap();
    assert!(!server.run(&["--back", OLD], "").status.success());
    assert_eq!(server.live(), newer);
}
