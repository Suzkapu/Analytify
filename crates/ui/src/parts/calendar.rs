use super::{Icon, Popover, Symbol};
use crate::use_lang;
use analytify_core::Date;
use dioxus::prelude::*;

/// One month at a time. Only days with data can be chosen.
#[component]
pub fn Calendar(
    /// Days with data, oldest first.
    available: Vec<Date>,
    selected: Option<Date>,
    onselect: EventHandler<Date>,
) -> Element {
    let l = use_lang();
    let start = selected.or(available.last().copied());
    let mut month = use_signal(|| start.map(Date::month_start));
    let Some(shown) = month() else {
        return rsx! {
            p { {l.t("Noch keine Tage gespeichert.", "No days saved yet.")} }
        };
    };
    let has_earlier = available.first().is_some_and(|d| *d < shown);
    let next = shown.plus_months(1);
    let has_later = available.last().is_some_and(|d| *d >= next);
    rsx! {
        div { class: "calendar",
            div { class: "calendar-head",
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    disabled: !has_earlier,
                    "aria-label": l.t("Voriger Monat", "Previous month"),
                    onclick: move |_| month.set(Some(shown.plus_months(-1))),
                    Symbol { icon: Icon::Back }
                }
                strong { "aria-live": "polite", "{l.month(shown.month())} {shown.year()}" }
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    disabled: !has_later,
                    "aria-label": l.t("Nächster Monat", "Next month"),
                    onclick: move |_| month.set(Some(next)),
                    Symbol { icon: Icon::Forward }
                }
            }
            div { class: "calendar-grid",
                for day in 0..7 {
                    span { key: "{day}", class: "weekday", title: l.weekday(day),
                        {l.weekday(day).chars().take(2).collect::<String>()}
                    }
                }
                for day in 0..shown.days_in_month() {
                    {
                        let date = shown.plus(day as i32);
                        let offset = if day == 0 { shown.weekday() + 1 } else { 0 };
                        rsx! {
                            button {
                                key: "{date}",
                                r#type: "button",
                                style: if offset > 0 { "grid-column-start:{offset}" },
                                disabled: available.binary_search(&date).is_err(),
                                "aria-pressed": selected == Some(date),
                                "aria-label": l.full_day(date),
                                onclick: move |_| onselect.call(date),
                                "{date.day()}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Monday to Sunday around a day. The whole month opens from its name.
#[component]
pub fn WeekStrip(
    /// Days with data, oldest first.
    available: Vec<Date>,
    selected: Option<Date>,
    /// What the calendar behind the month is for.
    title: String,
    /// `None` when the selected day is pressed again.
    onselect: EventHandler<Option<Date>>,
    /// Explanation below the calendar.
    children: Element,
) -> Element {
    let l = use_lang();
    let mut open = use_signal(|| false);
    let start = selected.or(available.last().copied());
    let mut week = use_signal(|| start.map(monday));
    // A day from the calendar moves the week along.
    use_effect(use_reactive!(|selected| {
        if let Some(day) = selected {
            week.set(Some(monday(day)));
        }
    }));
    // Without any day there was no week to start with. The first one can still arrive.
    let Some(first) = week().or(start.map(monday)) else {
        return rsx! {};
    };
    let next = first.plus(7);
    let has_earlier = available.first().is_some_and(|d| *d < first);
    let has_later = available.last().is_some_and(|d| *d >= next);
    let month = first.plus(3);
    rsx! {
        div { class: "week-strip panel",
            div { class: "calendar-head",
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    disabled: !has_earlier,
                    "aria-label": l.t("Vorige Woche", "Previous week"),
                    onclick: move |_| week.set(Some(first.plus(-7))),
                    Symbol { icon: Icon::Back }
                }
                Popover {
                    class: "middle",
                    title,
                    icon: Icon::Calendar,
                    text: l.month(month.month()),
                    open,
                    Calendar {
                        available: available.clone(),
                        selected,
                        onselect: move |day| {
                            onselect.call(Some(day));
                            open.set(false);
                        },
                    }
                    {children}
                }
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    disabled: !has_later,
                    "aria-label": l.t("Nächste Woche", "Next week"),
                    onclick: move |_| week.set(Some(next)),
                    Symbol { icon: Icon::Forward }
                }
            }
            div { class: "week-days",
                for date in (0..7).map(|day| first.plus(day)) {
                    button {
                        key: "{date}",
                        class: "week-day",
                        r#type: "button",
                        disabled: available.binary_search(&date).is_err(),
                        "aria-pressed": selected == Some(date),
                        "aria-label": l.full_day(date),
                        onclick: move |_| onselect.call((selected != Some(date)).then_some(date)),
                        span { class: "weekday",
                            {l.weekday(date.weekday()).chars().take(2).collect::<String>()}
                        }
                        span { "{date.day()}" }
                    }
                }
            }
        }
    }
}

fn monday(date: Date) -> Date {
    date.plus(-(date.weekday() as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_starts_on_monday_across_months() {
        assert_eq!(monday(Date::new(2026, 5, 14)), Date::new(2026, 5, 11));
        assert_eq!(monday(Date::new(2026, 5, 11)), Date::new(2026, 5, 11));
        assert_eq!(monday(Date::new(2026, 5, 3)), Date::new(2026, 4, 27));
    }
}
