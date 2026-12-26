use crate::agreement::{accept, is_accepted};
use analytify_platform as platform;
use analytify_settings::AppearancePanel;
use analytify_ui::{Dialog, Icon, Language, Link, Symbol, TabTitle, Wordmark, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

/// Why the last attempt to sign in did not work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    InvalidId,
    Storage,
    Cancelled,
    /// Spotify refused the account or the app.
    Denied,
    /// The session is over. The saved ID still works.
    Expired,
    Offline,
    /// Spotify answered in a way that this version does not understand.
    Unreadable,
    Busy,
    /// Spotify itself had a problem.
    Failed,
}

impl Problem {
    fn text(self, l: Language) -> &'static str {
        match self {
            Self::InvalidId => l.t(
                "Die Client-ID hat 32 Zeichen, nur Ziffern und die Buchstaben a bis f. Kopiere sie aus dem Dashboard.",
                "The client ID has 32 characters, only digits and the letters a to f. Copy it from the dashboard.",
            ),
            Self::Storage => l.t(
                "Analytify darf hier nichts speichern. Erlaube im Browser Websitedaten, damit die Anmeldung klappt.",
                "Analytify can’t save anything here. Allow site data in the browser so that signing in works.",
            ),
            Self::Cancelled => l.t(
                "Die Anmeldung wurde abgebrochen. Du kannst es noch einmal versuchen.",
                "The sign-in was cancelled. You can try again.",
            ),
            Self::Denied => l.t(
                "Spotify lässt dieses Konto nicht zu. Trage es im Dashboard deiner Spotify-App unter „User Management“ ein.",
                "Spotify does not let this account in. Add it under “User Management” in the dashboard of your Spotify app.",
            ),
            Self::Expired => l.t(
                "Deine Anmeldung ist abgelaufen. Verbinde Spotify neu.",
                "Your sign-in expired. Reconnect Spotify.",
            ),
            Self::Offline => l.t(
                "Spotify ist gerade nicht erreichbar. Prüfe deine Verbindung und versuche es noch einmal.",
                "Spotify can’t be reached right now. Check your connection and try again.",
            ),
            Self::Unreadable => l.t(
                "Spotify hat anders geantwortet, als Analytify es kennt. Vielleicht hilft eine neuere Version von Analytify.",
                "Spotify answered in a way that Analytify does not know. A newer version of Analytify may help.",
            ),
            Self::Busy => l.t(
                "Spotify nimmt gerade keine Anfragen an. Warte etwas, bevor du es wieder versuchst.",
                "Spotify is not taking requests right now. Wait a little before trying again.",
            ),
            Self::Failed => l.t(
                "Spotify hat gerade eine Störung. Versuche es später noch einmal.",
                "Spotify has a problem right now. Try again later.",
            ),
        }
    }
}

/// The first screen on a new device or after signing out.
#[component]
pub fn LoginScreen(
    problem: Option<Problem>,
    /// The app contains a music service to sign in to.
    connectable: bool,
    /// A client ID is saved, so setup can be skipped.
    returning: bool,
    onreconnect: EventHandler<()>,
    onsample: EventHandler<()>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut appearance = use_signal(|| false);
    // New terms have to be read first, even with a saved ID.
    let direct = returning && is_accepted();
    rsx! {
        TabTitle { text: "Analytify" }
        main { class: "login",
            div { class: "login-card",
                h1 { Wordmark {} }
                p {
                    {l.t(
                        "Entdecke deine Top-Songs, deinen Hörverlauf und deine Playlists.",
                        "Explore your top songs, listening history and playlists.",
                    )}
                }
                if let Some(problem) = problem {
                    p { class: "problem", role: "alert", {problem.text(l)} }
                }
                if !connectable {
                    // The sample is the only way in, so it comes first.
                    button { class: "primary", r#type: "button", onclick: move |_| onsample.call(()),
                        {l.t("Mit Beispieldaten ausprobieren", "Try it with sample data")}
                    }
                } else if direct {
                    button { class: "primary", r#type: "button", onclick: move |_| onreconnect.call(()),
                        Symbol { icon: Icon::ArrowOut }
                        {l.t("Mit Spotify verbinden", "Connect Spotify")}
                    }
                    Link { class: "button", to: "/setup", {l.t("Verbindung ändern", "Change connection")} }
                } else {
                    Link { class: "button primary", to: "/setup",
                        Symbol { icon: Icon::ArrowOut }
                        {l.t("Mit Spotify verbinden", "Connect Spotify")}
                    }
                }
                button { class: "look", r#type: "button", onclick: move |_| appearance.set(true),
                    Symbol { icon: Icon::Palette }
                    {l.t("Darstellung", "Appearance")}
                }
                div { class: "login-links",
                    if connectable {
                        button { class: "plain quiet", r#type: "button", onclick: move |_| onsample.call(()),
                            {l.t("Mit Beispieldaten ausprobieren", "Try it with sample data")}
                        }
                    }
                    Link { class: "text-link quiet", to: "/legal", {l.t("Rechtliches & Datenschutz", "Legal & Privacy")} }
                }
            }
        }
        if appearance() {
            AppearanceDialog { onclose: move |()| appearance.set(false) }
        }
    }
}

