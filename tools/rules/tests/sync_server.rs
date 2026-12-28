//! `deploy/server/install.sh` sets up the server for sync and collecting next to the website.
//!
//! It works in a folder of this computer. Programs that would change the system only write down
//! that they were called.

use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

const CALLED: &str = r#"#!/usr/bin/env bash
echo "$(basename "$0") $*" >> "$ROOT/called"
case "$(basename "$0")" in
  id) exit 1 ;;
  systemctl) [[ "$1" != is-active || -z "${STOPPED:-}" ]] ;;
  nginx) [[ -z "${BAD_NGINX:-}" ]] || ! grep -q "analytify-server" "$ROOT/etc/nginx/sites-available/website" ;;
  uname) echo aarch64 ;;
  sudo) [[ "$1" == -n ]] && "${@:2}" ;;
  runuser) cat >> "$ROOT/imported"; [[ -z "${BAD_IMPORT:-}" ]] ;;
  curl) ! grep -q "${BROKEN:-nothing}" "$ROOT/opt/analytify-server/server" ;;
esac
"#;

/// What Certbot makes of a website.
const SITE: &str = "server {
    server_name analytify.dynv6.net;
    root /home/website;
    location / {
        try_files $uri /index.html;
    }
    listen 443 ssl; # managed by Certbot
}
server {
    if ($host = analytify.dynv6.net) {
        return 301 https://$host$request_uri;
    }
    listen 80;
    server_name analytify.dynv6.net;
    return 404;
}
";
const LINE: &str = "    include /etc/nginx/snippets/analytify-server.conf;\n";

struct Computer(PathBuf);

impl Computer {
    fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sync-{name}"));
        let _ = fs::remove_dir_all(&folder);
        for inside in [
            "bin",
            "etc/nginx/sites-available",
            "etc/nginx/sites-enabled",
        ] {
            fs::create_dir_all(folder.join(inside)).unwrap();
        }
        let tools = [
            "id",
            "useradd",
            "systemctl",
            "nginx",
            "curl",
            "sleep",
            "runuser",
            "uname",
            "sudo",
        ];
        for tool in tools {
            let tool = folder.join("bin").join(tool);
            fs::write(&tool, CALLED).unwrap();
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let computer = Self(folder);
        computer.site("website", SITE);
        computer.site("other", "server {\n    server_name other.example;\n}\n");
        computer
    }

    fn site(&self, name: &str, text: &str) {
        let nginx = self.0.join("etc/nginx");
        fs::write(nginx.join("sites-available").join(name), text).unwrap();
        let link = nginx.join("sites-enabled").join(name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(format!("../sites-available/{name}"), link).unwrap();
    }

    fn package(&self, version: &str) -> PathBuf {
        let package = self.0.join(format!("package-{version}"));
        fs::create_dir_all(&package).unwrap();
        for file in fs::read_dir(format!("{ROOT}/deploy/server")).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), package.join(file.file_name())).unwrap();
        }
        fs::write(package.join("server"), version).unwrap();
        package
    }

    fn run(&self, script: &Path, input: &str, set: (&str, &str)) -> Output {
        let path = std::env::var("PATH").unwrap();
        let mut child = Command::new("bash")
            .arg(script)
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .env("ROOT", &self.0)
            .env(set.0, set.1)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A script that needs no input may end before it is written.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        child.wait_with_output().unwrap()
    }

    fn install(&self, version: &str, set: (&str, &str)) -> Output {
        self.run(&self.package(version).join("install.sh"), "", set)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap_or_else(|_| panic!("no {file}"))
    }
    fn website(&self) -> String {
        self.read("etc/nginx/sites-enabled/website")
    }
}

const FINE: (&str, &str) = ("BROKEN", "");

