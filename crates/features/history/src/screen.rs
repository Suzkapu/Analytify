use crate::days;
use analytify_core::{Date, PlayLog};
use analytify_ui::{
    Calendar, Chip, Collection, Cover, Feature, Icon, LoadState, Notice, PageHead, Popover, Row,
    SearchField, ShowMore, Split, Symbol, use_load, use_ui,
};
use dioxus::prelude::*;

const STEP: usize = 60;

#[derive(Clone, Copy, PartialEq)]
pub struct HistoryState {
    query: Signal<String>,
    day: Signal<Option<Date>>,
    shown: Signal<usize>,
}

impl HistoryState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            query: Signal::new(String::new()),
            day: Signal::new(None),
            shown: Signal::new(STEP),
        })
    }

    pub fn reset(mut self) {
        self.query.set(String::new());
        self.day.set(None);
        self.shown.set(STEP);
    }
}

/// Every recorded play. `selected` is the song whose plays are open.
#[component]
pub fn HistoryScreen(selected: Option<String>, onselect: EventHandler<Option<String>>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<HistoryState>();
    let mut calendar = use_signal(|| false);
    let log = use_load(|| (), |source, ()| source.plays());
    let data = log.data.read();
    let note = data.as_ref().map(|log| {
        format!(
            "{} {}, {}",
            l.t("Aktualisiert", "Updated"),
            l.day(log.updated.date),
            log.updated.clock()
        )
    });

    rsx! {
        PageHead { feature: Feature::History, note: note.unwrap_or_default(),
            button { r#type: "button", onclick: move |_| log.retry(),
                Symbol { icon: Icon::Refresh }
                {l.t("Aktualisieren", "Refresh")}
            }
        }
        if let Some(log) = data.as_ref() {
            div { class: "toolbar",
                Popover {
                    class: "start",
                    title: l.t("Zu einem Tag springen", "Go to a day"),
                    icon: Icon::Calendar,
                    text: (state.day)().map_or(l.t("Alle Tage", "All days").to_string(), |d| l.day(d)),
                    open: calendar,
                    Calendar {
                        available: recorded_days(log),
                        selected: (state.day)(),
                        onselect: move |day| {
                            state.day.set(Some(day));
                            calendar.set(false);
                        },
                    }
                    p { class: "note",
                        {l.t(
                            "Wählbar sind Tage mit Plays und bekannte Lücken.",
                            "You can pick days with plays and known gaps.",
                        )}
                    }
                }
                if let Some(day) = (state.day)() {
                    Chip {
                        text: l.day(day),
                        remove: l.t("Filter entfernen", "Remove filter"),
                        onremove: move |()| state.day.set(None),
                    }
                }
                SearchField {
                    label: l.t("Song oder Artist suchen", "Search songs or artists"),
                    value: (state.query)(),
                    oninput: move |text| {
                        state.query.set(text);
                        state.shown.set(STEP);
                    },
                }
            }
        }
        LoadState { of: log }
        if let Some(log) = data.as_ref() {
            Split {
                open: selected.is_some(),
                title: l.t("Plays dieses Songs", "Plays of this song"),
                onclose: move |()| onselect.call(None),
                list: rsx! {
                    PlayList { log: log.clone(), selected: selected.clone(), onselect }
                },
                details: rsx! {
                    if let Some(id) = &selected {
                        SongPlays { log: log.clone(), id: id.clone() }
                    }
                },
            }
        }
    }
}

fn recorded_days(log: &PlayLog) -> Vec<Date> {
    let mut days: Vec<_> = log
        .plays
        .iter()
        .map(|p| p.at.date)
        .chain(log.gap_days())
        .collect();
    days.sort_unstable();
    days.dedup();
    days
}

