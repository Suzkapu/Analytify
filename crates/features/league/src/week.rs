use crate::{
    Candidate, League, Pick,
    pick_form::PickForm,
    round_start,
    screen::name,
    table::{Podium, Points, Table},
};
use analytify_core::{Date, Track};
use analytify_ui::{Collection, Cover, Dialog, Feature, Icon, Notice, PanelHead, Symbol, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

#[derive(Clone, PartialEq)]
enum Open {
    Pick,
    Table,
    Points(Pick),
}

/// One league with its picks and points. Whoever shows it saves the pick.
#[component]
pub fn RoundOfWeek(
    league: League,
    today: Date,
    open: bool,
    songs: Vec<Candidate>,
    onpick: EventHandler<Rc<Track>>,
) -> Element {
    let l = use_ui().language();
    let mut dialog = use_signal(|| None::<Open>);
    let close = move |()| dialog.set(None);
    rsx! {
        Week {
            league: league.clone(),
            today,
            open,
            onpick: move |()| dialog.set(Some(Open::Pick)),
        }
        div { class: "week",
            Recommendations {
                league: league.clone(),
                today,
                onpoints: move |pick| dialog.set(Some(Open::Points(pick))),
            }
            section { class: "panel standings",
                PanelHead { title: l.t("Bestenliste", "Standings"),
                    button {
                        class: "plain quiet",
                        r#type: "button",
                        onclick: move |_| dialog.set(Some(Open::Table)),
                        {l.t("Alle Plätze", "All places")}
                        Symbol { icon: Icon::ArrowOut }
                    }
                }
                Podium { league: league.clone(), today }
            }
        }
        match dialog() {
            Some(Open::Pick) => rsx! {
                PickForm { songs, today, onpick, onclose: close }
            },
            Some(Open::Table) => rsx! {
                Dialog { title: l.t("Tabelle", "Standings"), onclose: close,
                    Table { league: league.clone(), today }
                }
            },
            Some(Open::Points(pick)) => rsx! {
                Dialog {
                    title: l.t("Woher kommen die Punkte?", "Where do the points come from?"),
                    onclose: close,
                    Points { league: league.clone(), pick, today }
                }
            },
            None => rsx! {},
        }
    }
}

#[component]
fn Week(league: League, today: Date, open: bool, onpick: EventHandler<()>) -> Element {
    let l = use_ui().language();
    let next = round_start(today).plus(7);
    let left = next.days_since(today) as usize;
    rsx! {
        section { class: "panel week-head",
            div { class: "grow",
                h2 { "{league.name} · {l.t(\"Diese Woche\", \"This week\")}" }
                small {
                    {l.t("Neue Runde", "New round")}
                    " {l.weekday(next.weekday()).chars().take(2).collect::<String>()}, 00:00"
                    " ({league.zone})"
                    if left == 1 {
                        " · {l.t(\"morgen\", \"tomorrow\")}"
                    }
                }
                if let Some(pick) = league.my_pick(today) {
                    div { class: "my-pick",
                        Cover {
                            art: pick.track.album.art.clone(),
                            name: pick.track.title.clone(),
                            url: pick.track.url.clone(),
                        }
                        span {
                            strong { "{pick.track.title}" }
                            small { "{pick.track.artist_names()} · {l.t(\"dein Pick\", \"your pick\")}" }
                        }
                    }
                } else if league.closed {
                    p { {l.t("Diese Liga ist geschlossen", "This league is closed")} }
                }
            }
            if league.my_pick(today).is_none() && !league.closed {
                button { class: "primary", r#type: "button", disabled: !open, onclick: move |_| onpick.call(()),
                    Symbol { icon: Icon::Music }
                    {l.t("Song auswählen", "Choose a song")}
                }
            }
        }
    }
}

#[component]
fn Recommendations(league: League, today: Date, onpoints: EventHandler<Pick>) -> Element {
    let l = use_ui().language();
    let picks = league.active_picks(today);
    rsx! {
        section { class: "panel recommendations",
            PanelHead { title: l.t("Empfehlungen", "Recommendations"),
                if !picks.is_empty() {
                    small { "{picks.len()} {l.t(\"aktiv\", \"active\")}" }
                }
            }
            if picks.is_empty() {
                Notice {
                    title: l.t("Noch keine Empfehlungen", "No recommendations yet"),
                    text: l.t("Mach den Anfang.", "Be the first."),
                }
            }
            Collection { feature: Feature::League, class: "picks",
                for pick in picks {
                    {
                        let score = league.score(&pick, today);
                        let chosen = pick.clone();
                        rsx! {
                            // Two people may pick the same song.
                            li { key: "{pick.member}-{pick.date}", class: "item",
                                Cover {
                                    art: pick.track.album.art.clone(),
                                    name: pick.track.title.clone(),
                                    url: pick.track.url.clone(),
                                }
                                button { class: "entry", r#type: "button", onclick: move |_| onpoints.call(chosen.clone()),
                                    strong { "{pick.track.title}" }
                                    small { {pick.track.artist_names()} }
                                    small {
                                        {name(&league, pick.member, l)}
                                        " · {l.t(\"bis\", \"until\")} {l.day(pick.last_day())}"
                                    }
                                }
                                span { class: "aside",
                                    strong { class: "numbers",
                                        {l.count(score.total(), ("Punkt", "Punkte"), ("point", "points"))}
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
