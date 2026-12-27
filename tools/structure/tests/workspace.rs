//! Checks the real workspace.

use analytify_structure::{crates, problems};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Long files were where the previous app broke most often.
const LONGEST_FILE: usize = 800;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn crates_only_use_what_their_layer_allows() {
    let answer = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root())
        .output()
        .expect("cargo runs");
    assert!(answer.status.success());
    let crates = crates(&serde_json::from_slice(&answer.stdout).unwrap());
    assert!(crates.len() > 10, "the workspace was not read");
    let approved = fs::read_to_string(root().join("docs/reference/tech-stack.md")).unwrap();
    let found = problems(&crates, &approved);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn no_file_grows_beyond_what_one_can_review() {
    let mut files = Vec::new();
    for folder in ["apps", "crates", "tools"] {
        rust_files(&root().join(folder), &mut files);
    }
    assert!(files.len() > 50, "the files were not found");
    for file in files {
        let lines = fs::read_to_string(&file).unwrap().lines().count();
        assert!(
            lines <= LONGEST_FILE,
            "{} has {lines} lines",
            file.display()
        );
    }
}

#[test]
fn every_feature_is_registered_in_the_client() {
    let list = fs::read_to_string(root().join("apps/client/src/features.rs")).unwrap();
    for entry in fs::read_dir(root().join("crates/features")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert!(
            list.contains(&format!("analytify_{name}::STYLE")),
            "add {name} to apps/client/src/features.rs"
        );
    }
}

/// Spotify stays at the edge, so that it can be removed without touching anything else.
#[test]
fn one_file_of_each_app_knows_the_spotify_crate() {
    let mut files = Vec::new();
    for folder in ["apps", "crates"] {
        rust_files(&root().join(folder), &mut files);
    }
    let mut users: Vec<_> = files
        .iter()
        .filter(|file| {
            fs::read_to_string(file)
                .unwrap()
                .contains("analytify_spotify")
        })
        .filter(|file| !file.starts_with(root().join("crates/spotify")))
        .map(|file| file.strip_prefix(root()).unwrap().to_path_buf())
        .collect();
    users.sort();
    let expected = [
        "apps/client/src/provider/spotify.rs",
        "apps/server/src/spotify.rs",
    ];
    assert_eq!(users, expected.map(PathBuf::from));
}
