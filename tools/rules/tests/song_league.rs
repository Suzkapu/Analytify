//! `deploy/song-league/install.sh` sets up the server of the Song League and updates it.
//!
//! It works in a folder of this computer. Programs that would change the system only write down
//! that they were called.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FILES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/song-league");
const ADDRESS: &str = "league.example";

const CALLED: &str = r#"#!/usr/bin/env bash
echo "$(basename "$0") $*" >> "$ROOT/called"
case "$(basename "$0")" in
  id) exit 1 ;;
  systemctl) [[ "$1" != is-active || -z "${STOPPED:-}" ]] ;;
  nginx) [[ -z "${BAD_NGINX:-}" ]] ;;
  certbot) [[ -z "${NO_CERTIFICATE:-}" ]] && echo "ssl_certificate x;" >> "$ROOT/etc/nginx/sites-available/song-league" ;;
  uname) echo aarch64 ;;
  sudo) [[ "$1" == -n ]] && "${@:2}" ;;
  curl) ! grep -q "${BROKEN:-nothing}" "$ROOT/opt/song-league/server" ;;
esac
"#;

struct Computer(PathBuf);

impl Computer {
    fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("league-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("bin")).unwrap();
        fs::create_dir_all(folder.join("etc/nginx/sites-available")).unwrap();
        fs::create_dir_all(folder.join("etc/nginx/sites-enabled")).unwrap();
        for tool in [
            "id",
            "useradd",
            "chown",
            "systemctl",
            "nginx",
            "curl",
            "sleep",
            "runuser",
            "certbot",
            "uname",
            "sudo",
        ] {
            let tool = folder.join("bin").join(tool);
            fs::write(&tool, CALLED).unwrap();
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        }
        Self(folder)
    }

    /// The package that `pack.sh` makes, with a made up program and page.
    fn package(&self, version: &str) -> PathBuf {
        let package = self.0.join(format!("package-{version}"));
        fs::create_dir_all(package.join("site/assets")).unwrap();
        for file in fs::read_dir(FILES).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), package.join(file.file_name())).unwrap();
        }
        fs::write(package.join("server"), version).unwrap();
        fs::write(package.join("site/index.html"), version).unwrap();
        fs::write(package.join("site/assets").join(version), "").unwrap();
        package
    }

    fn run(&self, script: &Path, arguments: &[&str], broken: (&str, &str)) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new("bash")
            .arg(script)
            .args(arguments)
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .env("ROOT", &self.0)
            .env(broken.0, broken.1)
            .output()
            .unwrap()
    }

    fn install(&self, version: &str, broken: (&str, &str)) -> Output {
        let script = self.package(version).join("install.sh");
        self.run(&script, &[ADDRESS], broken)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap_or_else(|_| panic!("no {file}"))
    }
}

const FINE: (&str, &str) = ("BROKEN", "");

#[test]
fn the_first_installation_sets_everything_up() {
    let computer = Computer::new("first");
    let output = computer.install("one", FINE);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(computer.read("opt/song-league/server"), "one");
    assert_eq!(computer.read("opt/song-league/site/index.html"), "one");
    let settings = computer.read("etc/song-league.env");
    assert!(settings.contains("SONG_LEAGUE_ADDRESS=https://league.example\n"));
    let site = computer.read("etc/nginx/sites-enabled/song-league");
    assert!(site.contains("server_name league.example;"), "{site}");
    assert!(!site.contains("ADDRESS"), "{site}");
    let called = computer.read("called");
    for line in [
        "useradd --system",
        "systemctl enable --quiet song-league.service song-league-backup.timer",
        "systemctl restart song-league.service",
        "systemctl reload nginx",
    ] {
        assert!(called.contains(line), "{line} in {called}");
    }
}

