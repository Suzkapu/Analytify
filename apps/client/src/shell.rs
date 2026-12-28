use crate::{
    frame::WindowButtons,
    pages::{Login, Route},
    session::{Phase, Session},
};
use analytify_ui::{
    Feature, Icon, Language, Link, Symbol, Ui, Width, Wordmark, use_lang, use_turn, use_ui,
};
use dioxus::prelude::*;

/// The feature an address belongs to.
fn feature_of(path: &str) -> Option<Feature> {
    let first = path.split(['?', '#']).next().unwrap_or_default();
    Feature::ALL
        .into_iter()
        .find(|f| first == f.path() || first.starts_with(&format!("{}/", f.path())))
}

/// Where a page lies in the field of dots: Login first, then the features, then the settings.
pub fn place_of(path: &str, tabs: &[Feature]) -> (usize, usize) {
    let bare = path.split(['?', '#']).next().unwrap_or_default();
    match feature_of(path) {
        Some(feature) => (
            1 + tabs.iter().position(|f| *f == feature).unwrap_or_default(),
            usize::from(bare != feature.path()),
        ),
        None if bare.starts_with("/settings") => (1 + tabs.len(), usize::from(bare != "/settings")),
        None => (0, usize::from(bare != "/")),
    }
}

/// Navigation around every page that needs a source. Shows Login while nobody is signed in.
#[component]
pub fn Shell() -> Element {
    let session = use_context::<Session>();
    let ui = use_ui();
    let l = ui.language();
    let path = use_route::<Route>().to_string();
    let mut menu = use_signal(|| false);
    // Following a link closes the menu.
    let address = path.clone();
    use_effect(use_reactive!(|(address,)| {
        let _ = address;
        menu.set(false);
    }));

    let current = feature_of(&path);
    let prefs = ui.prefs.read();
    let can = ui.source.read().capabilities();
    let tabs: Vec<_> = prefs
        .ordered_tabs()
        .into_iter()
        .filter(|f| f.available(can))
        .collect();
    let (bar, more) = prefs.mobile_split(can);
    let tab_way = use_turn(tabs.iter().position(|f| current == Some(*f)));
    let bar_way = use_turn(current.map(|f| bar.iter().position(|b| *b == f).unwrap_or(bar.len())));

    let phase = (session.phase)();
    if !matches!(phase, Phase::Sample | Phase::Spotify) {
        return rsx! {
            Locked { path }
        };
    }
    let width = match current.map(|f| prefs.layout(f).width) {
        Some(Width::Centred) => "centred",
        Some(Width::Full) => "full",
        _ => "",
    };
    let in_settings = path.starts_with("/settings");
    let bare = path.split('?').next().unwrap_or_default();
    // Without a topic the address still ends with an empty one.
    let topic = path.strip_prefix("/settings/legal?topic=");
    let in_topic = topic.is_some_and(|topic| !topic.is_empty());
    let deeper = path.starts_with("/settings/") || current.is_some_and(|f| bare != f.path());
    let parent = match current {
        Some(feature) => feature.path(),
        None if in_topic => "/settings/legal",
        None => "/settings",
    };

    rsx! {
        header { class: "top glass",
            div { class: "top-start",
                if deeper {
                    Link { class: "button icon-button narrow-only", to: parent, back: true, "aria-label": l.t("Zurück", "Back"),
                        Symbol { icon: Icon::Back }
                    }
                } else {
                    button {
                        class: "icon-button narrow-only",
                        r#type: "button",
                        "aria-label": l.t("Menü öffnen", "Open menu"),
                        "aria-expanded": menu(),
                        onclick: move |_| menu.set(true),
                        Symbol { icon: Icon::Menu }
                    }
                }
                Link { class: "home", to: "/stats", Wordmark {} }
            }
            nav { class: "tabs slider wide-only {tab_way}", "aria-label": l.t("Hauptnavigation", "Main navigation"),
                for feature in tabs.iter().copied() {
                    Destination { key: "{feature.path()}", feature, current: current == Some(feature), text_only: true }
                }
            }
            div { class: "top-end",
                Link {
                    class: "button icon-button",
                    to: "/settings",
                    "aria-label": l.t("Einstellungen", "Settings"),
                    "aria-current": if in_settings { "page" },
                    Symbol { icon: Icon::Settings }
                }
                WindowButtons {}
            }
        }
        if phase == Phase::Sample {
            aside { class: "sample-note", "aria-label": l.t("Beispiel", "Sample"),
                span { {l.t("Beispieldaten, alles erfunden.", "Sample data, all invented.")} }
                button { class: "plain", r#type: "button", onclick: move |_| session.sign_out(),
                    {l.t("Beispiel verlassen", "Leave the sample")}
                }
            }
        }
        main {
            class: "page {width}",
            Outlet::<Route> {}
            footer { class: "footer",
                if phase == Phase::Spotify {
                    span { "Powered by Spotify" }
                }
                Link { to: "/legal", {l.t("Rechtliches & Datenschutz", "Legal & Privacy")} }
            }
        }
        nav { class: "bottom glass slider narrow-only {bar_way}", "aria-label": l.t("Hauptnavigation", "Main navigation"),
            for feature in bar.iter().copied() {
                Destination { key: "{feature.path()}", feature, current: current == Some(feature), short: true }
            }
            if !more.is_empty() {
                button {
                    r#type: "button",
                    class: "destination",
                    "aria-current": if current.is_some_and(|f| more.contains(&f)) { "page" },
                    "aria-expanded": menu(),
                    onclick: move |_| menu.set(true),
                    Symbol { icon: Icon::More }
                    span { {l.t("Mehr", "More")} }
                    Count { value: more.iter().map(|f| ui.waiting_in(*f)).sum() }
                }
            }
        }
        if menu() {
            Menu { tabs, current, onclose: move |()| menu.set(false) }
        }
    }
}

