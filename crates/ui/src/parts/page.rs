use super::{Icon, Popover, Segmented, Switch, Symbol};
use crate::{Density, Feature, Language, Layout, Loaded, Status, Width, events, use_lang, use_ui};
use analytify_core::SourceError;
use dioxus::prelude::*;

const WORDMARK: &str = include_str!("../../../../docs/assets/brand/wordmark.svg");

/// The full name in the current accent colour.
#[component]
pub fn Wordmark() -> Element {
    // The artwork is ours and part of the build, so it is safe to insert as it is.
    let svg = WORDMARK
        .replace("#1ED760", "currentColor")
        .replace("<title>Analytify</title>", "");
    rsx! {
        span { class: "wordmark", role: "img", "aria-label": "Analytify", dangerous_inner_html: svg }
    }
}

/// Names the browser tab after the current page.
#[component]
pub fn TabTitle(text: String) -> Element {
    use_effect(use_reactive!(|text| analytify_platform::set_title(&text)));
    rsx! {}
}

/// The heading of a feature with its own actions, the view menu and the bell in a fixed order.
#[component]
pub fn PageHead(
    feature: Feature,
    #[props(default)] note: String,
    /// Offer full width and two columns for this content.
    #[props(default = true)]
    widths: bool,
    children: Element,
) -> Element {
    let l = use_lang();
    let name = feature.title(l);
    rsx! {
        TabTitle { text: "{name} · Analytify" }
        header { class: "page-head",
            div { class: "grow",
                h1 { "{name}" }
                if !note.is_empty() {
                    small { "{note}" }
                }
            }
            div { class: "actions",
                {children}
                ViewMenu { feature, widths }
                Bell { feature }
            }
        }
    }
}

/// Asks the source again. Stands first in the heading of every page with music.
#[component]
pub fn RefreshButton(onclick: EventHandler<()>) -> Element {
    let label = use_lang().t("Aktualisieren", "Refresh");
    rsx! {
        button {
            class: "icon-button",
            r#type: "button",
            "aria-label": label,
            title: label,
            onclick: move |_| onclick.call(()),
            Symbol { icon: Icon::Refresh }
        }
    }
}

/// The first line of a panel: what is in it, how many there are and what can be done here.
#[component]
pub fn PanelHead(title: String, count: Option<usize>, children: Element) -> Element {
    rsx! {
        div { class: "panel-head",
            h2 { "{title}"
                if let Some(count) = count {
                    " "
                    span { class: "count", "{count}" }
                }
            }
            {children}
        }
    }
}

/// Layout of one feature. Changes the same choice as Settings → Appearance.
#[component]
pub fn ViewMenu(feature: Feature, widths: bool) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let open = use_signal(|| false);
    rsx! {
        Popover { title: l.t("Ansicht", "View"), icon: Icon::View, open,
            LayoutChoice { feature, widths }
            Link { class: "text-link", to: "/settings/appearance",
                {l.t("Alle Ansichten in den Einstellungen", "All views in Settings")}
            }
        }
    }
}

#[component]
fn LayoutChoice(feature: Feature, widths: bool) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let layout = ui.prefs.read().layout(feature);
    let fallback = density_name(ui.prefs.read().density, l);
    let mut prefs = ui.prefs;
    let mut save = move |layout: Layout| {
        prefs.write().layouts.insert(feature, layout);
    };
    rsx! {
        Segmented {
            label: l.t("Darstellung", "Density"),
            options: vec![
                (None, format!("{} ({fallback})", l.t("Standard", "Default"))),
                (Some(Density::Normal), density_name(Density::Normal, l).to_string()),
                (Some(Density::Compact), density_name(Density::Compact, l).to_string()),
            ],
            value: layout.density,
            onchange: move |density| save(Layout { density, ..layout }),
        }
        if widths {
            Segmented {
                label: l.t("Breite", "Width"),
                options: vec![
                    (Width::Auto, "Auto".to_string()),
                    (Width::Centred, l.t("Zentriert", "Centred").to_string()),
                    (Width::Full, l.t("Volle Breite", "Full width").to_string()),
                    (Width::TwoColumns, l.t("Zwei Spalten", "Two columns").to_string()),
                ],
                value: layout.width,
                onchange: move |width| save(Layout { width, ..layout }),
            }
        }
    }
}

fn density_name(density: Density, l: Language) -> &'static str {
    match density {
        Density::Normal => "Normal",
        Density::Compact => l.t("Kompakt", "Compact"),
    }
}

