use crate::{League, Pick, screen::name};
use analytify_core::Date;
use analytify_ui::use_ui;
use dioxus::prelude::*;

/// The top three. Ties share a step.
#[component]
pub fn Podium(league: League, today: Date) -> Element {
    let l = use_ui().language();
    let standings = league.standings(today);
    rsx! {
        ol { class: "podium",
            for standing in standings.into_iter().take(3) {
                li { key: "{standing.member.id}", class: "place-{standing.place}",
                    strong { {name(&league, standing.member.id, l)} }
                    small { class: "numbers",
                        {l.count(standing.total, ("Punkt", "Punkte"), ("point", "points"))}
                    }
                    span { class: "step", "{standing.place}" }
                }
            }
        }
    }
}

#[component]
pub fn Table(league: League, today: Date) -> Element {
    let l = use_ui().language();
    rsx! {
        table { role: "table",
            thead { role: "rowgroup",
                tr { role: "row",
                    th { role: "columnheader", {l.t("Platz", "Place")} }
                    th { role: "columnheader", "Name" }
                    th { role: "columnheader", class: "number", {l.t("Punkte", "Points")} }
                }
            }
            tbody { role: "rowgroup",
                for standing in league.standings(today) {
                    tr { key: "{standing.member.id}", role: "row",
                        td { role: "cell", "{standing.place}" }
                        td { role: "cell",
                            if standing.member.is_me {
                                strong { {name(&league, standing.member.id, l)} }
                            } else {
                                {name(&league, standing.member.id, l)}
                            }
                        }
                        td { role: "cell", class: "number", {l.number(standing.total)} }
                    }
                }
            }
        }
        p { class: "note",
            {l.t(
                "Punkte bleiben in der Tabelle, auch wenn ein Song nicht mehr mitspielt.",
                "Points stay in the standings after a song has dropped out.",
            )}
        }
    }
}

/// Every list entry behind a score, and the days nothing is known about.
#[component]
pub fn Points(league: League, pick: Pick, today: Date) -> Element {
    let l = use_ui().language();
    let score = league.score(&pick, today);
    let started = pick.date < today;
    rsx! {
        p {
            strong { "{pick.track.title}" }
            " · {name(&league, pick.member, l)}"
        }
        p { class: "note",
            {l.t("Zählt ab", "Counts from")}
            " {l.day(pick.date.plus(1))} "
            {l.t("bis einschließlich", "until the end of")}
            " {l.day(pick.last_day())}. "
            {l.t("Punkte = Länge der Liste − Platz + 1.", "Points = list size − rank + 1.")}
        }
        if score.entries.is_empty() {
            p {
                if started {
                    {l.t(
                        "Noch keine Punkte. Der Song steht bisher in keiner Liste.",
                        "No points yet. The song is not in anyone’s list so far.",
                    )}
                } else {
                    {l.t("Die Wertung beginnt morgen.", "Scoring starts tomorrow.")}
                }
            }
        } else {
            table { role: "table",
                thead { role: "rowgroup",
                    tr { role: "row",
                        th { role: "columnheader", {l.t("Tag", "Day")} }
                        th { role: "columnheader", {l.t("Bei", "List of")} }
                        th { role: "columnheader", class: "number", {l.t("Platz", "Rank")} }
                        th { role: "columnheader", class: "number", {l.t("Punkte", "Points")} }
                    }
                }
                tbody { role: "rowgroup",
                    for (index , entry) in score.entries.iter().rev().enumerate() {
                        tr { key: "{index}", role: "row",
                            td { role: "cell", {l.day(entry.date)} }
                            td { role: "cell", {name(&league, entry.member, l)} }
                            td { role: "cell", class: "number", "#{entry.rank} / {entry.size}" }
                            td { role: "cell", class: "number", strong { "{entry.points}" } }
                        }
                    }
                }
                tfoot { role: "rowgroup",
                    tr { role: "row",
                        td { role: "cell", colspan: "3", {l.t("Zusammen", "Total")} }
                        td { role: "cell", class: "number", strong { {l.number(score.total())} } }
                    }
                }
            }
        }
        if !score.missing.is_empty() {
            p { class: "note",
                {l.count(
                    score.missing.len(),
                    ("Tagesliste fehlt und zählt deshalb nicht.", "Tageslisten fehlen und zählen deshalb nicht."),
                    ("daily list is missing and does not count.", "daily lists are missing and do not count."),
                )}
            }
        }
    }
}
