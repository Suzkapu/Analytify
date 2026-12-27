use crate::screen::Section;
use analytify_ui::{Confirm, Language, use_ui};
use dioxus::prelude::*;

/// How the app gets its data right now, and the ways to change that.
#[derive(Clone, PartialEq)]
pub struct Connection {
    /// `None` while the sample data is open.
    pub client_id: Option<String>,
    pub sign_out: EventHandler<()>,
    /// Also deletes the client ID.
    pub forget: EventHandler<()>,
}

impl Connection {
    pub fn name(&self, l: Language) -> &'static str {
        if self.client_id.is_some() {
            "Spotify"
        } else {
            l.t("Beispieldaten", "Sample data")
        }
    }
}

#[component]
pub fn AccountSettings(connection: Connection) -> Element {
    let l = use_ui().language();
    let mut confirm = use_signal(|| false);
    rsx! {
        Section { title: "Spotify", scope: l.t("Dieses Gerät", "This device"),
            if let Some(id) = &connection.client_id {
                dl { class: "facts",
                    dt { "Client-ID" }
                    dd { "{id}" }
                }
                div { class: "actions",
                    button { r#type: "button", onclick: move |_| connection.sign_out.call(()),
                        {l.t("Abmelden", "Sign out")}
                    }
                    button { r#type: "button", onclick: move |_| confirm.set(true),
                        {l.t("Verbindung entfernen …", "Remove connection settings…")}
                    }
                }
                small {
                    {l.t(
                        "Nach dem Abmelden bleibt die Client-ID für das nächste Mal gespeichert.",
                        "The client ID stays saved for next time after you sign out.",
                    )}
                }
            } else {
                p {
                    {l.t(
                        "Du siehst erfundene Beispieldaten. Für deine eigene Musik verbinde Spotify.",
                        "You are looking at invented sample data. Connect Spotify to see your own music.",
                    )}
                }
                button {
                    class: "primary",
                    r#type: "button",
                    onclick: move |_| connection.sign_out.call(()),
                    {l.t("Beispiel verlassen", "Leave the sample")}
                }
            }
        }
        Section { title: l.t("Analytify-Konto", "Analytify account"), scope: l.t("Mein Konto", "My account"),
            p {
                {l.t(
                    "Sync und Erfassung laufen über deine Spotify-Anmeldung. Für Freunde und die Song League braucht es später ein eigenes Konto. Das gibt es noch nicht.",
                    "Sync and collection use your Spotify sign-in. Friends and Song League will need an account of their own later. It does not exist yet.",
                )}
            }
        }
        if confirm() {
            Confirm {
                title: l.t("Verbindung entfernen?", "Remove the connection?"),
                text: l.t(
                    "Du wirst abgemeldet und die Client-ID wird von diesem Gerät gelöscht. Die App in deinem Spotify-Dashboard bleibt bestehen.",
                    "This signs you out and deletes the client ID from this device. The app in your Spotify dashboard stays.",
                ),
                action: l.t("Entfernen", "Remove"),
                onclose: move |()| confirm.set(false),
                onconfirm: connection.forget,
            }
        }
    }
}
