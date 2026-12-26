use super::{StatsState, entry::Entry};
use analytify_core::{Date, Movement, Period, Ranking, movements};
use analytify_ui::{
    ChartPoint, Cover, Language, LoadState, MovementBadge, RankChart, use_load, use_ui,
};
use dioxus::prelude::*;

/// One song or artist: how it moved, its rank over time and when it was played.
#[component]
pub fn Details(
    entry: Entry,
    period: Period,
    current: Date,
    now: Ranking<Entry>,
    before: Option<Ranking<Entry>>,
    /// Every saved ranking of this period, oldest first.
    past: Vec<Ranking<Entry>>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let state = use_context::<StatsState>();
    let can = ui.source.read().capabilities();
    let plays = use_load(
        move || can.history,
        |source, wanted| {
            if *wanted {
                source.plays()
            } else {
                analytify_core::ready(Err(analytify_core::SourceError::Unsupported))
            }
        },
    );

    let rank = now.rank_of(&entry.key);
    let points: Vec<_> = past
        .iter()
        .map(|r| ChartPoint {
            date: r.captured.date,
            rank: r.rank_of(&entry.key),
        })
        .collect();
    let best = points
        .iter()
        .filter_map(|p| Some((p.rank?, p.date)))
        .min_by_key(|(rank, date)| (*rank, std::cmp::Reverse(*date)));
    let marked: Vec<_> = [Some(current), before.as_ref().map(|b| b.captured.date)]
        .into_iter()
        .flatten()
        .collect();
    let moved = rank
        .zip(before.as_ref())
        .and_then(|(rank, before)| Some(movements(&now, before)?[rank - 1]));
    let sentence = headline(l, rank, &now, before.as_ref());

    let data = plays.data.read();
    let mine = data.as_ref().map(|log| {
        let of_entry: Vec<_> = log
            .plays
            .iter()
            .filter(|p| {
                p.track.id == entry.key || p.track.artists.iter().any(|a| a.id == entry.key)
            })
            .collect();
        (of_entry.len(), of_entry.first().map(|p| p.at), log.since())
    });

    rsx! {
        div { class: "detail-title",
            Cover {
                art: entry.art.clone(),
                name: entry.title.clone(),
                url: entry.url.clone(),
                round: entry.album.is_none(),
            }
            div {
                h3 { "{entry.title}" }
                if !entry.subtitle.is_empty() {
                    p { "{entry.subtitle}" }
                }
                p { class: "accent", strong { "{sentence}" } }
            }
        }
        if points.len() > 1 {
            section { class: "chart-card",
                div { class: "line between",
                    h3 { {l.t("Rangverlauf", "Rank over time")} }
                    if let Some(movement) = moved {
                        MovementBadge { movement }
                    }
                }
                RankChart { points: points.clone(), marked }
            }
        }
        dl { class: "facts",
            if let Some(album) = &entry.album {
                dt { "Album" }
                dd { "{album}" }
            }
            if let Some((rank, date)) = best {
                dt { {l.t("Beste Platzierung", "Best rank")} }
                dd { "#{rank} · {l.full_day(date)}" }
            }
            if let Some((count, last, since)) = mine {
                dt { {l.t("Erfasste Plays", "Recorded plays")} }
                dd {
                    "{count}"
                    if let Some(since) = since {
                        small { " {l.t(\"seit\", \"since\")} {l.day(since)}" }
                    }
                }
                if let Some(last) = last {
                    dt { {l.t("Zuletzt gehört", "Last played")} }
                    dd { "{l.day(last.date)}, {last.clock()}" }
                }
            }
        }
        if can.history {
            LoadState { of: plays }
        }
        if points.len() > 1 {
            section { class: "stack tight",
                h3 { {l.t("Frühere Platzierungen", "Earlier ranks")} }
                p { class: "note",
                    "{l.period(period)}. "
                    {l.t("Ein Tag öffnet die Liste von damals.", "A day opens the list from back then.")}
                }
                ul { class: "past-ranks",
                    for point in points.into_iter().rev() {
                        li { key: "{point.date}",
                            button {
                                class: "plain",
                                r#type: "button",
                                "aria-pressed": point.date == current,
                                onclick: move |_| state.open_day(point.date),
                                "{l.full_day(point.date)}"
                            }
                            strong { class: "numbers",
                                match point.rank {
                                    Some(rank) => rsx! { "#{rank}" },
                                    None => rsx! {
                                        small { {l.t("nicht in der Liste", "not in the list")} }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        } else {
            p { class: "note",
                {l.t(
                    "Es gibt noch kein früheres Ranking zum Vergleichen.",
                    "There is no earlier ranking to compare with yet.",
                )}
            }
        }
    }
}

/// `12 Plätze hoch, von #18 auf #6`, or the rank alone without a comparison.
fn headline(
    l: Language,
    rank: Option<usize>,
    now: &Ranking<Entry>,
    before: Option<&Ranking<Entry>>,
) -> String {
    let Some(rank) = rank else {
        return l
            .t("Nicht in diesem Ranking", "Not in this ranking")
            .to_string();
    };
    match before
        .and_then(|before| movements(now, before))
        .map(|changes| changes[rank - 1])
    {
        None | Some(Movement::Unknown) => match l {
            Language::De => format!("Platz {rank}"),
            Language::En => format!("Number {rank}"),
        },
        Some(Movement::Up { from, by }) => match l {
            Language::De => format!("{} hoch, von #{from} auf #{rank}", l.places(by)),
            Language::En => format!("Up {}, from #{from} to #{rank}", l.places(by)),
        },
        Some(Movement::Down { from, by }) => match l {
            Language::De => format!("{} runter, von #{from} auf #{rank}", l.places(by)),
            Language::En => format!("Down {}, from #{from} to #{rank}", l.places(by)),
        },
        Some(Movement::Same) => match l {
            Language::De => format!("Unverändert auf #{rank}"),
            Language::En => format!("Unchanged at #{rank}"),
        },
        Some(Movement::New) => match l {
            Language::De => format!("Neu auf #{rank}"),
            Language::En => format!("New at #{rank}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{Art, Basis, Completeness, Moment, SourceId};
    use std::rc::Rc;

    fn list(keys: &[&str], completeness: Completeness) -> Ranking<Entry> {
        let entry = |key: &&str| {
            Rc::new(Entry {
                key: key.to_string(),
                title: key.to_string(),
                subtitle: String::new(),
                album: None,
                art: Art::default(),
                url: None,
            })
        };
        Ranking {
            period: Period::FourWeeks,
            captured: Moment::new(Date::new(2026, 5, 3), 12, 0),
            source: SourceId::Sample,
            completeness,
            basis: Basis::Reported,
            entries: keys.iter().map(entry).collect(),
        }
    }

    #[test]
    fn the_headline_says_what_happened_to_this_place() {
        let now = list(&["up", "down", "same", "new"], Completeness::Complete);
        let before = list(&["down", "up", "same"], Completeness::Complete);
        let text = |rank| headline(Language::En, rank, &now, Some(&before));
        assert_eq!(text(Some(1)), "Up 1 place, from #2 to #1");
        assert_eq!(text(Some(2)), "Down 1 place, from #1 to #2");
        assert_eq!(text(Some(3)), "Unchanged at #3");
        assert_eq!(text(Some(4)), "New at #4");
        assert_eq!(text(None), "Not in this ranking");
        let german = headline(Language::De, Some(1), &now, Some(&before));
        assert_eq!(german, "1 Platz hoch, von #2 auf #1");
    }

    #[test]
    fn the_headline_does_not_guess() {
        let now = list(&["a", "b"], Completeness::Complete);
        let cut = list(&["a"], Completeness::Partial);
        let text = |before| headline(Language::En, Some(2), &now, before);
        assert_eq!(text(Some(&cut)), "Number 2");
        assert_eq!(text(None), "Number 2");
    }
}
