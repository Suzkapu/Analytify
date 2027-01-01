//! The structure of the workspace as rules that `cargo test` checks.
//!
//! docs/explanation/architecture.md explains why. A new crate only needs a line in `layer_of`
//! if it does not live in a folder that already has a layer.

use serde_json::Value;
use std::collections::HashSet;

/// Where a crate stands. A crate may only use what its layer is allowed to know.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    /// Types and rules. Knows nothing else.
    Core,
    /// Keeps, collects and converts records. Runs on a server as well as in the app.
    Data,
    /// Everything the device offers.
    Device,
    /// Talks to one provider of music data.
    Source,
    /// Shared look and controls.
    Interface,
    /// One page or one group of pages.
    Feature,
    /// Puts the parts together.
    App,
    /// Runs without a screen.
    Server,
    /// Checks the repository and never ships.
    Tool,
    /// Opens screens in tests and never ships.
    Stage,
}

impl Layer {
    pub fn may_use(self, other: Self) -> bool {
        use Layer::*;
        match self {
            Tool => false,
            Stage => matches!(other, Core | Device | Interface),
            // The rules of the league stand next to the types they use.
            Core => other == Core,
            Data => matches!(other, Core | Data),
            Device => other == Core,
            Source | Interface => matches!(other, Core | Device),
            Feature => matches!(other, Core | Device | Interface),
            App => !matches!(other, App | Server | Tool | Stage),
            Server => matches!(other, Core | Data | Source),
        }
    }

    /// Only these may draw something.
    pub fn has_screens(self) -> bool {
        matches!(
            self,
            Self::Interface | Self::Feature | Self::App | Self::Stage
        )
    }
}

/// The layer of a folder, relative to the workspace.
pub fn layer_of(folder: &str) -> Option<Layer> {
    if folder.starts_with("crates/features/") {
        return Some(Layer::Feature);
    }
    if folder.starts_with("tools/") {
        return Some(Layer::Tool);
    }
    Some(match folder {
        "crates/core" | "crates/rounds" => Layer::Core,
        "crates/storage" | "crates/sync" | "crates/collect" | "crates/legacy"
        | "crates/members" => Layer::Data,
        "crates/platform" => Layer::Device,
        "crates/spotify" | "crates/scrobbler" | "crates/sample" => Layer::Source,
        "crates/ui" => Layer::Interface,
        "crates/stage" => Layer::Stage,
        // A page for the home screen of the phone. The app has no address for it.
        "crates/widget" => Layer::Feature,
        "apps/client" | "apps/song-league" => Layer::App,
        "apps/server" | "apps/song-league-server" => Layer::Server,
        _ => return None,
    })
}

/// Known exceptions. Remove a line when its reason is gone, and do not add one without a reason.
const EXCEPTIONS: [(&str, &str); 6] = [
    // Login shows the same appearance panel and agreement as Settings.
    ("auth", "settings"),
    // The sample fills the pages that have no server yet.
    ("sample", "compare"),
    ("sample", "league"),
    ("sample", "settings"),
    ("sample", "social"),
    ("sample", "ui"),
];

/// Apps that still contain both. The client only shows the league with invented data. Remove the
/// line when the league has left the client.
const GAME_NEXT_TO_SPOTIFY: [&str; 1] = ["client"];

