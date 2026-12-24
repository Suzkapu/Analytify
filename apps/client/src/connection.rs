//! Says when the device has no connection. The website itself opens anyway, see
//! `public/offline-worker.js`.

use analytify_platform as platform;
use analytify_ui::use_ui;
use dioxus::prelude::*;

#[component]
pub fn Connection() -> Element {
    let mut online = use_signal(platform::is_online);
    use_hook(|| platform::on_connection_change(move |now| online.set(now)));
    rsx! {
        ConnectionNote { online: online() }
    }
}

#[component]
pub fn ConnectionNote(online: bool) -> Element {
    let l = use_ui().language();
    rsx! {
        if !online {
            p { class: "offline", role: "status",
                {l.t(
                    "Du bist offline. Listen lassen sich erst wieder aktualisieren, wenn du verbunden bist.",
                    "You're offline. Lists can't be refreshed until you're connected again.",
                )}
            }
        }
    }
}
