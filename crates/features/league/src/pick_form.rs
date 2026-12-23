use crate::{League, LeagueState, Rejection, last_scoring_day, round_start};
use analytify_core::{Date, Track, matches};
use analytify_ui::{Cover, Dialog, Language, SearchField, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

const RESULTS: usize = 12;

fn explain(rejection: Rejection, l: Language) -> String {
    match (rejection, l) {
        (Rejection::TooHigh { rank }, Language::De) => {
            format!("Der Song steht bei jemandem schon auf Platz {rank}. Top 20 geht nicht.")
        }
        (Rejection::TooHigh { rank }, Language::En) => {
            format!("Someone already has this song at #{rank}. Top 20 is not allowed.")
        }
        (
            Rejection::TooKnown {
                missing_from,
                needed,
            },
            Language::De,
        ) => format!(
            "Der Song fehlt nur in {missing_from} Listen. Er muss in mindestens {needed} fehlen."
        ),
        (
            Rejection::TooKnown {
                missing_from,
                needed,
            },
            Language::En,
        ) => format!(
            "The song is missing from only {missing_from} lists. It has to be missing from at least {needed}."
        ),
        (Rejection::Unproven { without_ranking }, Language::De) => format!(
            "Von {without_ranking} Mitgliedern fehlt das Ranking. Ohne lässt sich nicht prüfen, ob sie den Song kennen."
        ),
        (Rejection::Unproven { without_ranking }, Language::En) => format!(
            "The ranking of {without_ranking} members is missing. Without it nobody can tell whether they know the song."
        ),
    }
}

/// Search, check, confirm. The dates are shown before anything is final.
#[component]
pub fn PickForm(league: League, today: Date, onclose: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let state = use_context::<LeagueState>();
    let mut query = use_signal(String::new);
    let mut chosen = use_signal(|| None::<Rc<Track>>);
    let songs = state.songs.read();
    let text = query();
    let mut found: Vec<_> = songs
        .iter()
        .filter(|t| !text.trim().is_empty() && matches(&text, &[&t.title, &t.artist_names()]))
        .cloned()
        .collect();
    // Songs that can be picked come first, otherwise finding one takes many tries.
    found.sort_by_cached_key(|t| league.check(&t.id, today).is_err());
    found.truncate(RESULTS);
    let id = league.id.clone();
    rsx! {
        Dialog { title: l.t("Song für diese Woche", "Song for this week"), onclose,
            if let Some(track) = chosen() {
                {
                    let result = league.check(&track.id, today);
                    rsx! {
                        div { class: "my-pick",
                            Cover {
                                art: track.album.art.clone(),
                                name: track.title.clone(),
                                url: track.url.clone(),
                            }
                            span {
                                strong { "{track.title}" }
                                small { {track.artist_names()} }
                            }
                        }
                        match result {
                            Ok(()) => rsx! {
                                p {
                                    {l.t("Der Song passt. Er zählt ab", "This song works. It counts from")}
                                    " {l.weekday_and_day(today.plus(1))} "
                                    {l.t("bis einschließlich", "until the end of")}
                                    " {l.weekday_and_day(last_scoring_day(round_start(today)))}."
                                }
                                p { class: "note",
                                    {l.t(
                                        "Danach lässt sich der Pick für diese Woche nicht mehr ändern.",
                                        "You can’t change the pick for this week afterwards.",
                                    )}
                                }
                            },
                            Err(rejection) => rsx! {
                                p { role: "alert", {explain(rejection, l)} }
                            },
                        }
                        div { class: "actions end",
                            button { r#type: "button", onclick: move |_| chosen.set(None),
                                {l.t("Anderer Song", "Another song")}
                            }
                            button {
                                class: "primary",
                                r#type: "button",
                                disabled: result.is_err(),
                                onclick: move |_| {
                                    state.change(&id, |league| {
                                        league.pick(track.clone(), today);
                                    });
                                    onclose.call(());
                                    ui.say(l.t("Dein Pick ist dabei", "Your pick is in"));
                                },
                                {l.t("Song empfehlen", "Recommend this song")}
                            }
                        }
                    }
                }
            } else {
                p { class: "note",
                    {l.t(
                        "Der Song muss bei mehr als der Hälfte der anderen fehlen und darf bei niemandem in den Top 20 sein.",
                        "The song has to be missing from more than half of the others’ lists and can’t be in anyone’s top 20.",
                    )}
                }
                SearchField {
                    label: l.t("Song oder Artist suchen", "Search songs or artists"),
                    value: text.clone(),
                    oninput: move |text| query.set(text),
                }
                if found.is_empty() && !text.trim().is_empty() {
                    p { {l.t("Keine Treffer.", "No matches.")} }
                }
                ul { class: "collection rows",
                    for track in found {
                        li { key: "{track.id}", class: "item",
                            Cover {
                                art: track.album.art.clone(),
                                name: track.title.clone(),
                                url: track.url.clone(),
                            }
                            button {
                                class: "entry",
                                r#type: "button",
                                onclick: {
                                    let track = track.clone();
                                    move |_| chosen.set(Some(track.clone()))
                                },
                                strong { "{track.title}" }
                                small { {track.artist_names()} }
                            }
                            if league.check(&track.id, today).is_ok() {
                                small { class: "accent", {l.t("passt", "allowed")} }
                            }
                        }
                    }
                }
            }
        }
    }
}
