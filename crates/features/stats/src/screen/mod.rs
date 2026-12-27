mod controls;
mod details;
mod entry;
mod genre_view;
mod ranking_view;

use crate::compare::{Suggestion, nearest_before, suggest};
use analytify_core::{Date, Period};
use analytify_ui::{
    CompareStart, Feature, Notice, PageHead, RefreshButton, SearchField, Segmented, use_ui,
};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Songs,
    Artists,
    Genres,
}

/// What the user has chosen in Stats. Lives above the screen so that it survives navigation.
#[derive(Clone, Copy, PartialEq)]
pub struct StatsState {
    kind: Signal<Kind>,
    period: Signal<Period>,
    /// `None` shows the latest ranking.
    date: Signal<Option<Date>>,
    earlier: Signal<Option<Date>>,
    /// The day the default comparison wanted, if it was not saved.
    missing: Signal<Option<Date>>,
    query: Signal<String>,
    search_past: Signal<bool>,
    opened: Signal<bool>,
    /// The default comparison had no day to compare with, and nobody chose something else.
    unanswered: Signal<bool>,
    refresh: Signal<u32>,
}

impl StatsState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            kind: Signal::new(Kind::Songs),
            period: Signal::new(Period::FourWeeks),
            date: Signal::new(None),
            earlier: Signal::new(None),
            missing: Signal::new(None),
            query: Signal::new(String::new()),
            search_past: Signal::new(false),
            opened: Signal::new(false),
            unanswered: Signal::new(false),
            refresh: Signal::new(0),
        })
    }

    /// Forgets everything that belongs to the previous account.
    pub fn reset(mut self) {
        self.kind.set(Kind::Songs);
        self.period.set(Period::FourWeeks);
        self.date.set(None);
        self.earlier.set(None);
        self.missing.set(None);
        self.query.set(String::new());
        self.search_past.set(false);
        self.opened.set(false);
        self.unanswered.set(false);
    }

    /// Compares with the day that the person set as the default, if there is one.
    fn compare_by_default(mut self, start: CompareStart, current: Date, saved: &[Date]) {
        let suggestion = suggest(start, current, saved);
        let open = matches!(suggestion, Suggestion::Nothing | Suggestion::Missing { .. });
        self.unanswered.set(open);
        self.missing.set(None);
        match suggestion {
            Suggestion::Day(day) => self.earlier.set(Some(day)),
            Suggestion::Missing { wanted, .. } => self.missing.set(Some(wanted)),
            Suggestion::Off | Suggestion::Nothing => {}
        }
    }

    /// Lists of earlier days arrived from another device. They can answer the default comparison
    /// that had nothing to compare with before.
    pub fn days_arrived(self, start: CompareStart, saved: &[Date]) {
        let unanswered = *self.unanswered.peek() && self.earlier.peek().is_none();
        let current = self.date.peek().or(saved.last().copied());
        if let Some(current) = current.filter(|_| unanswered) {
            self.compare_by_default(start, current, saved);
        }
    }

    pub fn period(self) -> Period {
        *self.period.peek()
    }

    /// What the person chose themselves.
    fn compare_with(mut self, earlier: Option<Date>) {
        self.unanswered.set(false);
        self.earlier.set(earlier);
    }

    /// Shows the saved list of one day.
    fn open_day(mut self, date: Date) {
        self.date.set(Some(date));
        if self.earlier.peek().is_some_and(|earlier| earlier >= date) {
            self.earlier.set(None);
        }
    }
}

/// Top songs, artists and genres. `selected` is the entry whose details are open.
#[component]
pub fn StatsScreen(selected: Option<String>, onselect: EventHandler<Option<String>>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<StatsState>();
    let can = ui.source.read().capabilities();
    let period = (state.period)();
    // The day may have changed since the last look.
    let _ = ((ui.returned)(), (state.refresh)());
    let saved = ui.source.read().ranking_dates(period);
    let latest = saved.last().copied();
    let wanted = (state.date)().or(latest);
    let current = wanted.filter(|d| saved.contains(d));
    let kind = (state.kind)();

    // The chosen default comparison applies once per session, not after every visit.
    use_hook(|| {
        if !*state.opened.peek() {
            state.opened.set(true);
            if let Some(current) = current.filter(|_| can.saved_rankings) {
                state.compare_by_default(ui.prefs.peek().compare_start, current, &saved);
            }
        }
    });

    let mut kinds = vec![
        (Kind::Songs, "Songs".to_string()),
        (Kind::Artists, "Artists".to_string()),
    ];
    if can.analysis {
        kinds.push((Kind::Genres, "Genres".to_string()));
    }
    let note = match latest {
        Some(day) if can.saved_rankings => {
            format!(
                "{} {}",
                l.t("Zuletzt gespeichert am", "Last saved on"),
                l.day(day)
            )
        }
        Some(day) => format!("{} {}", l.t("Stand", "As of"), l.day(day)),
        None => String::new(),
    };
    let earlier = (state.earlier)().filter(|_| can.saved_rankings);
    // A day that exists for one period may be missing for another.
    let gap = match (wanted, earlier, (state.missing)()) {
        (Some(day), _, _) if current.is_none() => Some((day, false)),
        (_, Some(day), _) if !saved.contains(&day) => Some((day, true)),
        (_, None, Some(day)) => Some((day, true)),
        _ => None,
    };
    let earlier = earlier.filter(|d| saved.contains(d));

    rsx! {
        PageHead { feature: Feature::Stats, note,
            RefreshButton {
                onclick: move |()| {
                    ui.source.peek().refresh();
                    state.refresh += 1;
                },
            }
        }
        div { class: "controls",
            Segmented {
                label: l.t("Kategorie", "Category"),
                options: kinds,
                value: kind,
                wide: true,
                onchange: move |kind| {
                    state.kind.set(kind);
                    onselect.call(None);
                },
            }
            div { class: "choices",
                controls::DateControls { saved: saved.clone(), current, earlier }
            }
            SearchField {
                label: match kind {
                    Kind::Songs => l.t("Song oder Artist suchen", "Search songs or artists"),
                    Kind::Artists => l.t("Artist suchen", "Search artists"),
                    Kind::Genres => l.t("Genre suchen", "Search genres"),
                },
                value: (state.query)(),
                oninput: move |text| state.query.set(text),
            }
        }
        if let Some((day, comparing)) = gap {
            MissingDay { day, comparing, nearest: nearest_before(&saved, day), latest }
        }
        match (current, kind) {
            (None, _) if gap.is_some() => rsx! {},
            (None, _) => rsx! {
                Notice {
                    title: l.t("Noch kein Ranking", "No ranking yet"),
                    text: l.t(
                        "Sobald die Quelle eine vollständige Liste liefert, steht sie hier.",
                        "As soon as the source returns a complete list, it shows up here.",
                    ),
                }
            },
            (Some(current), Kind::Genres) => rsx! {
                genre_view::GenreView { period, current, earlier }
            },
            (Some(current), kind) => rsx! {
                ranking_view::RankingView {
                    artists: kind == Kind::Artists,
                    period,
                    current,
                    earlier,
                    selected,
                    onselect,
                }
            },
        }
    }
}

