use analytify_ui::{Density, Icon, Link, Symbol, use_ui};
use dioxus::prelude::*;

/// One entry of an overview.
#[derive(Clone, PartialEq)]
pub struct Tile {
    pub to: String,
    pub icon: Icon,
    pub name: &'static str,
    pub text: String,
}

/// A group of entries as tiles, or as rows in one panel in the compact view.
#[component]
pub fn Tiles(
    tiles: Vec<Tile>,
    /// Of three tiles the last one takes a line of its own, instead of a tall first one.
    #[props(default)]
    low: bool,
) -> Element {
    let compact = use_ui().prefs.read().density == Density::Compact;
    let count = tiles.len();
    rsx! {
        div {
            class: if compact { "setting-tiles rows" } else { "setting-tiles" },
            class: if low { "low" },
            "data-count": "{count}",
            for tile in tiles {
                Link { key: "{tile.to}", class: "setting-tile", to: tile.to,
                    Symbol { icon: tile.icon }
                    span { class: "setting-name",
                        strong { "{tile.name}" }
                        small { "{tile.text}" }
                    }
                    Symbol { icon: if compact { Icon::Forward } else { Icon::ArrowOut } }
                }
            }
        }
    }
}
