use super::{Dialog, Icon, Symbol};
use crate::use_ui;
use dioxus::prelude::*;

/// Offers to save songs as a new private playlist. The originals are never touched.
///
/// Saving needs write access that Analytify does not ask Spotify for yet. The button is therefore
/// only part of the sample, where it says so.
#[component]
pub fn SaveCopy(name: String, songs: usize) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut draft = use_signal(|| None::<String>);
    if !ui.source.read().capabilities().online {
        return rsx! {};
    }
    rsx! {
        button {
            r#type: "button",
            disabled: songs == 0,
            onclick: move |_| draft.set(Some(name.clone())),
            Symbol { icon: Icon::Copy }
            {l.t("Kopie speichern", "Save a copy")}
        }
        if let Some(text) = draft() {
            Dialog {
                title: l.t("Als private Playlist speichern", "Save as a private playlist"),
                onclose: move |()| draft.set(None),
                form {
                    class: "stack",
                    onsubmit: move |event| {
                        event.prevent_default();
                        draft.set(None);
                        ui.say(l.t("Beispiel: Bei Spotify wurde nichts angelegt.", "Sample: nothing was created at Spotify."));
                    },
                    label { class: "field",
                        {l.t("Name der neuen Playlist", "Name of the new playlist")}
                        input {
                            required: true,
                            maxlength: "100",
                            initial_value: "{text}",
                            oninput: move |event| draft.set(Some(event.value())),
                        }
                    }
                    p { class: "note",
                        "{l.songs(songs)}. "
                        {l.t(
                            "Nur du siehst die Kopie. Die Originale bleiben, wie sie sind.",
                            "Only you see the copy. The originals stay as they are.",
                        )}
                    }
                    div { class: "actions end",
                        button { class: "primary", r#type: "submit", disabled: text.trim().is_empty(),
                            {l.t("Speichern", "Save")}
                        }
                    }
                }
            }
        }
    }
}
