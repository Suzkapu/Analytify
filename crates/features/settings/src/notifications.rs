use crate::screen::Section;
use analytify_ui::{Feature, Switch, events, use_ui};
use dioxus::prelude::*;

#[component]
pub fn NotificationSettings() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut prefs = ui.prefs;
    let can = ui.source.read().capabilities();
    let current = prefs.read().clone();
    // Stats and History share their events, so they appear once.
    let features = Feature::ALL
        .into_iter()
        .filter(|f| f.available(can) && *f != Feature::History);
    rsx! {
        Section { title: l.t("Push auf diesem Gerät", "Push on this device"), scope: l.t("Dieses Gerät", "This device"),
            Switch {
                label: l.t("Push erhalten", "Receive push"),
                hint: l.t(
                    "Noch nicht verfügbar, dafür braucht es den Analytify-Server. Offene Anfragen siehst du in der jeweiligen Funktion.",
                    "Not available yet, this needs the Analytify server. Open requests show up in their feature.",
                ),
                checked: false,
                disabled: true,
                onchange: |_| {},
            }
        }
        for feature in features {
            Section { key: "{feature.path()}",
                title: if feature == Feature::Stats { l.t("Stats & Verlauf", "Stats & History") } else { feature.name(l) },
                Switch {
                    label: l.t("Hinweise auf diesem Gerät", "Alerts on this device"),
                    checked: !current.is_muted(feature),
                    onchange: move |on: bool| {
                        let mut prefs = prefs.write();
                        prefs.set_muted(feature, !on);
                        if feature == Feature::Stats {
                            prefs.set_muted(Feature::History, !on);
                        }
                    },
                }
                div { class: "nested",
                    for event in events(feature) {
                        Switch {
                            key: "{event.key}",
                            label: event.name(l),
                            checked: current.event_on(event.key),
                            disabled: current.is_muted(feature),
                            onchange: move |on| prefs.write().set_event(event.key, on),
                        }
                    }
                }
            }
        }
    }
}