#[test]
fn the_first_installation_leaves_the_website_as_it_was_and_adds_the_api() {
    let computer = Computer::new("first");
    let output = computer.install("one", FINE);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(computer.read("opt/analytify-server/server"), "one");
    assert_eq!(computer.website().replace(LINE, ""), SITE);
    assert_eq!(computer.website().matches(LINE).count(), 2);
    assert!(
        !computer
            .read("etc/nginx/sites-enabled/other")
            .contains("include")
    );
    let api = computer.read("etc/nginx/snippets/analytify-server.conf");
    assert!(api.contains("location ^~ /api/"), "{api}");
    assert!(api.contains("proxy_pass http://127.0.0.1:8091;"), "{api}");
    // Keys must not travel unencrypted or end up in a log.
    assert!(api.contains("if ($scheme != https)"), "{api}");
    assert!(api.contains("access_log off;"), "{api}");
    assert!(
        computer
            .read("etc/nginx/conf.d/analytify-server.conf")
            .contains("limit_req_zone")
    );
    let called = computer.read("called");
    for line in [
        "useradd --system",
        "systemctl enable --quiet analytify-server.service analytify-server-backup.timer",
        "systemctl restart analytify-server.service",
        "systemctl reload nginx",
    ] {
        assert!(called.contains(line), "{line} in {called}");
    }
    // The service of the previous Analytify keeps running.
    assert!(!called.contains("analytify-sync"), "{called}");
}

#[test]
fn an_update_changes_only_the_program() {
    let computer = Computer::new("update");
    assert!(computer.install("one", FINE).status.success());
    let settings = "ANALYTIFY_LISTEN=127.0.0.1:9123\n";
    fs::write(computer.0.join("etc/analytify-server.env"), settings).unwrap();
    let website = computer.website();
    assert!(computer.install("two", FINE).status.success());
    assert_eq!(computer.read("opt/analytify-server/server"), "two");
    assert_eq!(computer.read("etc/analytify-server.env"), settings);
    assert_eq!(computer.website(), website);
    let api = computer.read("etc/nginx/snippets/analytify-server.conf");
    assert!(api.contains("proxy_pass http://127.0.0.1:9123;"), "{api}");
    assert!(
        computer
            .read("called")
            .contains("http://127.0.0.1:9123/health")
    );
}

#[test]
fn a_version_that_does_not_answer_makes_way_for_the_one_before() {
    let computer = Computer::new("silent");
    let first = computer.install("zero", ("BROKEN", "zero"));
    assert!(!first.status.success());
    // Nobody is sent to a server that does not answer, and it does not start again and again.
    assert_eq!(computer.website(), SITE);
    let off =
        "systemctl disable --quiet --now analytify-server.service analytify-server-backup.timer";
    assert_eq!(computer.read("called").lines().last(), Some(off));
    assert!(!computer.0.join("opt/analytify-server/server").exists());
    assert!(computer.install("one", FINE).status.success());
    for problem in [("BROKEN", "two"), ("STOPPED", "yes")] {
        assert!(!computer.install("two", problem).status.success());
        assert_eq!(computer.read("opt/analytify-server/server"), "one");
    }
}

#[test]
fn a_problem_with_nginx_brings_the_website_back() {
    let computer = Computer::new("nginx");
    let output = computer.install("one", ("BAD_NGINX", "yes"));
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(computer.website(), SITE);
    assert!(
        !computer
            .0
            .join("etc/nginx/snippets/analytify-server.conf")
            .exists()
    );
    assert!(
        !computer
            .0
            .join("etc/nginx/conf.d/analytify-server.conf")
            .exists()
    );
    assert!(!computer.read("called").contains("reload nginx"));
}

#[test]
fn an_unclear_website_is_left_alone() {
    for (name, second) in [("none", None), ("two", Some(SITE))] {
        let computer = Computer::new(&format!("website-{name}"));
        match second {
            Some(text) => computer.site("copy", text),
            None => computer.site("website", "server {\n}\n"),
        }
        let before = computer.website();
        let output = computer.install("one", FINE);
        assert!(!output.status.success(), "{name}: {output:?}");
        assert_eq!(computer.website(), before);
        assert!(!computer.0.join("opt").exists(), "{name}");
    }
}

#[test]
fn an_incomplete_package_changes_nothing() {
    let computer = Computer::new("incomplete");
    let package = computer.package("one");
    fs::remove_file(package.join("server")).unwrap();
    let output = computer.run(&package.join("install.sh"), "", FINE);
    assert!(!output.status.success());
    assert!(!computer.0.join("opt").exists() && !computer.0.join("called").exists());
}