#[test]
fn an_update_keeps_the_settings_and_what_https_added() {
    let computer = Computer::new("update");
    assert!(computer.install("one", FINE).status.success());
    for file in [
        "etc/song-league.env",
        "etc/nginx/sites-available/song-league",
    ] {
        fs::write(computer.0.join(file), "changed by hand").unwrap();
    }
    assert!(computer.install("two", FINE).status.success());
    assert_eq!(computer.read("opt/song-league/server"), "two");
    assert_eq!(computer.read("opt/song-league/site/index.html"), "two");
    // Pages that are still open may load files of the version before.
    assert!(computer.0.join("opt/song-league/site/assets/one").exists());
    for file in [
        "etc/song-league.env",
        "etc/nginx/sites-available/song-league",
    ] {
        assert_eq!(computer.read(file), "changed by hand");
    }
}

#[test]
fn a_version_that_does_not_answer_makes_way_for_the_one_before() {
    let computer = Computer::new("silent");
    assert!(computer.install("one", FINE).status.success());
    let output = computer.install("two", ("BROKEN", "two"));
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(computer.read("opt/song-league/server"), "one");
    assert_eq!(computer.read("opt/song-league/site/index.html"), "one");
}

#[test]
fn the_question_goes_to_the_port_in_the_settings() {
    let computer = Computer::new("port");
    let settings = "TZ=Europe/Vienna\nSONG_LEAGUE_LISTEN=127.0.0.1:9123\n";
    fs::write(computer.0.join("etc/song-league.env"), settings).unwrap();
    assert!(computer.install("one", FINE).status.success());
    let called = computer.read("called");
    assert!(called.contains("http://127.0.0.1:9123/health"), "{called}");
    assert!(!called.contains("8090"), "{called}");
    let site = computer.read("etc/nginx/sites-enabled/song-league");
    assert!(site.contains("proxy_pass http://127.0.0.1:9123;"), "{site}");
}

/// Without the setting the server takes its usual port.
#[test]
fn settings_without_a_port_mean_the_usual_one() {
    let computer = Computer::new("usual-port");
    fs::write(computer.0.join("etc/song-league.env"), "").unwrap();
    assert!(computer.install("one", FINE).status.success());
    assert!(
        computer
            .read("called")
            .contains("http://127.0.0.1:8090/health")
    );
}

/// Otherwise systemd would start it again every few seconds.
#[test]
fn a_first_installation_that_fails_leaves_nothing_running() {
    let off = "systemctl disable --quiet --now song-league.service song-league-backup.timer";
    let computer = Computer::new("off");
    let output = computer.install("one", ("BROKEN", "one"));
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(computer.read("called").lines().last(), Some(off));
    // A program that never worked is no version to go back to.
    assert!(!computer.install("two", ("BROKEN", "two")).status.success());
    assert_eq!(computer.read("called").lines().last(), Some(off));
    assert!(computer.install("three", FINE).status.success());
    // An update that fails keeps the version that worked.
    assert!(
        !computer
            .install("four", ("BROKEN", "four"))
            .status
            .success()
    );
    assert_eq!(computer.read("opt/song-league/server"), "three");
    assert_ne!(computer.read("called").lines().last(), Some(off));
}