/// Changes show at once. Cancel brings the previous look back.
#[component]
fn AppearanceDialog(onclose: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let before = use_hook(|| prefs.peek().clone());
    let cancel = use_callback(move |()| {
        prefs.set(before.clone());
        onclose.call(());
    });
    rsx! {
        Dialog { title: l.t("Darstellung", "Appearance"), onclose: cancel,
            AppearancePanel {}
            div { class: "actions end",
                button { r#type: "button", onclick: move |_| cancel.call(()), {l.t("Abbrechen", "Cancel")} }
                button { class: "primary", r#type: "button", onclick: move |_| onclose.call(()),
                    {l.t("Übernehmen", "Apply")}
                }
            }
        }
    }
}

/// Registering an app at Spotify, once per device.
#[component]
pub fn SetupScreen(
    /// The address that has to be registered at Spotify.
    redirect: String,
    /// What was typed before leaving for the dashboard or the legal page.
    draft: String,
    problem: Option<Problem>,
    ondraft: EventHandler<String>,
    /// Whether a text can be a client ID at all.
    valid: Callback<String, bool>,
    onconnect: EventHandler<String>,
) -> Element {
    let l = use_ui().language();
    let mut wrong = use_signal(|| problem == Some(Problem::InvalidId));
    let mut field = use_signal(|| None::<Rc<MountedData>>);
    let mut id = use_signal(|| draft);
    let mut copied = use_signal(|| None::<bool>);
    let address = redirect.clone();
    rsx! {
        TabTitle { text: "{l.t(\"Spotify verbinden\", \"Connect Spotify\")} · Analytify" }
        header { class: "setup-bar",
            Link { class: "button plain", to: "/", back: true,
                Symbol { icon: Icon::Back }
                {l.t("Zurück", "Back")}
            }
        }
        main { class: "page centred setup",
            h1 { {l.t("Spotify verbinden", "Connect Spotify")} }
            p {
                {l.t(
                    "Dafür brauchst du einmal eine eigene App im Spotify-Dashboard und Spotify Premium. Das dauert ein paar Minuten.",
                    "You need your own app in the Spotify dashboard once, and Spotify Premium. This takes a few minutes.",
                )}
            }
            ol { class: "setup-steps",
                li {
                    div { class: "stack tight",
                        h2 { {l.t("App anlegen", "Create an app")} }
                        p { {l.t("Öffne das Dashboard, wähle „Create app“ und kreuze „Web API“ an.", "Open the dashboard, choose “Create app” and tick “Web API”.")} }
                        a {
                            class: "text-link",
                            href: "https://developer.spotify.com/dashboard",
                            target: "_blank",
                            rel: "noopener",
                            {l.t("Spotify-Dashboard öffnen", "Open the Spotify dashboard")}
                            Symbol { icon: Icon::External }
                        }
                    }
                }
                li {
                    div { class: "stack tight",
                        h2 { {l.t("Rückkehradresse eintragen", "Add the return address")} }
                        p { {l.t("Füge genau diese Adresse als „Redirect URI“ ein und speichere.", "Add exactly this address as “Redirect URI” and save.")} }
                        div { class: "copy",
                            input {
                                r#type: "text",
                                readonly: true,
                                value: "{redirect}",
                                "aria-label": l.t("Rückkehradresse", "Return address"),
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| {
                                    let address = address.clone();
                                    async move { copied.set(Some(platform::copy_text(&address).await)) }
                                },
                                Symbol { icon: if copied() == Some(true) { Icon::Check } else { Icon::Copy } }
                                if copied() == Some(true) {
                                    {l.t("Kopiert", "Copied")}
                                } else {
                                    {l.t("Kopieren", "Copy")}
                                }
                            }
                        }
                        if copied() == Some(false) {
                            small { role: "status",
                                {l.t("Kopieren hat nicht geklappt. Markiere die Adresse und kopiere sie selbst.", "Copying did not work. Select the address and copy it yourself.")}
                            }
                        }
                    }
                }
                li {
                    div { class: "stack tight",
                        label { r#for: "client-id",
                            h2 { {l.t("Client-ID einfügen", "Paste the client ID")} }
                        }
                        input {
                            id: "client-id",
                            form: "connect",
                            r#type: "text",
                            autocomplete: "off",
                            "autocapitalize": "none",
                            spellcheck: "false",
                            placeholder: l.t("32 Zeichen aus dem Dashboard", "32 characters from the dashboard"),
                            "aria-invalid": wrong(),
                            "aria-describedby": if wrong() { "client-id-problem" },
                            initial_value: "{id}",
                            onmounted: move |event| field.set(Some(event.data())),
                            oninput: move |event| {
                                let text = event.value().trim().to_string();
                                ondraft.call(text.clone());
                                id.set(text);
                                wrong.set(false);
                            },
                        }
                        if wrong() {
                            p { id: "client-id-problem", class: "problem", role: "alert",
                                {Problem::InvalidId.text(l)}
                            }
                        }
                        small { {l.t("Das „Client secret“ brauchen wir nie. Gib es nirgends ein.", "We never need the “Client secret”. Don’t enter it anywhere.")} }
                    }
                }
            }
            section { class: "panel stack tight",
                h2 { {l.t("Was Analytify lesen darf", "What Analytify can read")} }
                ul { class: "bullets",
                    li { {l.t("deine Top Songs und Artists", "your top songs and artists")} }
                    li { {l.t("deine zuletzt gehörten Songs", "your recently played songs")} }
                    li { {l.t("deine Playlists und Lieblingssongs", "your playlists and liked songs")} }
                }
                p {
                    {l.t(
                        "Damit kann Analytify in deinem Konto nichts ändern. Die Daten gehen direkt von Spotify auf dieses Gerät.",
                        "With this, Analytify can’t change anything in your account. The data goes straight from Spotify to this device.",
                    )}
                }
                p {
                    {l.t(
                        "Mit dem Knopf unten stimmst du den Bedingungen zu. Lies sie vorher unter ",
                        "The button below accepts the terms. Read them first under ",
                    )}
                    Link { to: "/legal", {l.t("Rechtliches & Datenschutz", "Legal & Privacy")} }
                    "."
                }
            }
            if let Some(problem) = problem.filter(|p| *p != Problem::InvalidId) {
                p { class: "problem", role: "alert", {problem.text(l)} }
            }
            form {
                id: "connect",
                onsubmit: move |event| {
                    event.prevent_default();
                    async move {
                        if valid.call(id()) {
                            accept();
                            onconnect.call(id());
                            return;
                        }
                        wrong.set(true);
                        if let Some(field) = field() {
                            let _ = field.set_focus(true).await;
                        }
                    }
                },
                button { class: "primary", r#type: "submit",
                    {l.t("Bedingungen akzeptieren und mit Spotify verbinden", "Accept the terms and connect Spotify")}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strange_answer_does_not_blame_the_connection() {
        let text = |problem: Problem| (problem.text(Language::De), problem.text(Language::En));
        let (de, en) = text(Problem::Unreadable);
        assert!(de.contains("neuere Version") && !de.contains("Verbindung"));
        assert!(en.contains("newer version") && !en.contains("connection"));
        assert!(text(Problem::Offline).1.contains("connection"));
    }
}
