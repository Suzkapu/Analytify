use analytify_ui::{Language, TabTitle, use_ui};
use dioxus::prelude::*;

/// Changes whenever the terms below change. The consent on a device refers to this version.
pub const AGREEMENT_VERSION: &str = "0.1-draft";

type Question = (&'static str, &'static [&'static str]);

/// The public page, readable without signing in.
#[component]
pub fn LegalScreen() -> Element {
    let l = use_ui().language();
    let title = l.t("Rechtliches & Datenschutz", "Legal & Privacy");
    rsx! {
        TabTitle { text: "{title} · Analytify" }
        h1 { "{title}" }
        LegalTopics {}
    }
}

#[component]
pub fn LegalTopics() -> Element {
    let l = use_ui().language();
    let (rights, about) = topics(l);
    rsx! {
        p { class: "panel",
            strong { {l.t("Entwurf. ", "Draft. ")} }
            {l.t(
                "Diese Texte beschreiben, was die App heute tut. Vor der Veröffentlichung müssen sie rechtlich geprüft und die Angaben zum Betreiber ergänzt werden.",
                "These texts describe what the app does today. Before publication they need a legal review and the operator’s details.",
            )}
            br {}
            small { "Version {AGREEMENT_VERSION}" }
        }
        for (name , questions) in [
            (l.t("Daten & Rechte", "Data & rights"), rights),
            (l.t("Über Analytify", "About Analytify"), about),
        ]
        {
            section { key: "{name}", class: "stack tight",
                h2 { "{name}" }
                div { class: "questions",
                    for (question , answer) in questions.iter() {
                        details { key: "{question}",
                            summary { "{question}" }
                            for paragraph in answer.iter() {
                                p { key: "{paragraph}", "{paragraph}" }
                            }
                        }
                    }
                }
            }
        }
        div { class: "actions",
            a {
                class: "button",
                href: "https://github.com/Suzkapu/Analytify",
                target: "_blank",
                rel: "noopener",
                {l.t("Quellcode auf GitHub", "Source code on GitHub")}
            }
            a {
                class: "button",
                href: "https://www.spotify.com/legal/privacy-policy/",
                target: "_blank",
                rel: "noopener",
                {l.t("Datenschutz bei Spotify", "Privacy at Spotify")}
            }
        }
    }
}

fn topics(l: Language) -> (&'static [Question], &'static [Question]) {
    match l {
        Language::De => (
            &[
                (
                    "Was bleibt auf meinem Gerät?",
                    &[
                        "Deine Einstellungen, die Client-ID und die Zustimmung zu den Bedingungen bleiben auf diesem Gerät, bis du sie löschst.",
                        "Auf der Website endet die Anmeldung bei Spotify mit dem Tab, am Computer mit der App. In der Android-App bleibt sie, bis du dich abmeldest. Songs, Rankings und Verlauf werden angezeigt, aber nicht gespeichert.",
                        "Beim Laden der Website sieht der Server deine IP-Adresse, wie bei jeder Website. Was davon protokolliert wird, muss der Betreiber hier noch angeben.",
                    ],
                ),
                (
                    "Was erfährt Spotify?",
                    &[
                        "Dein Gerät spricht direkt mit Spotify. Du meldest dich dort an und erlaubst Analytify, Top Songs, zuletzt gehörte Songs, Playlists und Lieblingssongs zu lesen. Schreiben darf Analytify nichts.",
                        "Beim Abmelden löscht Analytify den Zugang von diesem Gerät. Die Erlaubnis selbst kannst du in deinem Spotify-Konto unter „Apps verwalten“ entziehen.",
                    ],
                ),
                (
                    "Was ändert sich mit einer Onlinefunktion?",
                    &[
                        "Sync, automatische Erfassung, Freunde, Freigaben und Benachrichtigungen gibt es noch nicht. Jede davon wird später einzeln gefragt und bleibt bis dahin aus.",
                    ],
                ),
                (
                    "Welche Möglichkeiten habe ich?",
                    &[
                        "Unter Einstellungen → Privatsphäre & Daten kannst du alles auf diesem Gerät löschen.",
                        "Du hast das Recht auf Auskunft, Berichtigung, Löschung, Einschränkung, Widerspruch und Datenübertragbarkeit und kannst dich bei der Datenschutzbehörde beschweren.",
                    ],
                ),
            ],
            &[
                (
                    "Wer betreibt Analytify?",
                    &[
                        "Name, Anschrift und Kontakt des Betreibers stehen noch nicht fest und müssen vor der Veröffentlichung hier stehen.",
                    ],
                ),
                (
                    "Welche Regeln gelten?",
                    &[
                        "Analytify ist kostenlos und wird ohne Gewähr angeboten, soweit das Gesetz das erlaubt. Spotify gibt keine Zusagen zu Analytify und haftet nicht dafür.",
                        "Inhalte von Spotify gehören den jeweiligen Rechteinhabern. Du darfst Spotifys Dienst und Inhalte nicht verändern, nachbauen oder zurückentwickeln, außer das Gesetz erlaubt es.",
                        "Für Analytify ist der Betreiber verantwortlich, nicht Spotify. Spotify darf diese Bedingungen dir gegenüber selbst durchsetzen.",
                    ],
                ),
                (
                    "Wo ist der Code?",
                    &[
                        "Analytify ist freie Software unter der GNU AGPL Version 3. Der Quellcode liegt auf GitHub. Die Liste der verwendeten Bibliotheken folgt mit dem ersten Release.",
                    ],
                ),
            ],
        ),
        Language::En => (
            &[
                (
                    "What stays on my device?",
                    &[
                        "Your settings, the client ID and your acceptance of the terms stay on this device until you delete them.",
                        "On the website the Spotify sign-in ends with the tab, on a computer with the app. In the Android app it stays until you sign out. Songs, rankings and history are shown but not saved.",
                        "The server sees your IP address when the website loads, as with any website. The operator still has to state here what is logged.",
                    ],
                ),
                (
                    "What does Spotify receive?",
                    &[
                        "Your device talks to Spotify directly. You sign in there and allow Analytify to read top songs, recently played songs, playlists and liked songs. Analytify can’t write anything.",
                        "Signing out deletes the access from this device. You can withdraw the permission itself in your Spotify account under “Manage apps”.",
                    ],
                ),
                (
                    "What changes if I turn on an online feature?",
                    &[
                        "Sync, automatic collection, friends, sharing and notifications don’t exist yet. Each will ask separately later and stays off until then.",
                    ],
                ),
                (
                    "What choices do I have?",
                    &[
                        "Settings → Privacy & data lets you delete everything on this device.",
                        "You have the right to access, correction, deletion, restriction, objection and portability, and you can complain to the data protection authority.",
                    ],
                ),
            ],
            &[
                (
                    "Who runs Analytify?",
                    &[
                        "The operator’s name, address and contact are not settled yet and have to be here before publication.",
                    ],
                ),
                (
                    "What rules apply?",
                    &[
                        "Analytify is free of charge and comes without warranty as far as the law allows. Spotify makes no promises about Analytify and is not liable for it.",
                        "Spotify content belongs to its rights holders. You may not modify, copy or reverse engineer Spotify’s service or content unless the law allows it.",
                        "The operator is responsible for Analytify, not Spotify. Spotify may enforce these terms against you directly.",
                    ],
                ),
                (
                    "Where is the code?",
                    &[
                        "Analytify is free software under the GNU AGPL version 3. The source code is on GitHub. The list of libraries follows with the first release.",
                    ],
                ),
            ],
        ),
    }
}