#[test]
fn the_server_runs_again_after_an_import_whatever_happened() {
    for bad in ["", "yes"] {
        let computer = Computer::new(&format!("import{bad}"));
        let script = Path::new(ROOT).join("deploy/server/import.sh");
        let output = computer.run(&script, "old plays", ("BAD_IMPORT", bad));
        assert_eq!(output.status.success(), bad.is_empty());
        assert_eq!(computer.read("imported"), "old plays");
        let called = computer.read("called");
        let lines: Vec<_> = called.lines().collect();
        assert_eq!(lines[0], "systemctl stop analytify-server.service");
        assert!(
            lines[1].starts_with("runuser -u analytify-server"),
            "{called}"
        );
        assert_eq!(lines[2], "systemctl start analytify-server.service");
    }
}

/// Stands in for the server and only reads what is not broken.
const CHECK: &str = r#"#!/usr/bin/env bash
[[ "$1" == check ]] && ! grep -q broken "$2"
"#;

#[test]
fn a_copy_of_the_data_lasts_a_week_and_only_a_good_one_takes_its_place() {
    let computer = Computer::new("backup");
    let script = Path::new(ROOT).join("deploy/server/backup.sh");
    let run = || computer.run(&script, "", FINE).status.success();
    // Nobody is here yet, so there is nothing to copy.
    assert!(run());
    let home = computer.0.join("opt/analytify-server");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("server"), CHECK).unwrap();
    fs::set_permissions(home.join("server"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir_all(computer.0.join("var/lib/analytify-server")).unwrap();
    let copies = || {
        let copies = fs::read_dir(computer.0.join("var/backups/analytify-server")).unwrap();
        let mut copies: Vec<_> = copies.map(|copy| copy.unwrap().path()).collect();
        copies.sort();
        copies
    };
    let change =
        |text: &str| fs::write(computer.0.join("var/lib/analytify-server/data"), text).unwrap();
    for text in ["one", "two"] {
        change(text);
        assert!(run());
        // The name is the day of the week, so the eighth copy takes the place of the first.
        assert_eq!(copies().len(), 1, "{:?}", copies());
        assert_eq!(fs::read_to_string(&copies()[0]).unwrap(), text);
        let mode = fs::metadata(&copies()[0]).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
    // systemd then shows that the copy failed, and the damaged file is still there to be looked at.
    change("broken");
    assert!(!run());
    assert_eq!(fs::read_to_string(&copies()[0]).unwrap(), "two");
    assert!(copies()[1].ends_with("unchecked"));
    change("");
    assert!(!run());
    assert_eq!(fs::read_to_string(&copies()[0]).unwrap(), "two");
    change("three");
    assert!(run());
    assert_eq!(copies().len(), 1);
    assert_eq!(fs::read_to_string(&copies()[0]).unwrap(), "three");
}

#[test]
fn an_installation_through_github_takes_the_right_program_and_cleans_up() {
    let computer = Computer::new("github");
    let package = computer.package("one");
    fs::remove_file(package.join("server")).unwrap();
    fs::write(package.join("server-x86_64"), "wrong").unwrap();
    fs::write(package.join("server-aarch64"), "right").unwrap();
    let output = computer.run(&package.join("on-server.sh"), "", FINE);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(computer.read("opt/analytify-server/server"), "right");
    assert!(!package.exists());
}

fn workflow(name: &str) -> String {
    fs::read_to_string(format!("{ROOT}/.github/workflows/{name}.yml")).unwrap()
}

/// Building runs a lot of other code, so only the last job holds the key of the server.
#[test]
fn only_the_installation_holds_the_key_and_it_starts_by_hand() {
    let text = workflow("sync-server");
    let (before, install) = text.split_once("\n  install:\n").unwrap();
    assert!(!before.contains("secrets.") && !before.contains("environment:"));
    assert!(before.contains("workflow_dispatch:"));
    assert!(!before.contains("push:") && !before.contains("schedule:"));
    assert!(install.contains("needs: [checks, quality, server]"));
    assert!(install.contains("if: github.ref == 'refs/heads/main'"));
    assert!(install.contains("environment: production"));
    assert!(install.contains("persist-credentials: false"));
}

/// The export holds what people listened to. It goes from the old database straight to the server
/// and is never kept, uploaded or shown.
#[test]
fn old_data_never_stays_on_github() {
    let text = workflow("old-data");
    assert!(text.contains("workflow_dispatch:"));
    assert!(!text.contains("push:") && !text.contains("schedule:"));
    assert!(text.contains("if: github.ref == 'refs/heads/main'"));
    assert!(text.contains("environment: production"));
    assert!(!text.contains("upload-artifact") && !text.contains("cache"));
}
