use super::{Icon, Symbol};
use crate::{Density, Feature, Width, use_lang, use_ui};
use analytify_core::{Art, Movement};
use dioxus::prelude::*;
use std::rc::Rc;

/// The picture of a song, artist or playlist.
///
/// A picture that can't be loaded gives way to a drawn one until the page opens again.
///
/// With a verified page at Spotify the picture links there. Without one it is only a picture.
#[component]
pub fn Cover(
    art: Art,
    name: String,
    url: Option<String>,
    #[props(default)] round: bool,
    /// The favourites. Sources have no picture for them.
    #[props(default)]
    heart: bool,
) -> Element {
    let l = use_lang();
    let class = if round { "cover round" } else { "cover" };
    let mut broken = use_signal(|| None::<String>);
    let picture = match art.image {
        Some(image) if *broken.read() != Some(image.clone()) => rsx! {
            img {
                src: "{image}",
                alt: "",
                loading: "lazy",
                decoding: "async",
                onerror: move |_| broken.set(Some(image.clone())),
            }
        },
        _ if heart => rsx! {
            span { class: "heart", Symbol { icon: Icon::Heart } }
        },
        _ => placeholder(art.seed),
    };
    match url {
        Some(url) => {
            let label = match l {
                crate::Language::De => format!("{name} in Spotify öffnen"),
                crate::Language::En => format!("Open {name} in Spotify"),
            };
            rsx! {
                a { class, href: "{url}", target: "_blank", rel: "noopener", "aria-label": label, {picture} }
            }
        }
        None => rsx! {
            span { class, "aria-hidden": "true", {picture} }
        },
    }
}

/// Draws a small poster from a number. The same number always gives the same picture.
fn placeholder(seed: u32) -> Element {
    let hue = seed % 360;
    let other = (hue + 40 + seed / 360 % 150) % 360;
    let turn = seed / 7 % 360;
    let size = 24 + seed / 11 % 22;
    let shift = 20 + seed / 13 % 60;
    let shape = match seed / 17 % 5 {
        0 => rsx! {
            circle { cx: shift, cy: "62", r: size, fill: "hsl({other} 62% 62%)" }
            circle { cx: shift, cy: "62", r: size / 2, fill: "hsl({hue} 45% 24%)" }
        },
        1 => rsx! {
            for i in 0..5 {
                rect { x: "-30", y: i * 22, width: "160", height: "10", fill: "hsl({other} 55% {40 + i * 8}%)" }
            }
        },
        2 => rsx! {
            path { d: "M-40 80 Q20 {shift} 50 70 T140 50 V160 H-40z", fill: "hsl({other} 55% 48%)" }
            path { d: "M-40 100 Q20 {shift + 30} 60 88 T140 80 V160 H-40z", fill: "hsl({other} 60% 66%)" }
        },
        3 => rsx! {
            rect { x: "20", y: "20", width: "60", height: "60", fill: "hsl({other} 60% 60%)" }
            rect { x: "38", y: "38", width: "60", height: "60", fill: "hsl({hue} 50% 40%)" }
        },
        _ => rsx! {
            for i in 1..5 {
                circle { cx: "50", cy: "50", r: i * 12, fill: "none", stroke: "hsl({other} 65% 66%)", stroke_width: "4" }
            }
        },
    };
    rsx! {
        svg { view_box: "0 0 100 100", preserve_aspect_ratio: "xMidYMid slice",
            rect { width: "100", height: "100", fill: "hsl({hue} 42% 26%)" }
            g { transform: "rotate({turn} 50 50)", {shape} }
        }
    }
}

#[component]
pub fn SearchField(
    label: String,
    value: String,
    oninput: EventHandler<String>,
    /// Active filters, shown in front of the text and removable one by one.
    children: Element,
) -> Element {
    let l = use_lang();
    // Apps answer a key press a moment later than the website. Writing the text back into the
    // field would then swallow quick typing, so the field is only replaced for a change from
    // outside, such as clearing the search.
    let mut typed = use_signal(|| value.clone());
    let mut version = use_signal(|| 0);
    use_effect(use_reactive!(|value| {
        if *typed.peek() != value {
            typed.set(value);
            version += 1;
        }
    }));
    rsx! {
        div { class: "search",
            Symbol { icon: Icon::Search }
            {children}
            // A key only replaces something inside a list.
            for version in [version()] {
                input {
                    key: "{version}",
                    r#type: "text",
                    inputmode: "search",
                    enterkeyhint: "search",
                    autocomplete: "off",
                    placeholder: "{label}",
                    "aria-label": "{label}",
                    initial_value: "{value}",
                    oninput: move |event| {
                        typed.set(event.value());
                        oninput.call(event.value());
                    },
                }
            }
            if !value.is_empty() {
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    "aria-label": l.t("Suche leeren", "Clear search"),
                    onclick: move |_| oninput.call(String::new()),
                    Symbol { icon: Icon::Close }
                }
            }
        }
    }
}

