//! The list of libraries in the apps, with the licence texts that have to come with them.
//!
//! Cargo knows every library and its source folder. `others.txt` names what comes from elsewhere.

use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

/// Part of the website and, through `include_str!`, of the other apps.
pub const FILE: &str = "apps/client/public/licences.txt";

const APP: &str = "analytify-client";

/// One line per app: the system and what `dx` switches on for it.
const APPS: [(&str, &str); 4] = [
    ("wasm32-unknown-unknown", "web"),
    ("aarch64-linux-android", "mobile"),
    ("x86_64-unknown-linux-gnu", "desktop"),
    ("x86_64-pc-windows-msvc", "desktop"),
];

const HEAD: &str = "\u{feff}Analytify is free software under the GNU AGPL version 3. It contains the libraries below.
The source of Analytify is at https://github.com/Suzkapu/Analytify and the source of a library is at
https://crates.io/crates/NAME/VERSION, unless its entry says otherwise. One list covers all apps, so a
single app does not contain everything.
";

const MIT: &str = "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.";

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Library {
    pub name: String,
    pub version: String,
    pub licence: String,
    pub authors: Vec<String>,
    /// Name and content of the files about the licence.
    pub files: Vec<(String, String)>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Every library that ends up in the app `root`, without those that only help to build it.
pub fn shipped<'a>(metadata: &'a Value, root: &str) -> Vec<&'a Value> {
    let packages: BTreeMap<_, _> = items(&metadata["packages"])
        .iter()
        .map(|package| (package["id"].as_str(), package))
        .collect();
    let uses: BTreeMap<_, _> = items(&metadata["resolve"]["nodes"])
        .iter()
        .map(|node| (node["id"].as_str(), items(&node["deps"])))
        .collect();
    let mut open: Vec<_> = packages
        .iter()
        .filter(|(_, package)| package["name"] == root)
        .map(|(id, _)| *id)
        .collect();
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    while let Some(id) = open.pop() {
        if !seen.insert(id) {
            continue;
        }
        let builds_only = items(&packages[&id]["targets"])
            .iter()
            .any(|target| target["kind"][0] == "proc-macro");
        if builds_only {
            continue;
        }
        found.push(packages[&id]);
        open.extend(
            uses.get(&id)
                .copied()
                .unwrap_or_default()
                .iter()
                .filter(|used| {
                    items(&used["dep_kinds"])
                        .iter()
                        .any(|d| d["kind"].is_null())
                })
                .map(|used| used["pkg"].as_str()),
        );
    }
    // Our own crates have no source.
    found.retain(|package| !package["source"].is_null());
    found
}

/// Whether the MIT licence alone is enough.
fn may_use_mit(licence: &str) -> bool {
    !licence.contains("AND")
        && licence
            .replace(" OR ", "/")
            .split('/')
            .any(|one| one.trim() == "MIT")
}

/// The files that have to be shipped. With a choice of licences, the MIT licence is the shortest.
pub fn chosen(library: &Library) -> Vec<&(String, String)> {
    let is_mit = |name: &str| name.to_uppercase().contains("MIT");
    let choice = may_use_mit(&library.licence) && library.files.iter().any(|f| is_mit(&f.0));
    library
        .files
        .iter()
        .filter(|(name, _)| !choice || is_mit(name) || !name.to_uppercase().contains("LICEN"))
        .collect()
}

/// The text of a licence for a library that forgot to bring it along.
fn replacement(library: &Library, all: &BTreeSet<Library>) -> Option<String> {
    if may_use_mit(&library.licence) {
        let authors = if library.authors.is_empty() {
            format!("the authors of {}", library.name)
        } else {
            library.authors.join(", ")
        };
        return Some(format!("Copyright (c) {authors}\n\n{MIT}"));
    }
    all.iter()
        .find(|other| other.licence == library.licence && !other.files.is_empty())
        .map(|other| other.files[0].1.clone())
}

