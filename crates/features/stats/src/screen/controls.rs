use super::StatsState;
use crate::compare::nearest_before;
use analytify_core::{Date, Period};
use analytify_ui::{Calendar, Icon, Popover, Symbol, use_ui};
use dioxus::prelude::*;

/// Period, day and comparison. The three questions stay separate because each means something else.
#[component]
pub fn DateControls(saved: Vec<Date>, current: Option<Date>, earlier: Option<Date>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<StatsState>();
    let can = ui.source.read().capabilities();
    let mut day_open = use_signal(|| false);
    let mut earlier_open = use_signal(|| false);
    let period = (state.period)();
    let before: Vec<_> = saved
        .iter()
        .copied()
        .filter(|d| current.is_some_and(|c| *d < c))
        .collect();
    let previous = current.and_then(|c| nearest_before(&saved, c));

    rsx! {
        select {
            "aria-label": l.t("Zeitraum des Rankings", "Period of the ranking"),
            onchange: move |event| {
                if let Some(period) = event.value().parse().ok().and_then(|i: usize| Period::ALL.get(i)) {
                    state.period.set(*period);
                }
            },
            for (index, option) in Period::ALL.into_iter().enumerate() {
                option { key: "{index}", value: "{index}", selected: option == period, "{l.period(option)}" }
            }
        }
        if can.saved_rankings {
            Popover {
                class: "start",
                title: l.t("Tag des Rankings", "Day of the ranking"),
                icon: Icon::Calendar,
                text: current.map_or(l.t("Tag wählen", "Pick a day").to_string(), |d| l.day(d)),
                open: day_open,
                Calendar {
                    available: saved,
                    selected: current,
                    onselect: move |day| {
                        state.open_day(day);
                        day_open.set(false);
                    },
                }
                p { class: "note",
                    {l.t(
                        "Ein Ranking zeigt den Stand an diesem Tag. Einzelne Plays findest du im Verlauf.",
                        "A ranking shows how things stood on that day. History has the single plays.",
                    )}
                }
            }
            if let Some(earlier) = earlier {
                Popover {
                    class: "start",
                    title: l.t("Vergleichen mit", "Compare with"),
                    icon: Icon::Compare,
                    text: "{l.t(\"mit\", \"with\")} {l.day(earlier)}",
                    open: earlier_open,
                    Calendar {
                        available: before,
                        selected: earlier,
                        onselect: move |day| {
                            state.earlier.set(Some(day));
                            earlier_open.set(false);
                        },
                    }
                }
                button { r#type: "button", class: "plain", onclick: move |_| state.earlier.set(None),
                    Symbol { icon: Icon::Close }
                    {l.t("Vergleich beenden", "Stop comparing")}
                }
            } else {
                button {
                    r#type: "button",
                    disabled: previous.is_none(),
                    title: previous.is_none().then(|| l.t(
                        "Für diesen Zeitraum gibt es kein früheres Ranking.",
                        "There is no earlier ranking for this period.",
                    )),
                    onclick: move |_| {
                        state.missing.set(None);
                        state.earlier.set(previous);
                    },
                    Symbol { icon: Icon::Compare }
                    {l.t("Vergleichen", "Compare")}
                }
            }
        }
    }
}