/// Login in place of a page, which opens after signing in.
#[component]
fn Locked(path: String) -> Element {
    let session = use_context::<Session>();
    use_effect(move || session.remember(&path));
    rsx! {
        Login {}
    }
}

#[component]
fn Destination(
    feature: Feature,
    current: bool,
    #[props(default)] text_only: bool,
    /// The bar at the bottom has little room for a name.
    #[props(default)]
    short: bool,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let waiting = ui.waiting_in(feature);
    let name = match feature {
        Feature::League if short => l.t("Liga", "League"),
        _ => feature.name(l),
    };
    rsx! {
        Link {
            class: "destination",
            to: feature.path(),
            "aria-current": if current { "page" },
            "aria-label": label(ui, feature, name),
            if !text_only {
                Symbol { icon: feature.icon() }
            }
            span { "{name}" }
            Count { value: waiting }
        }
    }
}

fn label(ui: Ui, feature: Feature, name: &str) -> String {
    match (ui.waiting_in(feature), ui.language()) {
        (0, _) => name.to_string(),
        (n, Language::De) => format!("{name}, {n} offen"),
        (n, Language::En) => format!("{name}, {n} waiting"),
    }
}

#[component]
fn Count(value: usize) -> Element {
    if value == 0 {
        return rsx! {};
    }
    rsx! {
        span { class: "badge", "{value}" }
    }
}

/// Every destination, reachable from the top left on narrow screens.
#[component]
fn Menu(tabs: Vec<Feature>, current: Option<Feature>, onclose: EventHandler<()>) -> Element {
    let l = use_lang();
    rsx! {
        div { class: "menu",
            analytify_ui::Dialog { title: l.t("Menü", "Menu"), onclose,
                nav {
                    "aria-label": l.t("Alle Bereiche", "All destinations"),
                    // The page that is already open doesn't change the address.
                    onclick: move |_| onclose.call(()),
                    for feature in tabs {
                        Destination { key: "{feature.path()}", feature, current: current == Some(feature) }
                    }
                    Link { class: "destination", to: "/settings",
                        Symbol { icon: Icon::Settings }
                        span { {l.t("Einstellungen", "Settings")} }
                    }
                    Link { class: "destination", to: "/settings/appearance?topic=navigation",
                        Symbol { icon: Icon::Sliders }
                        span { {l.t("Untere Leiste anpassen", "Customise bottom bar")} }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deeper_pages_belong_to_their_feature() {
        assert_eq!(feature_of("/playlists/night"), Some(Feature::Playlists));
        assert_eq!(feature_of("/stats?open=track-1"), Some(Feature::Stats));
        assert_eq!(feature_of("/statsx"), None);
        assert_eq!(feature_of("/settings/appearance"), None);
    }

    #[test]
    fn every_page_has_its_place_in_the_field_of_dots() {
        let tabs = [Feature::Playlists, Feature::Stats, Feature::Friends];
        for (path, place) in [
            ("/", (0, 0)),
            ("/setup", (0, 1)),
            ("/legal?topic=terms", (0, 1)),
            // The features follow in the order of the tabs.
            ("/playlists", (1, 0)),
            ("/playlists/night", (1, 1)),
            ("/stats", (2, 0)),
            // Open details stay on the same page.
            ("/stats?open=track-1", (2, 0)),
            ("/friends#lena", (3, 0)),
            // The settings come last.
            ("/settings", (4, 0)),
            ("/settings/appearance?topic=glass", (4, 1)),
        ] {
            assert_eq!(place_of(path, &tabs), place, "{path}");
        }
    }
}
