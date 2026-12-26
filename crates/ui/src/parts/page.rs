use super::{Icon, Link, Popover, Segmented, Switch, Symbol, layers::on_animation_end};
use crate::{
    Density, Feature, Language, Layout, Loaded, PerRow, Status, Width, events, use_lang, use_ui,
};
use analytify_core::SourceError;
use dioxus::prelude::*;
use std::pin::Pin;

const WORDMARK: &str = include_str!("../../../../docs/assets/brand/wordmark.svg");

/// The way of the A from the middle of the start into the name.
#[derive(Clone, Copy, PartialEq)]
enum Flight {
    /// The name is there, the start still shows its own A.
    Waiting,
    /// To this middle and with this size, in pixels of the window.
    To([f64; 3]),
    Over,
}

/// Lets the first name of the app take over the A of the start, see `index.html`.
#[derive(Clone, Copy)]
pub struct Arrival {
    open: Signal<bool>,
    landed: Signal<bool>,
    /// A name is on its way and waits for the end of its animation.
    moving: Signal<bool>,
    ended: Signal<bool>,
    ready: Ready,
}

/// The animations of the name in `index.html`, while it waits for the A and while it takes it over.
const OF_THE_NAME: [&str; 2] = ["unseen", "replaced"];

/// Waits until the A may leave. The answer is no when the start is over by then.
type Ready = fn() -> Pin<Box<dyn Future<Output = bool>>>;

impl Arrival {
    /// Call once in the root component. Only a name in the very first picture counts, a later one
    /// simply shows.
    pub fn provide(ready: Ready) -> Self {
        let mut arrival = use_context_provider(|| Self {
            open: Signal::new(true),
            landed: Signal::new(false),
            moving: Signal::new(false),
            ended: Signal::new(false),
            ready,
        });
        use_effect(move || arrival.open.set(false));
        arrival
    }

    /// The A has arrived. From then on the start has to stay away, otherwise it would play again as
    /// soon as the flight no longer applies.
    pub fn is_over(self) -> bool {
        (self.landed)()
    }

    /// Belongs on the root element. The name itself can be gone before its animation ends, and would
    /// leave its listener behind.
    pub fn listener(mut self) -> Vec<Attribute> {
        on_animation_end((self.moving)(), move |name| {
            if OF_THE_NAME.contains(&name.as_str()) {
                self.moving.set(false);
                self.ended.set(true);
            }
        })
    }
}

/// Middle and size of the start's logo when its A covers the A of a name at this place. Both parts
/// are in the brand files: the logo is 1600 wide with the A in its middle, the name is 1717 wide.
fn target(left: f64, top: f64, width: f64) -> [f64; 3] {
    let unit = width / 1717.0;
    [
        left + 231.45 * unit,
        top + 203.9 * unit,
        1600.0 * 398.9 / 1535.3 * unit,
    ]
}