#[component]
fn PlayList(
    log: PlayLog,
    selected: Option<String>,
    onselect: EventHandler<Option<String>>,
) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<HistoryState>();
    let query = (state.query)();
    let list = days(&log, &query, (state.day)());
    let total: usize = list.iter().map(|d| d.plays.len()).sum();
    let mut left = (state.shown)();

    if list.is_empty() {
        let searching = !query.trim().is_empty();
        return rsx! {
            Notice {
                title: if searching {
                    l.t("Keine Treffer", "No matches")
                } else {
                    l.t("Noch nichts aufgezeichnet", "Nothing recorded yet")
                },
                if searching || (state.day)().is_some() {
                    button { r#type: "button", onclick: move |_| state.reset(),
                        {l.t("Alle Plays zeigen", "Show all plays")}
                    }
                }
            }
        };
    }
    rsx! {
        for day in list {
            if left > 0 {
                {
                    let count = day.plays.len();
                    let plays: Vec<_> = day.plays.into_iter().take(left).collect();
                    left -= plays.len();
                    rsx! {
                        section { key: "{day.date}", class: "stack tight",
                            div { class: "line between",
                                h2 { "{l.weekday_and_day(day.date)}" }
                                if !day.gap {
                                    small { {l.count(count, ("Play", "Plays"), ("play", "plays"))} }
                                }
                            }
                            if day.gap {
                                p { class: "gap",
                                    {l.t(
                                        "Keine Aufzeichnung. Ob du etwas gehört hast, ist nicht bekannt.",
                                        "Not recorded. Whether you played anything is unknown.",
                                    )}
                                }
                            } else {
                                Collection { feature: Feature::History, class: "plays",
                                    for play in plays {
                                        li {
                                            key: "{play.id}",
                                            class: "item",
                                            class: if selected.as_ref() == Some(&play.track.id) { "active" },
                                            time { class: "numbers", "{play.at.clock()}" }
                                            Cover {
                                                art: play.track.album.art.clone(),
                                                name: play.track.title.clone(),
                                                url: play.track.url.clone(),
                                            }
                                            Row {
                                                active: selected.as_ref() == Some(&play.track.id),
                                                any_open: selected.is_some(),
                                                onclick: {
                                                    let id = play.track.id.clone();
                                                    let open = selected.as_ref() == Some(&id);
                                                    move |()| onselect.call((!open).then(|| id.clone()))
                                                },
                                                strong { "{play.track.title}" }
                                                small { {play.track.artist_names()} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        ShowMore {
            shown: (state.shown)().min(total),
            total,
            onmore: move |()| state.shown += STEP,
        }
    }
}

/// How often one song was recorded and when.
#[component]
fn SongPlays(log: PlayLog, id: String) -> Element {
    let l = use_ui().language();
    let plays: Vec<_> = log.plays.iter().filter(|p| p.track.id == id).collect();
    let Some(track) = plays.first().map(|p| p.track.clone()) else {
        return rsx! {
            p { {l.t("Dieser Song ist nicht mehr im Verlauf.", "This song is no longer in the history.")} }
        };
    };
    let since = log.since().map(|since| l.full_day(since));
    rsx! {
        div { class: "detail-title",
            Cover { art: track.album.art.clone(), name: track.title.clone(), url: track.url.clone() }
            div {
                h3 { "{track.title}" }
                p { {track.artist_names()} }
                p { class: "accent",
                    strong {
                        {l.count(plays.len(), ("erfasster Play", "erfasste Plays"), ("recorded play", "recorded plays"))}
                    }
                }
            }
        }
        p { class: "note",
            if let Some(since) = since {
                "{l.t(\"Aufgezeichnet seit\", \"Recorded since\")} {since}. "
            }
            if log.coverage.iter().any(|range| range.result == analytify_core::CoverageResult::Gap) {
                {l.t(
                    "Es gibt Lücken, es können also mehr gewesen sein.",
                    "There are gaps, so there may have been more.",
                )}
            }
        }
        ul { class: "play-times",
            for play in plays {
                li { key: "{play.id}",
                    span { "{l.weekday_and_day(play.at.date)}" }
                    strong { class: "numbers", "{play.at.clock()}" }
                }
            }
        }
    }
}