/// Alerts of one feature on this device. Opening it changes nothing and asks for nothing.
#[component]
pub fn Bell(feature: Feature) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let open = use_signal(|| false);
    if events(feature).is_empty() {
        return rsx! {};
    }
    let muted = ui.prefs.read().is_muted(feature);
    let name = feature.name(l);
    let title = match (l, muted) {
        (Language::De, false) => format!("Hinweise für {name}"),
        (Language::De, true) => format!("Hinweise für {name}, stumm auf diesem Gerät"),
        (Language::En, false) => format!("Alerts for {name}"),
        (Language::En, true) => format!("Alerts for {name}, muted on this device"),
    };
    let mut prefs = ui.prefs;
    rsx! {
        Popover { title, icon: if muted { Icon::BellOff } else { Icon::Bell }, open,
            Switch {
                label: l.t("Auf diesem Gerät", "On this device"),
                hint: l.t(
                    "Gilt für diese Funktion. Offene Anfragen bleiben sichtbar.",
                    "Applies to this feature. Open requests stay visible.",
                ),
                checked: !muted,
                onchange: move |on: bool| prefs.write().set_muted(feature, !on),
            }
            p { class: "note",
                {l.t(
                    "Push ist auf diesem Gerät aus. Dafür braucht es den Analytify-Server, den es noch nicht gibt.",
                    "Push is off on this device. It needs the Analytify server, which does not exist yet.",
                )}
            }
            Link { class: "text-link", to: "/settings/notifications",
                {l.t("Alle Benachrichtigungen", "All notification settings")}
            }
        }
    }
}

/// Explains why there is nothing to see and what to do next.
#[component]
pub fn Notice(title: String, #[props(default)] text: String, children: Element) -> Element {
    rsx! {
        div { class: "notice",
            strong { "{title}" }
            if !text.is_empty() {
                p { "{text}" }
            }
            {children}
        }
    }
}

/// Loading and error states for data from the source. Shows nothing once the data is there.
#[component]
pub fn LoadState<T: 'static>(of: Loaded<T>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut renewing = ui.renewing;
    let has_data = of.data.read().is_some();
    match (of.status)() {
        Status::Ready => rsx! {},
        Status::Loading if has_data => rsx! {
            p { class: "note", role: "status", {l.t("Wird aktualisiert …", "Refreshing…")} }
        },
        Status::Loading => rsx! {
            p { class: "notice", role: "status", {l.t("Wird geladen …", "Loading…")} }
        },
        Status::Failed(error) => {
            let (title, text) = explain(error, l);
            let kept = l.t(
                "Du siehst den letzten geladenen Stand.",
                "You are seeing the last loaded result.",
            );
            rsx! {
                div { role: "alert",
                    Notice { title, text: if has_data { format!("{text} {kept}") } else { text.to_string() },
                        div { class: "actions",
                            if error == SourceError::Reconnect {
                                button { class: "primary", r#type: "button", onclick: move |_| renewing.set(true),
                                    {l.t("Neu verbinden", "Reconnect")}
                                }
                            } else if error != SourceError::Unsupported {
                                button { r#type: "button", onclick: move |_| of.retry(),
                                    Symbol { icon: Icon::Refresh }
                                    {l.t("Noch einmal versuchen", "Try again")}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn explain(error: SourceError, l: Language) -> (&'static str, &'static str) {
    match error {
        SourceError::Offline => (
            l.t("Keine Verbindung", "No connection"),
            l.t(
                "Prüfe deine Internetverbindung.",
                "Check your internet connection.",
            ),
        ),
        SourceError::Reconnect => (
            l.t("Spotify neu verbinden", "Reconnect Spotify"),
            l.t(
                "Die Anmeldung ist abgelaufen oder wurde beendet.",
                "Your sign-in expired or was revoked.",
            ),
        ),
        SourceError::Denied => (
            l.t("Kein Zugriff", "No access"),
            l.t(
                "Spotify lässt dieses Konto hier nicht zu. Trage es im Dashboard deiner Spotify-App unter „User Management“ ein.",
                "Spotify does not let this account in. Add it under “User Management” in the dashboard of your Spotify app.",
            ),
        ),
        SourceError::Busy => (
            l.t("Zu viele Anfragen", "Too many requests"),
            l.t(
                "Spotify nimmt gerade keine Anfragen an. Warte etwas, bevor du es wieder versuchst.",
                "Spotify is not taking requests right now. Wait a little before trying again.",
            ),
        ),
        SourceError::Permission => (
            l.t("Erlaubnis fehlt", "Permission needed"),
            l.t(
                "Spotify fragt dich danach, bevor Analytify das tun kann.",
                "Spotify asks you before Analytify can do this.",
            ),
        ),
        SourceError::Unsupported => (
            l.t("Nicht verfügbar", "Not available"),
            l.t(
                "Diese Datenquelle liefert das nicht.",
                "This source does not provide it.",
            ),
        ),
    }
}
