use crate::tiles::{Tile, Tiles};
use analytify_ui::{Icon, Language, Link, PanelHead, Symbol, TabTitle, use_ui};
use dioxus::prelude::*;

/// Changes whenever the terms below change. The consent on a device refers to this version.
pub const AGREEMENT_VERSION: &str = "0.3-draft";

type Question = (&'static str, &'static [&'static str]);

/// The public page, readable without signing in.
#[component]
pub fn LegalScreen(#[props(default)] topic: String) -> Element {
    let l = use_ui().language();
    let title = l.t("Rechtliches & Datenschutz", "Legal & Privacy");
    rsx! {
        TabTitle { text: "{title} · Analytify" }
        h1 { "{title}" }
        LegalTopics { path: "/legal", topic }
    }
}

/// A topic in the order of the texts below: address, symbol and what it is about.
type Topic = (&'static str, Icon, &'static str, &'static str);

const RIGHTS: [Topic; 4] = [
    ("device", Icon::Drive, "Lokale Speicherung", "Local storage"),
    (
        "spotify",
        Icon::Music,
        "Spotify-Verbindung",
        "Spotify connection",
    ),
    ("online", Icon::Cloud, "Datenübertragung", "Data transfer"),
    ("rights", Icon::UserCheck, "Deine Rechte", "Your rights"),
];
const ABOUT: [Topic; 3] = [
    (
        "operator",
        Icon::Building,
        "Betreiber & Kontakt",
        "Operator & contact",
    ),
    (
        "terms",
        Icon::Document,
        "Nutzungsbedingungen",
        "Terms of use",
    ),
    (
        "code",
        Icon::Code,
        "Projekt und Drittanbieter",
        "Project and third parties",
    ),
];

/// An overview of all topics. An open topic shows the questions of its group, and more than one
/// answer can stay open.
#[component]
pub fn LegalTopics(
    /// The page this is part of, so that Back closes a topic first.
    path: &'static str,
    #[props(default)] topic: String,
) -> Element {
    let l = use_ui().language();
    let (rights, about) = topics(l);
    let groups = [
        (l.t("Daten & Rechte", "Data & rights"), &RIGHTS[..], rights),
        (l.t("Über Analytify", "About Analytify"), &ABOUT[..], about),
    ];
    let opened = groups
        .iter()
        .find(|(_, topics, _)| topics.iter().any(|t| t.0 == topic))
        .copied();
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
        if let Some((name, topics, questions)) = opened {
            section { class: "panel questions",
                PanelHead { title: name }
                for ((slug , icon , _ , _) , (question , answer)) in topics.iter().zip(questions) {
                    details { key: "{slug}", open: *slug == topic,
                        summary {
                            Symbol { icon: *icon }
                            span { class: "grow", "{question}" }
                        }
                        for paragraph in answer.iter() {
                            p { key: "{paragraph}", "{paragraph}" }
                        }
                    }
                }
            }
        } else {
            div { class: "setting-groups",
                for (name , topics , questions) in groups {
                    section { key: "{name}",
                        h2 { "{name}" }
                        Tiles {
                            tiles: topics
                                .iter()
                                .zip(questions)
                                .map(|((slug, icon, de, en), (question, _))| Tile {
                                    to: format!("{path}?topic={slug}"),
                                    icon: *icon,
                                    name: question,
                                    text: l.t(de, en).to_string(),
                                })
                                .collect::<Vec<_>>(),
                        }
                    }
                }
            }
        }
        div { class: "actions",
            Link { class: "button", to: LICENCES, {libraries(l)} }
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

const LICENCES: &str = "/legal/licences";

fn libraries(l: Language) -> &'static str {
    l.t("Verwendete Bibliotheken", "Libraries used")
}

/// The libraries inside the app with their licences. The apps carry the text with them. The website
/// has it as a file, because it would make every visit slower.
#[component]
pub fn LicencesScreen(text: Option<&'static str>) -> Element {
    let l = use_ui().language();
    let title = libraries(l);
    rsx! {
        TabTitle { text: "{title} · Analytify" }
        h1 { "{title}" }
        p {
            {l.t(
                "Analytify baut auf freier Software auf. Die Liste nennt jede Bibliothek und den Text ihrer Lizenz, auf Englisch.",
                "Analytify builds on free software. The list names every library and the text of its licence.",
            )}
        }
        if let Some(text) = text {
            pre { class: "panel licences", tabindex: "0", "aria-label": title, "{text}" }
        } else {
            div { class: "actions",
                a {
                    class: "button",
                    href: "/licences.txt",
                    target: "_blank",
                    rel: "noopener",
                    {l.t("Liste öffnen", "Open the list")}
                }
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
                        "Auf der Website endet die Anmeldung bei Spotify mit dem Tab, am Computer mit der App. In der Android-App bleibt sie, bis du dich abmeldest.",
                        "Damit nicht jedes Mal alles neu geladen wird, bleibt der letzte Stand deiner Playlists, Rankings und zuletzt gehörten Songs auf diesem Gerät, auch wenn du den Tab oder die App schließt. Ein neuer Stand ersetzt den alten. Alles davon wird gelöscht, wenn du dich abmeldest. Melde dich auf einem gemeinsam genutzten Gerät deshalb immer ab.",
                        "Legst du in der Android-App das Widget auf den Startbildschirm, sieht jeder, der auf den Startbildschirm schaut, deine Top-Songs, Top-Artists und Top-Genres, deine zuletzt gehörten Songs und wie viel du pro Tag gehört hast. In den Einstellungen wählst du, was davon es zeigt. Beim Abmelden wird es geleert.",
                        "Schaltest du Sync oder die automatische Erfassung ein, bleiben deine Rankings und Plays über die Zeit auf diesem Gerät gespeichert, auch nach dem Abmelden. Du löschst sie unter „Datenschutz & Daten“.",
                        "Der Browser hebt die Dateien der Website auf, damit sie ohne Verbindung aufgeht. Deine Musikdaten sind bei diesen Dateien nicht dabei. Die Dateien verschwinden, wenn du im Browser die Daten dieser Website löschst.",
                        "Beim Laden der Website sieht der Server deine IP-Adresse, wie bei jeder Website. Was davon protokolliert wird, muss der Betreiber hier noch angeben.",
                    ],
                ),
                (
                    "Was erfährt Spotify?",
                    &[
                        "Dein Gerät spricht direkt mit Spotify. Du meldest dich dort an und erlaubst Analytify, Top Songs, zuletzt gehörte Songs, Playlists und Lieblingssongs zu lesen. Wenn du eine Playlist als Kopie speichern willst, fragt Spotify dich noch einmal. Diese Erlaubnis gilt für alle deine privaten Playlists. Analytify legt damit nur neue an.",
                        "Beim Abmelden löscht Analytify den Zugang und den letzten Stand deiner Listen von diesem Gerät. Die Erlaubnis selbst kannst du in deinem Spotify-Konto unter „Apps verwalten“ entziehen.",
                    ],
                ),
                (
                    "Was ändert sich mit einer Onlinefunktion?",
                    &[
                        "Sync und automatische Erfassung sind aus, bis du sie einzeln einschaltest. Beide speichern deine Rankings, deine Plays und deine Spotify-ID auf dem Analytify-Server. Nur deine eigenen angemeldeten Geräte bekommen sie.",
                        "Für die Erfassung gibst du dem Server bei Spotify eine eigene Erlaubnis, deine Top Songs, Top Artists und zuletzt gehörten Songs zu lesen. Er fragt damit jede Stunde nach. Er löscht sie, wenn du die Erfassung ausschaltest.",
                        "Daten aus dem früheren Analytify, die zu deiner Spotify-ID gehören, liegen auf dem Server bereit und kommen dazu, sobald du etwas davon einschaltest.",
                        "Ausschalten löscht nichts. Unter „Sync & Erfassung“ kannst du alles löschen, was online gespeichert ist. Tägliche Sicherungen davon werden nach einer Woche ersetzt.",
                        "Freunde, Freigaben und Benachrichtigungen gibt es noch nicht. Jede davon wird später einzeln gefragt und bleibt bis dahin aus.",
                    ],
                ),
                (
                    "Welche Möglichkeiten habe ich?",
                    &[
                        "Unter Einstellungen → Datenschutz & Daten kannst du alles auf diesem Gerät löschen.",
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
                        "Analytify ist freie Software unter der GNU AGPL Version 3. Der Quellcode liegt auf GitHub. Die Bibliotheken, die darin stecken, und ihre Lizenzen stehen unter „Verwendete Bibliotheken“.",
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
                        "On the website the Spotify sign-in ends with the tab, on a computer with the app. In the Android app it stays until you sign out.",
                        "So that not everything loads again each time, the latest state of your playlists, rankings and recently played songs stays on this device, also after you close the tab or the app. A new state replaces the old one. All of it is deleted when you sign out, so always sign out on a shared device.",
                        "If you put the widget of the Android app on the home screen, everyone who looks at that screen sees your top songs, top artists and top genres, your recently played songs and how much you played each day. In the settings you choose which of these it shows. It is emptied when you sign out.",
                        "If you turn on sync or automatic collection, your rankings and plays over time stay saved on this device, also after you sign out. You delete them under “Privacy & data”.",
                        "The browser keeps the files of the website, so that it opens without a connection. Your music data is not among these files. The files are gone once you delete this website’s data in the browser.",
                        "The server sees your IP address when the website loads, as with any website. The operator still has to state here what is logged.",
                    ],
                ),
                (
                    "What does Spotify receive?",
                    &[
                        "Your device talks to Spotify directly. You sign in there and allow Analytify to read top songs, recently played songs, playlists and liked songs. If you want to save a copy of a playlist, Spotify asks you once more. That permission covers all your private playlists. Analytify only creates new ones with it.",
                        "Signing out deletes the access and the latest state of your lists from this device. You can withdraw the permission itself in your Spotify account under “Manage apps”.",
                    ],
                ),
                (
                    "What changes if I turn on an online feature?",
                    &[
                        "Sync and automatic collection are off until you turn on each of them. Both save your rankings, your plays and your Spotify ID on the Analytify server. Only your own signed-in devices receive them.",
                        "For collection you give the server a permission of its own at Spotify to read your top songs, top artists and recently played songs. It asks with it every hour. It deletes the permission when you turn collection off.",
                        "Data from the earlier Analytify that belongs to your Spotify ID is ready on the server and is added once you turn on either of them.",
                        "Turning something off deletes nothing. Under “Sync & automatic collection” you can delete everything that is saved online. Daily backups of it are replaced after a week.",
                        "Friends, sharing and notifications don’t exist yet. Each will ask separately later and stays off until then.",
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
                        "Analytify is free software under the GNU AGPL version 3. The source code is on GitHub. The libraries inside it and their licences are listed under “Libraries used”.",
                    ],
                ),
            ],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_about_the_code_names_the_button_with_the_libraries() {
        for (l, quotes) in [(Language::De, ("„", "“")), (Language::En, ("“", "”"))] {
            let (_, about) = topics(l);
            let button = format!("{}{}{}", quotes.0, libraries(l), quotes.1);
            assert!(libraries(l).len() > 5);
            assert!(about.iter().any(|(_, answer)| answer[0].contains(&button)));
        }
    }

    #[test]
    fn every_topic_has_a_question_and_an_answer_in_both_languages() {
        for l in [Language::De, Language::En] {
            let (rights, about) = topics(l);
            assert_eq!(rights.len(), RIGHTS.len());
            assert_eq!(about.len(), ABOUT.len());
            for (question, answer) in rights.iter().chain(about) {
                assert!(question.ends_with('?'), "{question}");
                assert!(!answer.is_empty(), "{question}");
            }
        }
    }
}