/// The container for repeated items. Follows the layout chosen for the feature.
#[component]
pub fn Collection(
    feature: Feature,
    /// Rows only, for content where tiles make no sense.
    #[props(default)]
    rows: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let prefs = use_ui().prefs;
    let compact = rows || prefs.read().density_of(feature) == Density::Compact;
    let columns = prefs.read().layout(feature).width == Width::TwoColumns;
    let per_row = prefs
        .read()
        .per_row_of(feature)
        .count()
        .filter(|_| !compact);
    rsx! {
        ul {
            class: "collection {class}",
            class: if compact { "rows" } else { "tiles" },
            class: if columns { "columns" },
            class: if per_row.is_some() { "per-row" },
            class: if per_row > Some(2) { "small-cards" },
            style: per_row.map(|count| format!("--per-row:{count}")),
            {children}
        }
    }
}

/// The part of an item that opens its details. Takes the focus back when the details close.
#[component]
pub fn Row(
    active: bool,
    /// True while the details of any item are open.
    any_open: bool,
    onclick: EventHandler<()>,
    children: Element,
) -> Element {
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let mut was_active = use_signal(|| active);
    use_effect(use_reactive!(|(active, any_open)| {
        let closed = *was_active.peek() && !active && !any_open;
        was_active.set(active);
        if closed && let Some(element) = element.peek().clone() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    }));
    rsx! {
        button {
            class: "entry",
            r#type: "button",
            "aria-expanded": active,
            onmounted: move |event| element.set(Some(event.data())),
            onclick: move |_| onclick.call(()),
            {children}
        }
    }
}

/// A list with optional details. They sit beside the list, or in a sheet if both do not fit.
#[component]
pub fn Split(
    open: bool,
    title: String,
    onclose: EventHandler<()>,
    list: Element,
    details: Element,
) -> Element {
    let l = use_lang();
    rsx! {
        div {
            class: if open { "split open" } else { "split" },
            onkeydown: move |event| {
                if open && event.key() == Key::Escape {
                    onclose.call(());
                }
            },
            div { class: "split-list", {list} }
            if open {
                div { class: "backdrop sheet-only", onclick: move |_| onclose.call(()) }
                aside { class: "details", "aria-label": "{title}",
                    div { class: "layer-head",
                        h2 { "{title}" }
                        button {
                            class: "icon-button plain",
                            r#type: "button",
                            "aria-label": l.t("Details schließen", "Close details"),
                            onclick: move |_| onclose.call(()),
                            Symbol { icon: Icon::Close }
                        }
                    }
                    div { class: "layer-body", {details} }
                }
            }
        }
    }
}

/// Loads the next part of a long list when it scrolls into view or on request.
#[component]
pub fn ShowMore(shown: usize, total: usize, onmore: EventHandler<()>) -> Element {
    let l = use_lang();
    if shown >= total {
        return rsx! {};
    }
    let progress = match l {
        crate::Language::De => format!("{} von {}", l.number(shown), l.number(total)),
        crate::Language::En => format!("{} of {}", l.number(shown), l.number(total)),
    };
    rsx! {
        div {
            class: "show-more",
            onvisible: move |event| {
                if event.is_intersecting().unwrap_or(false) {
                    onmore.call(());
                }
            },
            small { "{progress}" }
            button { r#type: "button", onclick: move |_| onmore.call(()),
                {l.t("Mehr anzeigen", "Show more")}
            }
        }
    }
}

#[component]
pub fn MovementBadge(movement: Movement) -> Element {
    let l = use_lang();
    let (class, sign, text) = match movement {
        Movement::Up { from, by } => (
            "up",
            format!("↑ {by}"),
            match l {
                crate::Language::De => format!("{by} Plätze hoch, vorher #{from}"),
                crate::Language::En => format!("Up {by} places, from #{from}"),
            },
        ),
        Movement::Down { from, by } => (
            "down",
            format!("↓ {by}"),
            match l {
                crate::Language::De => format!("{by} Plätze runter, vorher #{from}"),
                crate::Language::En => format!("Down {by} places, from #{from}"),
            },
        ),
        Movement::Same => (
            "same",
            "–".into(),
            l.t("Unverändert", "Unchanged").to_string(),
        ),
        Movement::New => (
            "new",
            format!("● {}", l.t("Neu", "New")),
            l.t(
                "Neu, stand in der früheren Liste nicht",
                "New, missing from the earlier list",
            )
            .to_string(),
        ),
        Movement::Unknown => (
            "same",
            "?".into(),
            l.t(
                "Nicht in der früheren Liste, die aber unvollständig sein kann",
                "Not in the earlier list, which may be incomplete",
            )
            .to_string(),
        ),
    };
    rsx! {
        span { class: "movement {class}", title: "{text}",
            span { "aria-hidden": "true", "{sign}" }
            span { class: "sr", "{text}" }
        }
    }
}

/// Marks one of the biggest climbs.
#[component]
pub fn Flame() -> Element {
    let l = use_lang();
    rsx! {
        span { class: "flame", title: l.t("Einer der größten Aufstiege", "One of the biggest climbs"),
            Symbol { icon: Icon::Flame }
        }
    }
}