/// The whole list. Fails if a library has no text and none can be put in its place.
pub fn list(libraries: &BTreeSet<Library>, others: &str) -> Result<String, String> {
    let mut overview = String::new();
    // Many libraries share a text and only break its lines differently.
    let mut texts: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    for library in libraries {
        let title = format!("{} {}", library.name, library.version);
        overview += &format!("{title} ({})\n", library.licence);
        let mut own: Vec<String> = chosen(library).iter().map(|f| f.1.clone()).collect();
        if own.is_empty() {
            own.push(
                replacement(library, libraries)
                    .ok_or_else(|| format!("{title} has no text for {}", library.licence))?,
            );
        }
        for text in own {
            let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let (_, users) = texts.entry(words).or_insert((text, Vec::new()));
            if !users.contains(&title) {
                users.push(title.clone());
            }
        }
    }
    let mut texts: Vec<_> = texts.into_values().collect();
    texts.sort_by(|a, b| (&a.1, &a.0).cmp(&(&b.1, &b.0)));
    let line = "-".repeat(80);
    let texts: String = texts
        .iter()
        .map(|(text, users)| format!("{line}\n{}\n\n{}\n\n", users.join(", "), tidy(text)))
        .collect();
    Ok(format!("{HEAD}\n{overview}\n{texts}{line}\n{others}"))
}

/// Without the empty lines around a text and the spaces at the end of its lines.
fn tidy(text: &str) -> String {
    let lines: Vec<_> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_matches('\n').to_string()
}

fn is_about_licence(file: &str) -> bool {
    let name = file.to_uppercase();
    ["LICEN", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE"]
        .iter()
        .any(|start| name.starts_with(start))
}

fn read(package: &Value) -> Result<Library, String> {
    let manifest = text(&package["manifest_path"]);
    let folder = Path::new(&manifest).parent().unwrap_or(Path::new(""));
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|e| format!("{manifest}: {e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_file() && is_about_licence(&name) {
            let content = fs::read(&path).map_err(|e| e.to_string())?;
            files.push((
                name.into_owned(),
                String::from_utf8_lossy(&content).into_owned(),
            ));
        }
    }
    files.sort();
    Ok(Library {
        name: text(&package["name"]),
        version: text(&package["version"]),
        licence: text(&package["license"]),
        authors: items(&package["authors"]).iter().map(text).collect(),
        files,
    })
}

