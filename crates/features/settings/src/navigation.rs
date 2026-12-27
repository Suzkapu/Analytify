use crate::screen::Section;
use analytify_ui::{
    Feature, Icon, Language, Preferences, Steps, Symbol, rearranged, shift, use_lang, use_ui,
};
use dioxus::prelude::*;

/// What the bars show and in which order. Every change shows in the bar at once.
#[component]
pub fn NavigationSettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let device = l.t("Dieses Gerät", "This device");
    let can = ui.source.read().capabilities();
    let current = prefs.read();
    let (bar, more) = current.mobile_split(can);
    let room = current.bar_has_room(can);
    let tabs: Vec<_> = current
        .ordered_tabs()
        .into_iter()
        .filter(|f| f.available(can))
        .collect();
    let alone = bar.len() == 1;
    rsx! {
        Section { title: l.t("Leiste unten am Handy", "Bottom bar on phones"), scope: device,
            div { class: "stack bar-choice",
                p { {direction(l)} }
                h3 { {l.t("In der Leiste", "In the bar")} }
                Order {
                    items: bar,
                    onchange: move |order: Vec<Feature>| {
                        let all = rearranged(&prefs.peek().shortcuts, &order);
                        prefs.write().shortcuts = all;
                    },
                    onremove: move |feature| prefs.write().set_in_bar(can, feature, false),
                    keep: alone,
                }
                if !more.is_empty() {
                    h3 { {l.t("Unter „Mehr“", "Under “More”")} }
                    if !room {
                        small {
                            {l.t(
                                "Die Leiste ist voll. Nimm zuerst etwas heraus, um Platz zu machen.",
                                "The bar is full. Remove something first to make room.",
                            )}
                        }
                    }
                    ul { class: "order",
                        for feature in more {
                            li { key: "{feature.path()}",
                                Sign { feature }
                                button {
                                    r#type: "button",
                                    "aria-label": "{feature.name(l)}: {add(l)}",
                                    disabled: !room,
                                    onclick: move |_| prefs.write().set_in_bar(can, feature, true),
                                    Symbol { icon: Icon::Plus }
                                    {add(l)}
                                }
                            }
                        }
                    }
                }
                Restore {
                    onclick: move |()| {
                        let fresh = Preferences::default();
                        let mut prefs = prefs.write();
                        prefs.shortcuts = fresh.shortcuts;
                        prefs.outside_bar = fresh.outside_bar;
                    },
                }
            }
        }
        Section { title: l.t("Tabs oben in breiten Fenstern", "Tabs at the top in wide windows"), scope: device,
            p { {direction(l)} }
            Order {
                items: tabs,
                onchange: move |order: Vec<Feature>| {
                    let all = rearranged(&prefs.peek().tabs, &order);
                    prefs.write().tabs = all;
                },
            }
            Restore { onclick: move |()| prefs.write().tabs = Preferences::default().tabs }
        }
    }
}

fn direction(l: Language) -> &'static str {
    l.t(
        "Was hier oben steht, steht in der Leiste ganz links.",
        "The top entry here is the first one on the left.",
    )
}

fn add(l: Language) -> &'static str {
    l.t("Hinzufügen", "Add")
}

#[component]
fn Restore(onclick: EventHandler<()>) -> Element {
    let l = use_lang();
    rsx! {
        div {
            button { r#type: "button", onclick: move |_| onclick.call(()),
                {l.t("Standard wiederherstellen", "Restore defaults")}
            }
        }
    }
}

/// A destination with the symbol it has in the bar.
#[component]
fn Sign(feature: Feature) -> Element {
    let l = use_lang();
    rsx! {
        span { class: "sign", Symbol { icon: feature.icon() } }
        span { class: "grow", "{feature.name(l)}" }
    }
}

#[component]
fn Order(
    items: Vec<Feature>,
    onchange: EventHandler<Vec<Feature>>,
    /// Entries can be taken out of the list.
    onremove: Option<EventHandler<Feature>>,
    /// Nothing can be taken out right now.
    #[props(default)]
    keep: bool,
) -> Element {
    let l = use_lang();
    let count = items.len();
    rsx! {
        ol { class: "order",
            for (index , feature) in items.iter().copied().enumerate() {
                li { key: "{feature.path()}",
                    Sign { feature }
                    span { class: "acts",
                        Steps {
                            name: feature.name(l),
                            up: l.t("nach oben", "move up"),
                            down: l.t("nach unten", "move down"),
                            first: index == 0,
                            last: index + 1 == count,
                            onmove: {
                                let items = items.clone();
                                move |down| {
                                    let mut order = items.clone();
                                    shift(&mut order, index, down);
                                    onchange.call(order);
                                }
                            },
                        }
                        if let Some(onremove) = onremove {
                            button {
                                class: "icon-button plain",
                                r#type: "button",
                                "aria-label": "{feature.name(l)}: {l.t(\"aus der Leiste nehmen\", \"remove from the bar\")}",
                                disabled: keep,
                                onclick: move |_| onremove.call(feature),
                                Symbol { icon: Icon::Close }
                            }
                        }
                    }
                }
            }
        }
    }
}