#[test]
fn an_answer_from_another_program_does_not_count() {
    let computer = Computer::new("other");
    let output = computer.install("one", ("STOPPED", "yes"));
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn an_incomplete_package_changes_nothing() {
    for missing in ["server", "site/index.html"] {
        let computer = Computer::new(&format!("without-{}", missing.replace('/', "-")));
        let package = computer.package("one");
        fs::remove_file(package.join(missing)).unwrap();
        let output = computer.run(&package.join("install.sh"), &[ADDRESS], FINE);
        assert!(!output.status.success(), "{missing}");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(said.contains("incomplete"), "{missing}: {said}");
        assert!(!computer.0.join("opt").exists(), "{missing}");
        assert!(!computer.0.join("called").exists(), "{missing}");
    }
}

#[test]
fn a_problem_with_nginx_leaves_the_other_websites_alone() {
    let computer = Computer::new("nginx");
    let output = computer.install("one", ("BAD_NGINX", "yes"));
    assert!(!output.status.success(), "{output:?}");
    assert!(
        !computer
            .0
            .join("etc/nginx/sites-enabled/song-league")
            .exists()
    );
    assert!(!computer.read("called").contains("reload nginx"));
}

#[test]
fn only_an_address_is_accepted() {
    let computer = Computer::new("address");
    let script = computer.package("one").join("install.sh");
    for address in [
        "",
        "https://league.example",
        "a b.c",
        "x;y.z",
        "league",
        "a/b.c",
    ] {
        let output = computer.run(&script, &[address], FINE);
        assert!(!output.status.success(), "{address}");
        assert!(!computer.0.join("opt").exists(), "{address}");
    }
}

#[test]
fn the_server_runs_again_after_a_link_was_made() {
    let computer = Computer::new("link");
    let script = Path::new(FILES).join("link.sh");
    assert!(computer.run(&script, &[], FINE).status.success());
    let called = computer.read("called");
    let lines: Vec<_> = called.lines().collect();
    assert_eq!(lines[0], "systemctl stop song-league.service");
    assert!(lines[1].starts_with("runuser -u song-league"), "{called}");
    assert_eq!(lines[2], "systemctl start song-league.service");
}

/// Stands in for the server and only reads what is not broken.
const CHECK: &str = r#"#!/usr/bin/env bash
[[ "$1" == check ]] && ! grep -q broken "$2"
"#;

#[test]
fn a_copy_of_the_data_lasts_a_week_and_only_a_good_one_takes_its_place() {
    let computer = Computer::new("backup");
    let script = Path::new(FILES).join("backup.sh");
    let run = || computer.run(&script, &[], FINE).status.success();
    // Nobody is here yet, so there is nothing to copy.
    assert!(run());
    let home = computer.0.join("opt/song-league");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("server"), CHECK).unwrap();
    fs::set_permissions(home.join("server"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir_all(computer.0.join("var/lib/song-league")).unwrap();
    let copies = || {
        let copies = fs::read_dir(computer.0.join("var/backups/song-league")).unwrap();
        let mut copies: Vec<_> = copies.map(|copy| copy.unwrap().path()).collect();
        copies.sort();
        copies
    };
    let change = |text: &str| fs::write(computer.0.join("var/lib/song-league/data"), text).unwrap();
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
fn https_is_added_once() {
    let computer = Computer::new("https");
    let script = Path::new(FILES).join("https.sh");
    assert!(computer.install("one", FINE).status.success());
    for _ in 0..2 {
        let output = computer.run(&script, &[ADDRESS], FINE);
        assert!(output.status.success(), "{output:?}");
    }
    let called = computer.read("called");
    let asked: Vec<_> = called
        .lines()
        .filter(|line| line.starts_with("certbot"))
        .collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].contains("--domain league.example"), "{asked:?}");
}

#[test]
fn a_missing_certificate_is_a_problem() {
    let computer = Computer::new("no-https");
    assert!(computer.install("one", FINE).status.success());
    let script = Path::new(FILES).join("https.sh");
    let output = computer.run(&script, &[ADDRESS], ("NO_CERTIFICATE", "yes"));
    assert!(!output.status.success(), "{output:?}");
    assert!(!output.stderr.is_empty());
}

/// The logs on GitHub are public.
#[test]
fn an_installation_through_github_takes_the_right_program_and_cleans_up() {
    let computer = Computer::new("github");
    let package = computer.package("one");
    fs::remove_file(package.join("server")).unwrap();
    fs::write(package.join("server-x86_64"), "wrong").unwrap();
    fs::write(package.join("server-aarch64"), "right").unwrap();
    let output = computer.run(&package.join("on-server.sh"), &[ADDRESS], FINE);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(computer.read("opt/song-league/server"), "right");
    assert!(computer.read("called").contains("certbot"));
    assert!(!package.exists());
}
