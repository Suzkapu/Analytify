use crate::{navigation::NavigationSettings, screen::Section};
use analytify_ui::{
    Background, CompareStart, Density, Dropdown, Feature, Glass, Language, Layout, Palette, PerRow,
    Segmented, Switch, highlight_label, per_row_label, use_ui,
};
use dioxus::prelude::*;

/// Palette and background with a small ranking as preview. Shared by Login and Settings.
#[component]
pub fn AppearancePanel() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let shown = prefs.read().active_background((ui.system_dark)());
    let palette = prefs.read().palette;
    let follow = prefs.read().follow_system;
    let dark = (ui.system_dark)();
    rsx! {
        div { class: "stack",
            h3 { {l.t("Farbe", "Palette")} }
            div { class: "swatches", role: "group", "aria-label": l.t("Farbe", "Palette"),
                for option in Palette::ALL {
                    Swatch {
                        key: "{option.name()}",
                        name: option.name(),
                        color: option.swatch(),
                        active: option == palette,
                        onclick: move |()| prefs.write().palette = option,
                    }
                }
            }
            h3 { {l.t("Hintergrund", "Background")} }
            div { class: "swatches", role: "group", "aria-label": l.t("Hintergrund", "Background"),
                for option in Background::ALL {
                    Swatch {
                        key: "{option.name()}",
                        name: option.name(),
                        color: option.swatch(),
                        active: option == shown,
                        onclick: move |()| {
                            let mut prefs = prefs.write();
                            // With the system switch on, the choice belongs to the current half.
                            match (prefs.follow_system, dark) {
                                (false, _) => prefs.background = option,
                                (true, true) => prefs.night_background = option,
                                (true, false) => prefs.day_background = option,
                            }
                        },
                    }
                }
            }
            Switch {
                label: l.t("Mit dem System wechseln", "Switch with the system"),
                hint: if follow {
                    l.t(
                        "Merkt sich je einen Hintergrund für hell und dunkel.",
                        "Remembers one background each for light and dark.",
                    )
                } else {
                    ""
                },
                checked: follow,
                onchange: move |on| prefs.write().follow_system = on,
            }
            ul { class: "collection rows preview", "aria-hidden": "true",
                for (rank, title, artist, change) in [
                    (1, "Leise Räume", "Theo Winterberg", "–"),
                    (2, "Uferlicht", "Mira Vale", "↑ 12"),
                    (3, "Night Swim", "Neon Atlas", "↓ 1"),
                ] {
                    li { key: "{rank}", class: "item",
                        strong { class: "numbers", "{rank}" }
                        span { class: "grow",
                            strong { "{title}" }
                            br {}
                            small { "{artist}" }
                        }
                        span { class: "movement", class: if rank == 2 { "up" }, "{change}" }
                    }
                }
            }
        }
    }
}

#[component]
fn Swatch(name: String, color: String, active: bool, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": active,
            onclick: move |_| onclick.call(()),
            span { class: "dot", style: "background:{color}", "aria-hidden": "true" }
            "{name}"
        }
    }
}

/// How see-through everything is.
#[component]
pub fn GlassSettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let current = prefs.read().glass;
    rsx! {
        Section { title: l.t("Glas", "Glass"), scope: l.t("Dieses Gerät", "This device"),
            Segmented {
                label: l.t("Glas", "Glass"),
                options: vec![
                    (Glass::Full, l.t("Voll", "Full").to_string()),
                    (Glass::Soft, l.t("Wenig", "Soft").to_string()),
                    (Glass::Off, l.t("Aus", "Off").to_string()),
                ],
                value: current,
                onchange: move |glass| prefs.write().glass = glass,
            }
        }
    }
}

#[component]
pub fn AppearanceSettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let current = prefs.read().clone();
    let device = l.t("Dieses Gerät", "This device");
    let can = ui.source.read().capabilities();
    let features: Vec<_> = Feature::ALL
        .into_iter()
        .filter(|f| f.available(can))
        .collect();
    rsx! {
        Section { title: l.t("Farben", "Colours"), scope: device,
            AppearancePanel {}
        }
        GlassSettings {}
        Section { title: l.t("Sprache", "Language"), scope: device,
            Segmented {
                label: l.t("Sprache", "Language"),
                options: vec![
                    (None, l.t("Wie am Gerät", "Same as device").to_string()),
                    (Some(Language::De), "Deutsch".to_string()),
                    (Some(Language::En), "English".to_string()),
                ],
                value: current.language,
                onchange: move |language| prefs.write().language = language,
            }
        }
        Section { title: l.t("Ansicht", "Layout"), scope: device,
            Segmented {
                label: l.t("Standard für alle Listen", "Default for all lists"),
                options: vec![
                    (Density::Normal, "Normal".to_string()),
                    (Density::Compact, l.t("Kompakt", "Compact").to_string()),
                ],
                value: current.density,
                onchange: move |density| prefs.write().density = density,
            }
            h3 { {per_row_label(l)} }
            Segmented {
                label: per_row_label(l),
                options: PerRow::ALL.map(|n| (n, n.name())).to_vec(),
                value: current.per_row,
                onchange: move |per_row| prefs.write().per_row = per_row,
            }
            Switch {
                label: highlight_label(l),
                hint: "Stats",
                checked: current.highlight_first,
                onchange: move |on| prefs.write().highlight_first = on,
            }
            h3 { {l.t("Je Funktion", "By feature")} }
            div { class: "stack tight",
                for feature in features {
                    div { key: "{feature.path()}", class: "line between",
                        span { "{feature.name(l)}" }
                        Dropdown {
                            title: feature.name(l),
                            options: vec![
                                (None, l.t("Standard", "Use default").to_string()),
                                (Some(Density::Normal), "Normal".to_string()),
                                (Some(Density::Compact), l.t("Kompakt", "Compact").to_string()),
                            ],
                            value: current.layout(feature).density,
                            onchange: move |density| {
                                let mut prefs = prefs.write();
                                let layout = Layout { density, ..prefs.layout(feature) };
                                prefs.layouts.insert(feature, layout);
                            },
                        }
                    }
                }
            }
        }
        if can.saved_rankings {
            Section { title: "Stats", scope: device,
                p { {l.t("Womit soll Stats beim Öffnen vergleichen?", "What should Stats compare with when it opens?")} }
                Segmented {
                    label: l.t("Vergleich beim Öffnen", "Comparison on opening"),
                    options: vec![
                        (CompareStart::Off, l.t("Nicht vergleichen", "Off").to_string()),
                        (CompareStart::Previous, l.t("Voriges Ranking", "Previous ranking").to_string()),
                        (CompareStart::WeekEarlier, l.t("Eine Woche davor", "One week earlier").to_string()),
                        (CompareStart::MonthEarlier, l.t("Einen Monat davor", "One month earlier").to_string()),
                    ],
                    value: current.compare_start,
                    onchange: move |start| prefs.write().compare_start = start,
                }
            }
        }
        NavigationSettings {}
    }
}
