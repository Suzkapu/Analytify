//! `deploy/when-refused.sh` repeats a build only when a server refused a download.

use std::{fs, path::PathBuf, process::Command};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/when-refused.sh");

/// Runs a build that prints `message` and fails until its last allowed `failures`. Returns whether
/// it passed in the end, and how often it ran.
fn build(name: &str, message: &str, failures: usize) -> (bool, usize) {
    let runs: PathBuf = std::env::temp_dir().join(format!("refused-{name}-{}", std::process::id()));
    let _ = fs::remove_file(&runs);
    let job = format!(
        "echo run >> '{0}'; [ $(wc -l < '{0}') -gt {failures} ] || {{ echo '{message}' >&2; exit 7; }}",
        runs.display()
    );
    let output = Command::new("bash")
        .args([SCRIPT, "bash", "-c", &job])
        .env("PAUSE", "0")
        .output()
        .unwrap();
    let count = fs::read_to_string(&runs).unwrap().lines().count();
    fs::remove_file(&runs).unwrap();
    if !output.status.success() {
        assert_eq!(output.status.code(), Some(7), "the code of the build stays");
        let shown = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(shown.contains(message), "the log still shows the reason");
    }
    (output.status.success(), count)
}

const REFUSED: &str = "Received status code 429 from server: Too Many Requests";

#[test]
fn a_refused_download_is_tried_again() {
    assert_eq!(build("again", REFUSED, 2), (true, 3));
    let broken = "Received status code 503 from server: Service Unavailable";
    assert_eq!(build("broken", broken, 1), (true, 2));
    // What the Dioxus tool says about the tools for the packages.
    let tool =
        "ERROR dx bundle: Failed to download https://github.com/x/linuxdeploy-x86_64.AppImage";
    assert_eq!(build("tool", tool, 1), (true, 2));
}

#[test]
fn a_server_that_keeps_refusing_ends_the_build() {
    assert_eq!(build("refused", REFUSED, 99), (false, 4));
}

#[test]
fn a_real_mistake_is_reported_at_once() {
    assert_eq!(
        build("mistake", "error[E0308]: mismatched types", 99),
        (false, 1)
    );
}

#[test]
fn a_build_that_passes_runs_once() {
    assert_eq!(build("passes", REFUSED, 0), (true, 1));
}

/// GitHub answers its own computers with 403 now and then. curl only repeats that if it is told to.
#[test]
fn every_tool_is_downloaded_again_after_a_refusal() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = 0;
    for folder in ["deploy", "tools", ".github/workflows"] {
        for file in fs::read_dir(root.join(folder)).unwrap() {
            let path = file.unwrap().path();
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines().filter(|line| line.contains("curl -fsSL")) {
                assert!(
                    line.contains("--retry 5 --retry-all-errors"),
                    "{}: {line}",
                    path.display()
                );
                found += 1;
            }
        }
    }
    assert!(found >= 3, "only {found} downloads were found");
}
