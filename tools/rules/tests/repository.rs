//! The workflows in this repository follow the rules.

use analytify_rules::{jobs_missing_from_gate, workflow_problems};
use std::{fs, path::PathBuf};

fn workflows() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows")
}

#[test]
fn every_workflow_follows_the_rules() {
    let mut checked = 0;
    let mut problems = Vec::new();
    for entry in fs::read_dir(workflows()).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        problems.extend(
            workflow_problems(&text)
                .into_iter()
                .map(|p| format!("{name}: {p}")),
        );
        checked += 1;
    }
    assert!(checked >= 4, "only {checked} workflows were found");
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_quality_gate_waits_for_every_check() {
    let text = fs::read_to_string(workflows().join("quality.yml")).unwrap();
    assert_eq!(jobs_missing_from_gate(&text, "gate"), Vec::<String>::new());
}

#[test]
fn the_website_waits_for_every_check() {
    let text = fs::read_to_string(workflows().join("deploy.yml")).unwrap();
    assert_eq!(
        jobs_missing_from_gate(&text, "publish"),
        Vec::<String>::new()
    );
    assert!(
        text.contains("uses: ./.github/workflows/quality.yml"),
        "Quality does not run before publishing"
    );
}
