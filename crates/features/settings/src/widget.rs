use crate::screen::Section;
use analytify_core::Period;
use analytify_platform::{self as platform, Store};
use analytify_ui::{Segmented, Switch, WidgetList, use_ui};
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
    let mut prefs = ui.prefs;
    let widget = prefs.read().widget.clone();
    let genres = ui.source.read().capabilities().genres;
    let mut lists = WidgetList::ALL.to_vec();
    lists.retain(|list| genres || *list != WidgetList::Genres);
    let mut shown = widget.lists();
    shown.retain(|list| lists.contains(list));
    rsx! {
        Section { title: "Widget", scope: l.t("Startbildschirm", "Home screen"),
            p {
                {l.t(
                    "Halte das Widget gedrückt, um die Größe zu ändern. Seine Überschrift wechselt beim Antippen zur nächsten Liste, der Zeitraum zum nächsten. Ein Song oder Artist öffnet sich in Spotify, alles andere in Analytify. Pfeile vergleichen mit der Woche davor, sobald ein Tag gespeichert ist. Es aktualisiert sich, wenn du Analytify öffnest, und leert sich beim Abmelden.",
                    "Hold the widget to change its size. A touch on its heading shows the next list, and one on the period the next period. A song or artist opens in Spotify, everything else in Analytify. Arrows compare with the week before, once a day is saved. It updates when you open Analytify and empties when you sign out.",
                )}
            }
            h3 { {l.t("Was es zeigt", "What it shows")} }
            for list in lists {
                Switch {
                    key: "{list:?}",
                    label: list.name(l),
                    hint: if shown == [list] { l.t("Eine Liste bleibt immer", "One list always stays") } else { "" },
                    checked: shown.contains(&list),
                    disabled: shown == [list],
                    onchange: move |on| prefs.write().widget.show(list, on),
                }
            }
            if shown.iter().any(|list| *list != WidgetList::Plays) {
                h3 { {l.t("Zeitraum zu Beginn", "Period to start with")} }
                Segmented {
                    label: l.t("Zeitraum zu Beginn", "Period to start with"),
                    options: Period::ALL.map(|period| (period, l.period(period).to_string())).to_vec(),
                    value: widget.period,
                    onchange: move |period| prefs.write().widget.period = period,
                }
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
