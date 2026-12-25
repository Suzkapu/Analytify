//! `deploy/wait-for-calm.sh` waits until Android is done with its own work after a start.

use std::{env, fs, os::unix::fs::PermissionsExt, process::Command};

const DEPLOY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy");

/// Runs the script with a stand-in for the phone. Every number is the share of free time, in percent,
/// that passes until the next look at `/proc/stat`. The last one stays. Returns what the script said
/// and how often it looked.
fn wait(name: &str, free: &[u32]) -> (bool, String, usize) {
    let here = env::temp_dir().join(format!("analytify-calm-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&here);
    fs::create_dir_all(&here).unwrap();
    let (mut busy, mut idle) = (1000, 5000);
    for look in 0..100 {
        let line = format!("cpu  {busy} 0 0 {idle} 0 0 0 0 0 0\n");
        fs::write(here.join(look.to_string()), line).unwrap();
        let share = free.get(look).or(free.last()).copied().unwrap_or(0);
        idle += share;
        busy += 100 - share;
    }
    let adb = here.join("adb");
    let text = "#!/usr/bin/env bash
cd \"$(dirname \"$0\")\"
look=$(ls looked 2> /dev/null | wc -l)
mkdir -p looked && touch \"looked/$look\" && cat \"$look\"
";
    fs::write(&adb, text).unwrap();
    fs::set_permissions(&adb, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", here.display(), env::var("PATH").unwrap());
    let output = Command::new("bash")
        .arg(format!("{DEPLOY}/wait-for-calm.sh"))
        .env("PATH", path)
        .env("PAUSE", "0")
        .output()
        .unwrap();
    let looks = fs::read_dir(here.join("looked")).map_or(0, Iterator::count);
    fs::remove_dir_all(here).unwrap();
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    (output.status.success(), said, looks)
}

#[test]
fn a_calm_phone_does_not_wait() {
    let (passed, said, looks) = wait("calm", &[90]);
    assert!(passed && said.contains("calm"), "{said}");
    assert_eq!(looks, 3);
}

#[test]
fn a_busy_phone_is_left_alone_until_it_stays_calm() {
    // A short break in between is not the end of the work.
    let (passed, said, looks) = wait("busy", &[5, 10, 80, 20, 70, 60]);
    assert!(passed && said.contains("calm"), "{said}");
    assert_eq!(looks, 7);
}

#[test]
fn a_phone_that_never_rests_is_named_and_does_not_block_the_test() {
    let (passed, said, looks) = wait("never", &[10]);
    assert!(passed && said.contains("still busy"), "{said}");
    assert!((20..100).contains(&looks), "{looks}");
}

/// After a start of Android the app would share the computer with it. Android then says that one of
/// them does not respond, and covers the page with that.
#[test]
fn the_app_only_opens_once_android_is_calm() {
    let text = fs::read_to_string(format!("{DEPLOY}/try-android.sh")).unwrap();
    let starts: Vec<_> = text.split("sys.boot_completed)\" != 1 ]").skip(1).collect();
    assert_eq!(starts.len(), 2);
    for start in starts {
        let calm = start.find("wait-for-calm.sh").expect("no wait");
        let app = start.find("am start").unwrap();
        assert!(calm < app);
    }
}