/// Says which day is missing and lets the user pick another one. Nothing is replaced silently.
#[component]
fn MissingDay(day: Date, comparing: bool, nearest: Option<Date>, latest: Option<Date>) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<StatsState>();
    let mut choose = move |day: Option<Date>| {
        state.missing.set(None);
        if comparing {
            state.compare_with(day);
        } else {
            state.date.set(day);
        }
    };
    let day = l.full_day(day);
    rsx! {
        Notice {
            title: match l {
                analytify_ui::Language::De => format!("Für den {day} ist kein Ranking gespeichert"),
                analytify_ui::Language::En => format!("No ranking was saved on {day}"),
            },
            text: l.t(
                "Das gilt für den gewählten Zeitraum. Du kannst einen anderen Tag nehmen.",
                "This applies to the selected period. You can pick another day.",
            ),
            div { class: "actions",
                if let Some(nearest) = nearest {
                    button { class: "primary", r#type: "button", onclick: move |_| choose(Some(nearest)),
                        "{l.day(nearest)}"
                    }
                }
                if comparing {
                    button { r#type: "button", onclick: move |_| choose(None),
                        {l.t("Ohne Vergleich", "Don’t compare")}
                    }
                } else if latest.is_some() {
                    button { r#type: "button", onclick: move |_| choose(None),
                        {l.t("Neuestes Ranking", "Latest ranking")}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    type Seen = Rc<RefCell<Vec<(Option<Date>, Option<Date>)>>>;

    fn may(day: u32) -> Date {
        Date::new(2026, 5, day)
    }

    /// What Stats compares with, and the day it misses, after every step.
    fn after_each(app: fn(Seen) -> Element) -> Vec<(Option<Date>, Option<Date>)> {
        let seen = Seen::default();
        VirtualDom::new_with_props(app, seen.clone()).rebuild_in_place();
        seen.take()
    }

    impl StatsState {
        fn note(self, seen: &Seen) {
            let now = (*self.earlier.peek(), *self.missing.peek());
            seen.borrow_mut().push(now);
        }
    }

    #[test]
    fn days_of_another_device_answer_the_default_comparison() {
        fn app(seen: Seen) -> Element {
            let state = StatsState::provide();
            let start = CompareStart::WeekEarlier;
            state.compare_by_default(start, may(14), &[may(14)]);
            state.note(&seen);
            state.days_arrived(start, &[may(3), may(14)]);
            state.note(&seen);
            state.days_arrived(start, &[may(3), may(7), may(14)]);
            state.note(&seen);
            // It is answered now, so more days change nothing.
            state.days_arrived(CompareStart::Previous, &[may(7), may(12), may(14)]);
            state.note(&seen);
            VNode::empty()
        }
        let wanted = [
            (None, None),
            (None, Some(may(7))),
            (Some(may(7)), None),
            (Some(may(7)), None),
        ];
        assert_eq!(after_each(app), wanted);
    }

    #[test]
    fn days_of_another_device_leave_a_choice_alone() {
        fn app(seen: Seen) -> Element {
            let state = StatsState::provide();
            let start = CompareStart::Previous;
            let saved = [may(12), may(14)];
            // Nobody opened Stats yet.
            state.days_arrived(start, &saved);
            state.note(&seen);
            // The person chose not to compare.
            state.compare_by_default(start, may(14), &[may(14)]);
            state.compare_with(None);
            state.days_arrived(start, &saved);
            state.note(&seen);
            // The person chose a day.
            state.compare_with(Some(may(3)));
            state.days_arrived(start, &saved);
            state.note(&seen);
            VNode::empty()
        }
        let wanted = [(None, None), (None, None), (Some(may(3)), None)];
        assert_eq!(after_each(app), wanted);
    }

    #[test]
    fn signing_out_forgets_what_was_chosen() {
        fn app(seen: Rc<RefCell<Vec<Period>>>) -> Element {
            let mut state = StatsState::provide();
            state.period.set(Period::SixMonths);
            seen.borrow_mut().push(state.period());
            state.reset();
            seen.borrow_mut().push(state.period());
            VNode::empty()
        }
        let seen = Rc::new(RefCell::new(Vec::new()));
        VirtualDom::new_with_props(app, seen.clone()).rebuild_in_place();
        assert_eq!(seen.take(), [Period::SixMonths, Period::FourWeeks]);
    }
}
