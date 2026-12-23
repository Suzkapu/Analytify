use crate::{Combined, Region};
use analytify_ui::use_lang;
use dioxus::prelude::*;

/// What a region is called, for example “Only in Morning”.
pub fn region_name(region: Region, names: &[String; 2], l: analytify_ui::Language) -> String {
    let only = l.t("Nur in", "Only in");
    match region {
        Region::Both => l.t("In beiden", "In both").to_string(),
        Region::OnlyFirst => format!("{only} {}", names[0]),
        Region::OnlySecond => format!("{only} {}", names[1]),
        Region::All => l.t("Alle Songs", "All songs").to_string(),
    }
}

/// Two overlapping circles. Every part can be pressed, and the same choices follow as buttons.
#[component]
pub fn Venn(
    combined: Combined,
    names: [String; 2],
    /// `None` while a manual selection is shown.
    region: Option<Region>,
    onselect: EventHandler<Region>,
) -> Element {
    let l = use_lang();
    let part = |r: Region| {
        let on = region == Some(r) || region == Some(Region::All);
        if on { "part on" } else { "part" }
    };
    // Both circles have radius 80. They meet at x = 150, 60 above and below the middle.
    let first = "M150 40a80 80 0 1 0 0 120a80 80 0 0 1 0-120z";
    let second = "M150 40a80 80 0 1 1 0 120a80 80 0 0 0 0-120z";
    let both = "M150 40a80 80 0 0 1 0 120a80 80 0 0 1 0-120z";
    rsx! {
        div { class: "venn",
            svg { view_box: "8 14 284 172", "aria-hidden": "true",
                path { class: part(Region::OnlyFirst), d: first, onclick: move |_| onselect.call(Region::OnlyFirst) }
                path { class: part(Region::OnlySecond), d: second, onclick: move |_| onselect.call(Region::OnlySecond) }
                path { class: part(Region::Both), d: both, onclick: move |_| onselect.call(Region::Both) }
                text { class: part(Region::OnlyFirst), x: "66", y: "108", {l.number(combined.count(Region::OnlyFirst))} }
                text { class: part(Region::Both), x: "150", y: "108", {l.number(combined.count(Region::Both))} }
                text { class: part(Region::OnlySecond), x: "234", y: "108", {l.number(combined.count(Region::OnlySecond))} }
            }
            div { class: "regions", role: "group", "aria-label": l.t("Songs zeigen", "Show songs"),
                for option in Region::ALL {
                    button {
                        key: "{option:?}",
                        r#type: "button",
                        "aria-pressed": region == Some(option),
                        onclick: move |_| onselect.call(option),
                        span { class: "grow", {region_name(option, &names, l)} }
                        strong { class: "numbers", {l.number(combined.count(option))} }
                    }
                }
            }
        }
    }
}
