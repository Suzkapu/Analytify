use super::{
    StatsState,
    details::Details,
    entry::{Entry, load},
};
use analytify_core::{Date, Period, Ranked, Ranking, climbers, matches, movements};
use analytify_ui::{
    Collection, Cover, Feature, Flame, LoadState, MovementBadge, Notice, Row, Split, Switch,
    use_load, use_ui,
};
use dioxus::prelude::*;
use std::collections::HashSet;

/// The ranking of one day, optionally next to an earlier one.
#[component]
pub fn RankingView(
    artists: bool,
    period: Period,
    current: Date,
    earlier: Option<Date>,
    selected: Option<String>,
    onselect: EventHandler<Option<String>>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<StatsState>();

    let choice = use_reactive!(|(artists, period, current, earlier)| {
        (artists, period, current, earlier)
    });
    let key = use_memo(choice);
    let shown = use_load(
        move || (key(), (state.refresh)()).0,
        |source, (artists, period, current, earlier)| {
            let dates = [Some(*current), *earlier].into_iter().flatten().collect();
            load(source, *artists, *period, dates)
        },
    );
    // Earlier days are only loaded once the details or the search need them.
    let open = selected.is_some();
    let highlight = ui.prefs.read().highlight_first;
    let past_key = use_memo(use_reactive!(|(artists, period, open)| {
        (artists, period, open || (state.search_past)())
    }));
    let past = use_load(
        move || *past_key.read(),
        |source, (artists, period, wanted)| {
            let dates = if *wanted {
                source.ranking_dates(*period)
            } else {
                Vec::new()
            };
            load(source, *artists, *period, dates)
        },
    );

    let data = shown.data.read();
    let Some(now) = data.as_ref().and_then(|rankings| rankings.first()) else {
        return rsx! {
            LoadState { of: shown }
        };
    };
    let before = data
        .as_ref()
        .and_then(|rankings| rankings.get(1))
        .filter(|r| now.comparable(r));
    let changes = before.and_then(|before| movements(now, before));
    let flames = changes.as_deref().map(climbers).unwrap_or_default();

    let query = (state.query)();
    let visible: Vec<_> = now
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| matches(&query, &[&e.title, &e.subtitle]))
        .collect();
    let past_data = past.data.read();
    let rankings = past_data.as_deref().unwrap_or_default();
    let dropped = if (state.search_past)() && !query.trim().is_empty() {
        dropped_out(rankings, now, &query)
    } else {
        Vec::new()
    };
    let can_search_past =
        ui.source.read().capabilities().saved_rankings && !query.trim().is_empty();
    let details = selected.as_deref().and_then(|key| {
        let in_now = now.entries.iter().find(|e| e.key() == key);
        let anywhere = || {
            rankings
                .iter()
                .rev()
                .filter(|r| now.comparable(r))
                .flat_map(|r| &r.entries)
                .find(|e| e.key() == key)
        };
        in_now.or_else(anywhere).map(|entry| (**entry).clone())
    });

    rsx! {
        LoadState { of: shown }
        if can_search_past {
            Switch {
                label: l.t("Auch in früheren Rankings suchen", "Search past rankings too"),
                checked: (state.search_past)(),
                onchange: move |on| state.search_past.set(on),
            }
        }
        Split {
            open: details.is_some(),
            title: if artists { l.t("Ausgewählter Artist", "Selected artist") } else { l.t("Ausgewählter Song", "Selected song") },
            onclose: move |()| onselect.call(None),
            list: rsx! {
                if visible.is_empty() {
                    if now.entries.is_empty() {
                        Notice {
                            title: l.t("Noch nichts gehört", "Nothing played yet"),
                            text: l.t(
                                "Für diesen Zeitraum gibt es noch keine Einträge.",
                                "There are no entries for this period yet.",
                            ),
                        }
                    } else if dropped.is_empty() {
                        Notice { title: l.t("Keine Treffer in diesem Ranking", "No matches in this ranking"),
                            button { r#type: "button", onclick: move |_| state.query.set(String::new()),
                                {l.t("Suche leeren", "Clear search")}
                            }
                        }
                    }
                } else {
                    Collection { feature: Feature::Stats, class: "ranking",
                        for (index, entry) in visible {
                            li {
                                key: "{entry.key}",
                                class: "item",
                                class: if index == 0 && highlight { "first" },
                                class: if selected.as_deref() == Some(entry.key()) { "active" },
                                span { class: "rank numbers",
                                    span { class: "sr", {l.t("Platz", "Rank")} }
                                    "{index + 1}"
                                }
                                Cover {
                                    art: entry.art.clone(),
                                    name: entry.title.clone(),
                                    url: entry.url.clone(),
                                    round: artists,
                                }
                                Row {
                                    active: selected.as_deref() == Some(entry.key()),
                                    any_open: open,
                                    onclick: {
                                        let key = entry.key.clone();
                                        let is_open = selected.as_ref() == Some(&key);
                                        move |()| onselect.call((!is_open).then(|| key.clone()))
                                    },
                                    strong { "{entry.title}" }
                                    if !entry.subtitle.is_empty() {
                                        small { "{entry.subtitle}" }
                                    }
                                }
                                if let Some(changes) = &changes {
                                    span { class: "aside",
                                        MovementBadge { movement: changes[index] }
                                        if flames[index] {
                                            Flame {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if !dropped.is_empty() {
                    section { class: "stack tight",
                        h2 { {l.t("In früheren Rankings", "In past rankings")} }
                        ul { class: "collection rows",
                            for (entry, date, rank) in dropped {
                                li { key: "{entry.key}", class: "item",
                                    Cover {
                                        art: entry.art.clone(),
                                        name: entry.title.clone(),
                                        url: entry.url.clone(),
                                        round: artists,
                                    }
                                    span { class: "grow",
                                        strong { "{entry.title}" }
                                        br {}
                                        small { "#{rank} · {l.period(period)} · {l.full_day(date)}" }
                                    }
                                    button { r#type: "button", onclick: move |_| state.open_day(date),
                                        {l.t("Liste öffnen", "Open list")}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            details: rsx! {
                if let Some(entry) = details {
                    Details {
                        entry,
                        period,
                        current,
                        now: now.clone(),
                        before: before.cloned(),
                        past: rankings.iter().filter(|r| now.comparable(r)).cloned().collect::<Vec<_>>(),
                    }
                }
            },
        }
    }
}

/// Matches that are missing from the current list, with the last day they were in one.
fn dropped_out(
    rankings: &[Ranking<Entry>],
    now: &Ranking<Entry>,
    query: &str,
) -> Vec<(Entry, Date, usize)> {
    if !now.proves_absence() {
        return Vec::new();
    }
    let mut seen: HashSet<&str> = now.entries.iter().map(|e| e.key()).collect();
    let mut found = Vec::new();
    for ranking in rankings.iter().rev().filter(|r| now.comparable(r)) {
        for (index, entry) in ranking.entries.iter().enumerate() {
            if matches(query, &[&entry.title, &entry.subtitle]) && seen.insert(entry.key()) {
                found.push(((**entry).clone(), ranking.captured.date, index + 1));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::Art;
    use std::rc::Rc;

    fn ranking(day: u32, titles: &[&str]) -> Ranking<Entry> {
        let entry = |title: &&str| {
            Rc::new(Entry {
                key: title.to_string(),
                title: title.to_string(),
                subtitle: String::new(),
                album: None,
                art: Art::default(),
                url: None,
            })
        };
        Ranking {
            period: Period::FourWeeks,
            captured: analytify_core::Moment::new(Date::new(2026, 5, day), 12, 0),
            source: analytify_core::SourceId::Sample,
            completeness: analytify_core::Completeness::Complete,
            basis: analytify_core::Basis::Reported,
            entries: titles.iter().map(entry).collect(),
        }
    }

    #[test]
    fn past_search_never_infers_a_drop_from_an_incompatible_list() {
        let mut now = ranking(14, &["Day"]);
        let previous = ranking(13, &["Night"]);
        now.basis = analytify_core::Basis::Calculated;
        assert!(dropped_out(std::slice::from_ref(&previous), &now, "night").is_empty());
        now.basis = previous.basis;
        now.completeness = analytify_core::Completeness::Partial;
        assert!(dropped_out(&[previous], &now, "night").is_empty());
    }

    #[test]
    fn past_search_reports_the_last_day_and_skips_current_entries() {
        let days = [
            ranking(7, &["Night Bus", "Night Owl"]),
            ranking(10, &["Day", "Night Owl"]),
            ranking(14, &["Night Bus"]),
        ];
        let found = dropped_out(&days, &days[2], "night");
        let found: Vec<_> = found
            .iter()
            .map(|(e, date, rank)| (e.title.as_str(), date.day(), *rank))
            .collect();
        assert_eq!(found, [("Night Owl", 10, 2)]);
    }
}
