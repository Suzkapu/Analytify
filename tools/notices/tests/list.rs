//! The list in the repository has to match the libraries in `Cargo.lock`.

use std::{fs, path::Path, process::Command};

#[test]
fn the_list_in_the_apps_is_current() {
    let new = Path::new(env!("CARGO_TARGET_TMPDIR")).join("licences.txt");
    let _ = fs::remove_file(&new);
    let tool = Command::new(env!("CARGO_BIN_EXE_analytify-notices"))
        .arg(&new)
        .status()
        .unwrap();
    assert!(tool.success());
    let current = fs::read_to_string(new).unwrap();

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let saved = fs::read_to_string(root.join(analytify_notices::FILE)).unwrap_or_default();
    // Not `assert_eq`, because that would print the whole list twice.
    assert!(
        saved == current,
        "The libraries changed. Run: cargo run --package analytify-notices"
    );
    for part in ["dioxus 0.", "AndroidX", "Kotlin", "WebView2", "NSIS"] {
        assert!(saved.contains(part), "{part} is missing");
    }
}