/// The full name in the current accent colour.
#[component]
pub fn Wordmark() -> Element {
    // The artwork is ours and part of the build, so it is safe to insert as it is.
    let svg = WORDMARK
        .replace("#1ED760", "currentColor")
        .replace("<title>Analytify</title>", "");
    let still = use_ui().prefs.peek().less_motion;
    let arrival = use_hook(try_consume_context::<Arrival>).filter(|_| !still);
    let mut flight = use_signal(|| match arrival {
        Some(arrival) if *arrival.open.peek() => Flight::Waiting,
        _ => Flight::Over,
    });
    let land = move || {
        if let (Flight::To(_), Some(mut arrival)) = (*flight.peek(), arrival) {
            arrival.landed.set(true);
        }
    };
    use_drop(move || {
        land();
        if let Some(mut arrival) = arrival
            && *flight.peek() != Flight::Over
        {
            arrival.moving.set(false);
        }
    });
    use_effect(move || {
        if arrival.is_some_and(|a| (a.ended)()) && *flight.peek() != Flight::Over {
            land();
            flight.set(Flight::Over);
        }
    });
    let class = match flight() {
        Flight::Waiting => "arriving",
        Flight::To(_) => "flying",
        Flight::Over => "",
    };
    rsx! {
        span {
            class: "wordmark {class}",
            role: "img",
            "aria-label": "Analytify",
            onmounted: move |event| async move {
                let (Flight::Waiting, Some(mut arrival)) = (*flight.peek(), arrival) else {
                    return;
                };
                arrival.moving.set(true);
                let ready = (arrival.ready)().await;
                let place = event.data().get_client_rect().await;
                // It may have taken too long, then the name shows already.
                if *flight.peek() != Flight::Waiting {
                    return;
                }
                match place {
                    Ok(place) if ready && place.width() > 0.0 => {
                        let to = target(place.min_x(), place.min_y(), place.width());
                        flight.set(Flight::To(to));
                    }
                    // Without a flight no animation ends, so nobody may wait for one.
                    _ => {
                        arrival.moving.set(false);
                        flight.set(Flight::Over);
                    }
                }
            },
            dangerous_inner_html: svg,
        }
        if let Flight::To([x, y, size]) = flight() {
            style { dangerous_inner_html: "#splash{{--x:{x}px;--y:{y}px;--size:{size}px}}" }
        }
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

/// Provided by an app that has no settings of its own.
#[derive(Clone, Copy)]
pub struct NoSettings;

/// Leads to a page of the settings, if the app has them.
#[component]
pub fn SettingsLink(to: String, children: Element) -> Element {
    if use_hook(try_consume_context::<NoSettings>).is_some() {
        return rsx! {};
    }
    rsx! {
        Link { class: "text-link", to, {children} }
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
            SettingsLink { to: "/settings/appearance",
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
    let row_fallback = ui.prefs.read().per_row.name();
    let cards = ui.prefs.read().density_of(feature) == Density::Normal;
    let highlight = ui.prefs.read().highlight_first;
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
        if cards {
            div { class: "stack tight phone-only",
                h3 { "aria-hidden": "true", {per_row_label(l)} }
                Segmented {
                    label: per_row_label(l),
                    options: std::iter::once((None, format!("{} ({row_fallback})", l.t("Standard", "Default"))))
                        .chain(PerRow::ALL.into_iter().filter(|n| n.count().is_some()).map(|n| (Some(n), n.name())))
                        .collect::<Vec<_>>(),
                    value: layout.per_row,
                    onchange: move |per_row| save(Layout { per_row, ..layout }),
                }
            }
        }
        if feature == Feature::Stats {
            Switch {
                label: highlight_label(l),
                checked: highlight,
                onchange: move |on| prefs.write().highlight_first = on,
            }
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

pub fn per_row_label(l: Language) -> &'static str {
    l.t("Karten pro Zeile am Handy", "Cards per row on a phone")
}

pub fn highlight_label(l: Language) -> &'static str {
    l.t("Platz 1 hervorheben", "Highlight first place")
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
    // Without settings nobody could turn alerts on, and no server sends any.
    let settings = use_hook(try_consume_context::<NoSettings>).is_none();
    if events(feature).is_empty() || !settings {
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
            SettingsLink { to: "/settings/notifications",
                {l.t("Alle Benachrichtigungen", "All notification settings")}
            }
        }
    }
}

/// Explains why there is nothing to see and what to do next.
#[component]
pub fn Notice(
    title: String,
    #[props(default)] text: String,
    /// Stands in place of a whole page and gives it its name.
    #[props(default)]
    page: bool,
    children: Element,
) -> Element {
    rsx! {
        if page {
            TabTitle { text: "{title} · Analytify" }
        }
        div { class: "notice",
            if page {
                h1 { "{title}" }
            } else {
                strong { "{title}" }
            }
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

/// What went wrong in a few words, and what helps.
pub fn explain(error: SourceError, l: Language) -> (&'static str, &'static str) {
    match error {
        SourceError::Offline => (
            l.t("Keine Verbindung", "No connection"),
            l.t(
                "Prüfe deine Internetverbindung.",
                "Check your internet connection.",
            ),
        ),
        SourceError::Unreadable => (
            l.t("Unerwartete Antwort", "Unexpected answer"),
            l.t(
                "Spotify hat anders geantwortet, als Analytify es kennt. Deine Verbindung ist in Ordnung. Vielleicht hilft eine neuere Version von Analytify.",
                "Spotify answered in a way that Analytify does not know. Your connection is fine. A newer version of Analytify may help.",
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
        SourceError::UsedUp => (
            l.t("Abfragen aufgebraucht", "Limit reached"),
            l.t(
                "Spotify gibt deiner Spotify-App vorübergehend keine Daten mehr. Das kann Stunden dauern, danach geht es von selbst weiter.",
                "Spotify has paused data for your Spotify app. This can take hours, then it works again by itself.",
            ),
        ),
        SourceError::Failed => (
            l.t("Störung bei Spotify", "Problem at Spotify"),
            l.t(
                "Bei Spotify ist etwas schiefgegangen. An deinem Internet liegt es nicht. Versuche es später noch einmal.",
                "Something went wrong at Spotify. Your internet is fine. Try again later.",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_covers_the_a_of_the_name() {
        // At the size of the brand file.
        let [x, y, size] = target(10.0, 20.0, 1717.0);
        assert_eq!([x.round(), y.round()], [241.0, 224.0]);
        // The A is 1535.3 of 1600 wide in the logo and 398.9 wide in the name.
        assert!((size * 1535.3 / 1600.0 - 398.9).abs() < 0.01);
        // Half as large.
        assert_eq!(target(0.0, 0.0, 858.5)[2], size / 2.0);
    }
}