pub struct Crate {
    pub name: String,
    pub folder: String,
    pub ours: Vec<String>,
    /// Ours as well, but only its tests know them.
    pub in_tests: Vec<String>,
    pub external: Vec<String>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

/// Reads the answer of `cargo metadata --no-deps`.
pub fn crates(metadata: &Value) -> Vec<Crate> {
    let root = text(&metadata["workspace_root"]);
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    list(&metadata["packages"])
        .iter()
        .map(|package| {
            let manifest = text(&package["manifest_path"]);
            let folder = manifest
                .trim_start_matches(&root)
                .trim_matches('/')
                .trim_end_matches("/Cargo.toml");
            let (ours, external): (Vec<_>, Vec<_>) = list(&package["dependencies"])
                .into_iter()
                .partition(|dependency| dependency["path"].is_string());
            let (in_tests, ours): (Vec<_>, Vec<_>) = ours
                .into_iter()
                .partition(|dependency| dependency["kind"] == "dev");
            let names = |list: Vec<Value>| list.iter().map(|d| text(&d["name"])).collect();
            Crate {
                name: text(&package["name"]),
                folder: folder.to_string(),
                ours: names(ours),
                in_tests: names(in_tests),
                external: names(external),
            }
        })
        .collect()
}

fn short(name: &str) -> &str {
    name.trim_start_matches("analytify-")
}

/// Whether a crate contains another one, directly or through the crates it uses.
fn contains(crates: &[Crate], one: &Crate, wanted: &str) -> bool {
    let mut found: HashSet<&String> = one.ours.iter().chain(&one.in_tests).collect();
    // Each round goes one crate deeper, and no way is longer than the list of crates.
    for _ in crates {
        let inner = crates.iter().filter(|c| found.contains(&c.name));
        let deeper: Vec<_> = inner.flat_map(|c| &c.ours).collect();
        found.extend(deeper);
    }
    found.iter().any(|name| short(name) == wanted)
}

/// Every broken rule in words. `approved` is the text that lists the approved libraries.
pub fn problems(crates: &[Crate], approved: &str) -> Vec<String> {
    let mut found = Vec::new();
    for one in crates {
        let Some(layer) = layer_of(&one.folder) else {
            found.push(format!("{} has no layer, see layer_of", one.folder));
            continue;
        };
        let ours = one.ours.iter().map(|used| (used, false));
        let in_tests = one.in_tests.iter().map(|used| (used, true));
        for (used, in_test) in ours.chain(in_tests) {
            let other = crates.iter().find(|c| c.name == *used);
            let allowed = other
                .and_then(|c| layer_of(&c.folder))
                .is_some_and(|other| {
                    layer.may_use(other) || in_test && other == Layer::Stage && layer.has_screens()
                });
            if !allowed && !EXCEPTIONS.contains(&(short(&one.name), short(used))) {
                found.push(format!("{} must not use {used}", one.name));
            }
        }
        // Spotify allows no games in anything that uses its connection, not even a hidden one.
        if ["league", "rounds"]
            .iter()
            .any(|game| contains(crates, one, game))
            && contains(crates, one, "spotify")
            && !GAME_NEXT_TO_SPOTIFY.contains(&short(&one.name))
        {
            found.push(format!(
                "{} must not contain the league and Spotify",
                one.name
            ));
        }
        for library in &one.external {
            if layer == Layer::Core {
                found.push(format!("{} must not use {library}", one.name));
            }
            if library.starts_with("dioxus") && !layer.has_screens() {
                found.push(format!("{} must not draw with {library}", one.name));
            }
            if !approved.contains(&format!("`{library}`")) {
                found.push(format!("{library} is missing in tech-stack.md"));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(folder: &str, ours: &[&str], external: &[&str]) -> Crate {
        let list = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
        Crate {
            name: format!("analytify-{}", folder.rsplit('/').next().unwrap()),
            folder: folder.into(),
            ours: list(ours),
            in_tests: Vec::new(),
            external: list(external),
        }
    }

    fn check(crates: &[Crate]) -> Vec<String> {
        problems(crates, "| `serde` |")
    }

    #[test]
    fn pages_do_not_know_each_other_or_the_storage() {
        let used = ["analytify-history", "analytify-storage", "analytify-core"];
        let found = check(&[
            one("crates/features/stats", &used, &[]),
            one("crates/features/history", &[], &[]),
            one("crates/storage", &[], &[]),
            one("crates/core", &[], &[]),
        ]);
        assert_eq!(
            found,
            [
                "analytify-stats must not use analytify-history",
                "analytify-stats must not use analytify-storage"
            ]
        );
    }

    #[test]
    fn an_exception_counts_in_one_direction_only() {
        let auth = one("crates/features/auth", &["analytify-settings"], &[]);
        let settings = one("crates/features/settings", &["analytify-auth"], &[]);
        assert_eq!(
            check(&[auth, settings]),
            ["analytify-settings must not use analytify-auth"]
        );
    }

    #[test]
    fn the_server_never_draws() {
        let found = problems(
            &[
                one("apps/server", &["analytify-ui"], &["dioxus"]),
                one("crates/ui", &[], &["dioxus"]),
            ],
            "`dioxus`",
        );
        assert_eq!(
            found,
            [
                "analytify-server must not use analytify-ui",
                "analytify-server must not draw with dioxus"
            ]
        );
    }

    #[test]
    fn libraries_need_a_line_and_the_core_has_none() {
        assert_eq!(
            check(&[one("crates/storage", &[], &["serde", "sled"])]),
            ["sled is missing in tech-stack.md"]
        );
        assert_eq!(
            check(&[one("crates/core", &[], &["serde"])]),
            ["analytify-core must not use serde"]
        );
    }

    #[test]
    fn the_stage_is_only_there_for_tests() {
        let stage = || one("crates/stage", &["analytify-ui"], &["dioxus"]);
        let ui = || one("crates/ui", &[], &[]);
        let check = |crates: &[Crate]| problems(crates, "`dioxus`");
        let mut stats = one("crates/features/stats", &[], &[]);
        stats.in_tests = vec!["analytify-stage".into()];
        assert!(check(&[stats, stage(), ui()]).is_empty());
        let stats = one("crates/features/stats", &["analytify-stage"], &[]);
        assert_eq!(
            check(&[stats, stage(), ui()]),
            ["analytify-stats must not use analytify-stage"]
        );
        // A test is no way around the other rules.
        let mut core = one("crates/core", &[], &[]);
        core.in_tests = vec!["analytify-ui".into()];
        assert_eq!(
            check(&[core, ui()]),
            ["analytify-core must not use analytify-ui"]
        );
    }

    #[test]
    fn metadata_tells_what_only_tests_use() {
        let metadata = serde_json::json!({
            "workspace_root": "/w",
            "packages": [{
                "name": "analytify-stats",
                "manifest_path": "/w/crates/features/stats/Cargo.toml",
                "dependencies": [
                    { "name": "analytify-core", "path": "/w/crates/core", "kind": null },
                    { "name": "analytify-stage", "path": "/w/crates/stage", "kind": "dev" },
                    { "name": "serde", "kind": null },
                ],
            }],
        });
        let found = &crates(&metadata)[0];
        assert_eq!(found.folder, "crates/features/stats");
        assert_eq!(found.ours, ["analytify-core"]);
        assert_eq!(found.in_tests, ["analytify-stage"]);
        assert_eq!(found.external, ["serde"]);
    }

    #[test]
    fn a_folder_without_a_layer_is_reported() {
        assert_eq!(
            check(&[one("crates/misc", &[], &[])]),
            ["crates/misc has no layer, see layer_of"]
        );
    }

    #[test]
    fn an_app_with_spotify_never_contains_a_game() {
        let game = [
            one("crates/features/league", &["analytify-rounds"], &[]),
            one("crates/rounds", &[], &[]),
            one("crates/sample", &["analytify-league"], &[]),
            one("crates/spotify", &[], &[]),
        ];
        let app = |folder, used: &[&str]| {
            let mut all = vec![one(folder, used, &[])];
            all.extend(game.iter().map(|c| Crate {
                name: c.name.clone(),
                folder: c.folder.clone(),
                ours: c.ours.clone(),
                in_tests: Vec::new(),
                external: Vec::new(),
            }));
            check(&all)
        };
        let both = ["analytify-spotify", "analytify-sample"];
        assert_eq!(
            app("apps/server", &both),
            ["analytify-server must not contain the league and Spotify"]
        );
        // The rules alone are a game as well.
        let rules = ["analytify-spotify", "analytify-rounds"];
        assert_eq!(app("apps/server", &rules).len(), 1);
        assert!(app("apps/server", &both[..1]).is_empty());
        assert!(app("apps/song-league", &both[1..]).is_empty());
        // Not even next to each other in a test.
        let mut tested = one("apps/song-league", &both[1..], &[]);
        tested.in_tests = vec!["analytify-spotify".into()];
        let mut all = vec![tested];
        all.extend(game);
        assert_eq!(check(&all).len(), 1);
    }
}
