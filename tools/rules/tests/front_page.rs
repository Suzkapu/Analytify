//! What visitors see first on GitHub is there, is for them and is not empty.

use std::{
    fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(name: &str) -> String {
    fs::read_to_string(root().join(name)).expect(name)
}

/// The addresses of all pictures and links, in Markdown and in HTML.
fn addresses(text: &str) -> Vec<&str> {
    let after = |start: &'static str, end: char| {
        text.split(start)
            .skip(1)
            .filter_map(move |rest| Some(rest.split_once(end)?.0))
    };
    after("](", ')')
        .chain(after("src=\"", '"'))
        .chain(after("srcset=\"", '"'))
        .chain(after("href=\"", '"'))
        .collect()
}

/// The maintainer wants the README to explain the app, without code or anything else for developers.
#[test]
fn the_readme_explains_the_app_without_code() {
    let readme = read("README.md");
    assert!(!readme.contains('`'), "no code in the README");
    let words = readme.to_lowercase();
    for word in ["cargo", "rust", "dioxus", "workspace", "pull request"] {
        assert!(!words.contains(word), "{word} is for developers");
    }
    for part in ["## What you can do", "## Get Analytify", "## Your data"] {
        assert!(readme.contains(part), "{part} is missing");
    }
}

/// Everything the README promises works with a real account. The rest only exists in the sample.
#[test]
fn the_readme_says_what_is_only_a_sample() {
    let readme = read("README.md");
    let (works, sample) = readme
        .split_once("## Not ready yet")
        .expect("a part about what is not ready");
    for feature in ["Song League", "Friends"] {
        assert!(!works.contains(feature), "{feature} does not work yet");
        assert!(sample.contains(feature), "{feature} is not mentioned");
    }
    assert!(works.contains("**Genres:**") && !sample.contains("Genres"));
}

#[test]
fn the_readme_shows_the_app_on_a_phone_and_a_computer() {
    let readme = read("README.md");
    for picture in ["computer", "phone"] {
        assert!(
            addresses(&readme)
                .iter()
                .any(|a| a.starts_with("docs/assets/screenshots/") && a.contains(picture)),
            "no picture of the app on a {picture}"
        );
    }
}

/// The link check of "Quality" does not read every HTML attribute, so this one does.
#[test]
fn every_file_the_readme_names_exists() {
    let readme = read("README.md");
    let files: Vec<_> = addresses(&readme)
        .into_iter()
        .filter(|a| !a.starts_with("http") && !a.starts_with('#'))
        .collect();
    assert!(files.len() > 5);
    for file in files {
        assert!(root().join(file).exists(), "{file} is missing");
    }
}

fn texts(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" && name != ".git" {
                texts(&path, found);
            }
        } else if name.ends_with(".md") {
            found.push(path);
        }
    }
}

#[test]
fn no_document_is_empty() {
    let mut found = Vec::new();
    texts(&root(), &mut found);
    assert!(found.len() > 30, "the documents were not found");
    let empty: Vec<_> = found
        .iter()
        .filter(|path| fs::read_to_string(path).unwrap().trim().is_empty())
        .collect();
    assert!(empty.is_empty(), "{empty:?}");
}

/// A visitor does not know what an acceptance case is, and a report without a label gets lost.
#[test]
fn a_visitor_can_fill_in_every_form() {
    for (form, label) in [("bug-report", "bug"), ("feature-request", "enhancement")] {
        let text = read(&format!(".github/ISSUE_TEMPLATE/{form}.yml"));
        assert!(
            text.contains(&format!("labels: [{label}]")),
            "{form} sets no label"
        );
        let cases = text
            .split("- type:")
            .find(|field| field.contains("id: cases"))
            .expect("acceptance cases");
        assert!(
            cases.contains("required: false"),
            "{form} asks for too much"
        );
    }
}

#[test]
fn a_security_problem_is_not_reported_in_public() {
    let choices = read(".github/ISSUE_TEMPLATE/config.yml");
    assert!(choices.contains("/security/advisories/new"));
}
