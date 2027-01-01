use crate::screen::Section;
use analytify_platform::{self as platform, Store};
use analytify_ui::use_ui;
use dioxus::prelude::*;

/// Noted once someone asks for the widget. The app then fills it while the person still looks for a
/// place, because it can't hear the answer.
pub const WIDGET_WANTED: &str = "widget";

/// Offers the widget where there is a home screen for it.
#[component]
pub fn WidgetSettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    // Android has to be asked for this, so not at every change of the page.
    let offered = use_hook(platform::can_add_widget);
    if !offered {
        return rsx! {};
    }
    rsx! {
        Section { title: "Widget", scope: l.t("Startbildschirm", "Home screen"),
            p {
                {l.t(
                    "Zeigt deine Top-Songs, je nach Größe auch Artists und zuletzt gehörte Songs. Halte das Widget gedrückt, um die Größe zu ändern. Es aktualisiert sich, wenn du Analytify öffnest, und leert sich beim Abmelden.",
                    "Shows your top songs, and with more room also artists and recently played songs. Hold the widget to change its size. It updates when you open Analytify and empties when you sign out.",
                )}
            }
            button {
                r#type: "button",
                class: "button",
                onclick: move |_| {
                    let _ = platform::write(Store::Tab, WIDGET_WANTED, "1");
                    let mut returned = ui.returned;
                    returned += 1;
                    if !platform::add_widget() {
                        ui.say(l.t(
                            "Das hat nicht geklappt. Halte eine freie Stelle am Startbildschirm gedrückt und wähle „Widgets“.",
                            "That didn’t work. Hold a free spot on the home screen and choose “Widgets”.",
                        ));
                    }
                },
                {l.t("Zum Startbildschirm hinzufügen", "Add to home screen")}
            }
        }
    }
}