pub fn of_workspace(root: &Path) -> Result<String, String> {
    let mut libraries = BTreeSet::new();
    for (system, feature) in APPS {
        let answer = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1", "--locked"])
            .args(["--filter-platform", system])
            .args(["--features", &format!("{APP}/{feature}")])
            .current_dir(root)
            .output()
            .map_err(|e| e.to_string())?;
        if !answer.status.success() {
            return Err(String::from_utf8_lossy(&answer.stderr).into_owned());
        }
        let metadata = serde_json::from_slice(&answer.stdout).map_err(|e| e.to_string())?;
        for package in shipped(&metadata, APP) {
            libraries.insert(read(package)?);
        }
    }
    list(&libraries, include_str!("../others.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn library(name: &str, licence: &str, files: &[(&str, &str)]) -> Library {
        Library {
            name: name.into(),
            version: "1.0.0".into(),
            licence: licence.into(),
            authors: vec!["Ada".into(), "Bo".into()],
            files: files
                .iter()
                .map(|(name, text)| (name.to_string(), text.to_string()))
                .collect(),
        }
    }

    fn names(library: &Library) -> Vec<&str> {
        chosen(library).iter().map(|file| file.0.as_str()).collect()
    }

    fn write(libraries: &[Library]) -> Result<String, String> {
        list(&libraries.iter().cloned().collect(), "Others\n")
    }

    #[test]
    fn only_what_ends_up_in_the_app_counts() {
        let package = |id: &str, kind: &str, source: Value| json!({"id": id, "name": id, "source": source, "targets": [{"kind": [kind]}]});
        let uses = |list: &[(&str, Value)]| -> Value {
            list.iter()
                .map(|(id, kind)| json!({"pkg": id, "dep_kinds": [{"kind": kind}]}))
                .collect()
        };
        let metadata = json!({
            "packages": [
                package("app", "bin", Value::Null),
                package("ours", "lib", Value::Null),
                package("used", "lib", json!("registry")),
                package("deep", "lib", json!("registry")),
                package("macro", "proc-macro", json!("registry")),
                package("parser", "lib", json!("registry")),
                package("builder", "lib", json!("registry")),
                package("tester", "lib", json!("registry")),
                package("unrelated", "lib", json!("registry")),
            ],
            "resolve": {"nodes": [
                {"id": "app", "deps": uses(&[("ours", Value::Null), ("macro", Value::Null), ("tester", json!("dev"))])},
                {"id": "ours", "deps": uses(&[("used", Value::Null), ("builder", json!("build"))])},
                {"id": "used", "deps": uses(&[("deep", Value::Null)])},
                {"id": "deep", "deps": uses(&[("used", Value::Null)])},
                {"id": "macro", "deps": uses(&[("parser", Value::Null)])},
                {"id": "unrelated", "deps": []},
            ]},
        });
        let mut found: Vec<_> = shipped(&metadata, "app")
            .iter()
            .map(|package| package["name"].as_str().unwrap())
            .collect();
        found.sort();
        assert_eq!(found, ["deep", "used"]);
    }

    #[test]
    fn a_choice_of_licences_needs_only_the_mit_text() {
        let files = [
            ("LICENSE-APACHE", "a"),
            ("LICENSE-MIT", "m"),
            ("NOTICE", "n"),
        ];
        assert_eq!(
            names(&library("one", "MIT OR Apache-2.0", &files)),
            ["LICENSE-MIT", "NOTICE"]
        );
        assert_eq!(
            names(&library("old", "Apache-2.0/MIT", &files)),
            ["LICENSE-MIT", "NOTICE"]
        );
        // Here every part counts.
        for licence in [
            "Apache-2.0 AND MIT",
            "(MIT OR Apache-2.0) AND BSD-3-Clause",
            "Apache-2.0",
        ] {
            assert_eq!(
                names(&library("all", licence, &files)).len(),
                3,
                "{licence}"
            );
        }
        let single = library("single", "MIT OR Apache-2.0", &[("LICENSE", "both")]);
        assert_eq!(names(&single), ["LICENSE"]);
    }

    #[test]
    fn the_same_text_appears_once_with_all_its_libraries() {
        let list = write(&[
            library("one", "MIT", &[("LICENSE", "Do what you like.\n")]),
            library("two", "MIT", &[("LICENSE", "Do what\n  you like.")]),
            library("three", "ISC", &[("LICENSE", "Something else.")]),
        ])
        .unwrap();
        assert!(list.starts_with(HEAD));
        assert!(
            list.contains("\none 1.0.0 (MIT)\nthree 1.0.0 (ISC)\ntwo 1.0.0 (MIT)\n"),
            "{list}"
        );
        assert_eq!(list.matches("you like.").count(), 1, "{list}");
        assert!(list.contains("\none 1.0.0, two 1.0.0\n\nDo what"), "{list}");
        assert!(list.contains("\nthree 1.0.0\n\nSomething else."), "{list}");
        assert!(list.ends_with("Others\n"));
    }

    #[test]
    fn a_library_without_a_text_gets_the_text_of_its_licence() {
        let list = write(&[library("bare", "Apache-2.0 OR MIT", &[])]).unwrap();
        assert!(
            list.contains("bare 1.0.0\n\nCopyright (c) Ada, Bo\n\nPermission is"),
            "{list}"
        );

        let mut nobody = library("nobody", "MIT", &[]);
        nobody.authors.clear();
        let list = write(&[nobody]).unwrap();
        assert!(
            list.contains("Copyright (c) the authors of nobody\n"),
            "{list}"
        );

        let list = write(&[
            library("bare", "MPL-2.0", &[]),
            library("full", "MPL-2.0", &[("LICENSE", "The Mozilla text")]),
        ])
        .unwrap();
        assert!(
            list.contains("\nbare 1.0.0, full 1.0.0\n\nThe Mozilla text"),
            "{list}"
        );
    }

    #[test]
    fn a_licence_without_any_text_stops_the_list() {
        let problem = write(&[
            library("bare", "BSL-1.0", &[]),
            library("other", "MIT", &[("LICENSE", "text")]),
        ])
        .unwrap_err();
        assert!(
            problem.contains("bare 1.0.0") && problem.contains("BSL-1.0"),
            "{problem}"
        );
    }
}
