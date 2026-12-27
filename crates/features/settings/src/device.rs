use crate::{
    account::Connection,
    saved::{SavedData, SavedMusic, SavedState},
    screen::Section,
};
use analytify_platform as platform;
use analytify_ui::{Confirm, Glass, Link, Preferences, Segmented, Switch, TextSize, use_ui};
use dioxus::prelude::*;

#[component]
pub fn AccessibilitySettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let current = prefs.read().clone();
    let device = l.t("Dieses Gerät", "This device");
    rsx! {
        Section { title: l.t("Textgröße", "Text size"), scope: device,
            Segmented {
                label: l.t("Textgröße", "Text size"),
                options: vec![
                    (TextSize::Normal, "Normal".to_string()),
                    (TextSize::Large, l.t("Groß", "Large").to_string()),
                    (TextSize::Larger, l.t("Sehr groß", "Larger").to_string()),
                ],
                value: current.text_size,
                onchange: move |size| prefs.write().text_size = size,
            }
            p {
                {l.t(
                    "So liest sich Text in Analytify. Der Zoom im Browser wirkt zusätzlich.",
                    "This is how text reads in Analytify. The zoom of a browser applies on top.",
                )}
            }
        }
        Section { title: l.t("Bewegung und Transparenz", "Motion and transparency"), scope: device,
            Switch {
                label: l.t("Weniger Bewegung", "Reduce motion"),
                hint: l.t(
                    "Gilt auch, wenn dein Gerät das vorgibt.",
                    "Also applies when your device asks for it.",
                ),
                checked: current.less_motion,
                onchange: move |on| prefs.write().less_motion = on,
            }
            Switch {
                label: l.t("Punkte im Hintergrund", "Dots in the background"),
                checked: current.dots,
                onchange: move |on| prefs.write().dots = on,
            }
            h3 { {l.t("Glas", "Glass")} }
            Segmented {
                label: l.t("Glas", "Glass"),
                options: vec![
                    (Glass::Full, l.t("Voll", "Full").to_string()),
                    (Glass::Soft, l.t("Wenig", "Soft").to_string()),
                    (Glass::Off, l.t("Aus", "Off").to_string()),
                ],
                value: current.glass,
                onchange: move |glass| prefs.write().glass = glass,
            }
        }
    }
}

#[component]
pub fn PrivacySettings(connection: Connection, saved: SavedData) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut confirm = use_signal(|| false);
    let mut prefs = ui.prefs;
    rsx! {
        Section {
            title: l.t("Auf diesem Gerät gespeichert", "Saved on this device"),
            scope: l.t("Dieses Gerät", "This device"),
            table { role: "table",
                thead { role: "rowgroup",
                    tr { role: "row",
                        th { role: "columnheader", {l.t("Was", "What")} }
                        th { role: "columnheader", {l.t("Wie lange", "How long")} }
                    }
                }
                tbody { role: "rowgroup",
                    tr { role: "row",
                        td { role: "cell", {l.t("Darstellung und andere Einstellungen", "Appearance and other settings")} }
                        td { role: "cell", {l.t("bis du sie löschst", "until you delete them")} }
                    }
                    tr { role: "row",
                        td { role: "cell", {l.t("Client-ID und Zustimmung zu den Bedingungen", "Client ID and acceptance of the terms")} }
                        td { role: "cell", {l.t("bis du sie löschst", "until you delete them")} }
                    }
                    tr { role: "row",
                        td { role: "cell", {l.t("Spotify-Anmeldung", "Spotify sign-in")} }
                        td { role: "cell", {l.t("bis du dich abmeldest, im Browser und am Computer höchstens bis zum Schließen", "until you sign out, in a browser and on a computer until you close it at the latest")} }
                    }
                    tr { role: "row",
                        td { role: "cell", {l.t("Songs, Rankings und Verlauf", "Songs, rankings and history")} }
                        td { role: "cell",
                            {match saved.state {
                                SavedState::Off if saved.remembered => l.t("nur der letzte Stand, bis du dich abmeldest", "only the latest state, until you sign out"),
                                SavedState::Off => l.t("werden nicht gespeichert", "are not saved"),
                                SavedState::On => l.t("bis du sie löschst", "until you delete them"),
                                SavedState::Failed => l.t("können gerade nicht gespeichert werden", "cannot be saved right now"),
                            }}
                        }
                    }
                }
            }
            button { r#type: "button", onclick: move |_| confirm.set(true),
                {l.t("Alles auf diesem Gerät löschen …", "Delete everything on this device…")}
            }
        }
        if saved.state != SavedState::Off {
            SavedMusic { saved: saved.clone() }
        }
        Section { title: l.t("Wer hat Zugriff?", "Who has access?"),
            if ui.source.read().capabilities().online {
                p { {l.t("Aktive Freigaben kannst du jederzeit beenden.", "You can end active shares at any time.")} }
                div { class: "actions",
                    Link { class: "button", to: "/sharing", {l.t("Freigaben öffnen", "Open sharing")} }
                    Link { class: "button", to: "/friends", {l.t("Blockierte Personen", "Blocked people")} }
                }
            } else if saved.online {
                p {
                    {l.t(
                        "Niemand außer dir. Der Analytify-Server speichert, was du unter „Sync & Erfassung“ eingeschaltet hast, und zeigt es nur deinen eigenen Geräten.",
                        "Nobody but you. The Analytify server saves what you turned on under “Sync & automatic collection” and shows it to your own devices only.",
                    )}
                }
                div { class: "actions",
                    Link { class: "button", to: "/settings/sync", {l.t("Sync & Erfassung öffnen", "Open sync & collection")} }
                }
            } else {
                p { {l.t("Niemand außer dir. Von deiner Musik ist nichts auf dem Analytify-Server.", "Nobody but you. None of your music is on the Analytify server.")} }
            }
        }
        if confirm() {
            Confirm {
                title: l.t("Alles auf diesem Gerät löschen?", "Delete everything on this device?"),
                text: if saved.online {
                    l.t(
                        "Einstellungen, Client-ID, Anmeldung und gespeicherte Musik werden entfernt. Dein Spotify-Konto bleibt unverändert. Was online ist, löschst du vorher unter „Sync & Erfassung“.",
                        "This removes settings, client ID, sign-in and saved music. Your Spotify account stays as it is. To delete what is online, first go to “Sync & automatic collection”.",
                    )
                } else {
                    l.t(
                        "Einstellungen, Client-ID, Anmeldung und gespeicherte Musik werden entfernt. Dein Spotify-Konto bleibt unverändert.",
                        "This removes settings, client ID, sign-in and saved music. Your Spotify account stays as it is.",
                    )
                },
                action: l.t("Löschen", "Delete"),
                onclose: move |()| confirm.set(false),
                onconfirm: move |()| {
                    let wiped = saved.wipe.call(());
                    let connection = connection.clone();
                    spawn(async move {
                        // Whoever still sees everything can simply try again.
                        if let Err(problem) = wiped.await {
                            return ui.say(problem.text(l));
                        }
                        connection.sign_out.call(());
                        prefs.set(Preferences::default());
                        platform::clear_all();
                    });
                },
            }
        }
    }
}
