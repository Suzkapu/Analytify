//! `deploy/app-crashes.sh` finds crashes of the app in the log of an Android device.

use std::{
    io::Write,
    process::{Command, Stdio},
};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/app-crashes.sh");

fn crashes(log: &str) -> String {
    let mut script = Command::new("bash")
        .args([SCRIPT, "net.dynv6.analytify"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    script
        .stdin
        .take()
        .unwrap()
        .write_all(log.as_bytes())
        .unwrap();
    let output = script.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_crash_of_the_app_is_found() {
    for line in [
        "12-24 01:50:33.871  2662  2691 E AndroidRuntime: Process: net.dynv6.analytify, PID: 2662",
        "12-24 01:50:33.871  2662  2691 F DEBUG   : pid: 2662, tid: 2691, name: main  >>> net.dynv6.analytify <<<",
        "12-24 01:50:33.871  2662  2691 I RustStdoutStderr: thread 'main' panicked at src/app.rs:1:1:",
    ] {
        let log = format!("12-24 01:50:33.000  1  1 I Other: fine\n{line}\n");
        assert_eq!(crashes(&log).trim(), line);
    }
}

#[test]
fn crashes_of_other_programs_do_not_count() {
    let log = "\
12-24 01:50:33.871  2662  2691 E AndroidRuntime: FATAL EXCEPTION: UiAutomation
12-24 01:50:33.871  2662  2691 E AndroidRuntime: PID: 2662
12-24 01:50:33.871  2700  2701 E AndroidRuntime: FATAL EXCEPTION: main
12-24 01:50:33.871  2700  2701 E AndroidRuntime: Process: com.android.launcher3, PID: 2700
";
    assert_eq!(crashes(log), "");
}
