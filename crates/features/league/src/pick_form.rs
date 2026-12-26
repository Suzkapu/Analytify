use crate::{League, Rejection, last_scoring_day, round_start};
use analytify_core::{Date, Track, matches};
use analytify_ui::{Cover, Dialog, Language, SearchField, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

const RESULTS: usize = 12;

/// A song that can be found, and why it can't be picked if that is so.
#[derive(Clone, PartialEq, Debug)]
pub struct Candidate {
    pub track: Rc<Track>,
    pub verdict: Result<(), Rejection>,
}

/// Checks every song for me.
pub fn candidates(songs: &[Rc<Track>], league: &League, today: Date) -> Vec<Candidate> {
    let candidate = |track: &Rc<Track>| Candidate {
        track: track.clone(),
        verdict: league.check(&track.id, today),
    };
    songs.iter().map(candidate).collect()
}

/// The first songs that fit the search. Without a search all of them fit.
fn found(songs: &[Candidate], text: &str) -> Vec<Candidate> {
    let fits = |song: &&Candidate| {
        let track = &song.track;
        text.trim().is_empty() || matches(text, &[&track.title, &track.artist_names()])
    };
    let mut found: Vec<_> = songs.iter().filter(fits).cloned().collect();
    // Songs that can be picked come first, otherwise finding one takes many tries.
    found.sort_by_key(|song| song.verdict.is_err());
    found.truncate(RESULTS);
    found
}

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
            "Von allen anderen ({without_ranking}) fehlt das Ranking. Ohne lässt sich nicht prüfen, ob jemand den Song kennt."
        ),
        (Rejection::Unproven { without_ranking }, Language::En) => format!(
            "The rankings of all others ({without_ranking}) are missing. Without one nobody can tell whether someone knows the song."
        ),
    }
}

/// Search, check, confirm. The dates are shown before anything is final.
#[component]
pub fn PickForm(
    songs: Vec<Candidate>,
    today: Date,
    onpick: EventHandler<Rc<Track>>,
    onclose: EventHandler<()>,
) -> Element {
    let l = use_ui().language();
    let mut query = use_signal(String::new);
    let mut chosen = use_signal(|| None::<Candidate>);
    let text = query();
    let found = found(&songs, &text);
    rsx! {
        Dialog { title: l.t("Song für diese Woche", "Song for this week"), onclose,
            if let Some(Candidate { track, verdict: result }) = chosen() {
                {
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
                                    onclose.call(());
                                    onpick.call(track.clone());
                                },
                                {l.t("Song empfehlen", "Recommend this song")}
                            }
                        }
                    }
                }
            } else {
                p { class: "note",
                    {l.t(
                        "Der Song muss bei mehr als der Hälfte der anderen fehlen und darf bei niemandem in den Top 20 sein. Wer keine Daten hat, zählt nicht mit.",
                        "The song has to be missing from more than half of the others’ lists and can’t be in anyone’s top 20. Members without data don’t count.",
                    )}
                }
                SearchField {
                    label: l.t("Song oder Artist suchen", "Search songs or artists"),
                    value: text.clone(),
                    oninput: move |text| query.set(text),
                }
                if found.is_empty() {
                    p { {l.t("Keine Treffer.", "No matches.")} }
                }
                ul { class: "collection rows",
                    for song in found {
                        li { key: "{song.track.id}", class: "item",
                            Cover {
                                art: song.track.album.art.clone(),
                                name: song.track.title.clone(),
                                url: song.track.url.clone(),
                            }
                            button {
                                class: "entry",
                                r#type: "button",
                                onclick: {
                                    let song = song.clone();
                                    move |_| chosen.set(Some(song.clone()))
                                },
                                strong { "{song.track.title}" }
                                small { {song.track.artist_names()} }
                            }
                            if song.verdict.is_ok() {
                                small { class: "accent", {l.t("passt", "allowed")} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DayList, Member};

    #[test]
    fn a_rejection_names_its_reason_in_both_languages() {
        let too_known = Rejection::TooKnown {
            missing_from: 1,
            needed: 3,
        };
        let unproven = Rejection::Unproven { without_ranking: 4 };
        for (rejection, de, en) in [
            (Rejection::TooHigh { rank: 12 }, "Platz 12", "#12"),
            (too_known, "mindestens 3", "at least 3"),
            (unproven, "allen anderen (4)", "all others (4)"),
        ] {
            assert!(explain(rejection, Language::De).contains(de));
            assert!(explain(rejection, Language::En).contains(en));
        }
    }

    fn track(n: usize) -> Rc<Track> {
        Rc::new(Track {
            id: n.to_string(),
            title: format!("Song {n}"),
            artists: Vec::new(),
            album: Rc::new(analytify_core::Album {
                id: String::new(),
                title: String::new(),
                artist: String::new(),
                released: None,
                total: None,
                art: Default::default(),
                url: None,
            }),
            seconds: 0,
            explicit: false,
            url: None,
            isrc: None,
        })
    }

    #[test]
    fn every_song_is_checked_against_the_others() {
        let today = Date::new(2026, 5, 14);
        let member = |id: usize| Member {
            id,
            name: String::new(),
            is_me: id == 0,
            earlier_points: 0,
        };
        let lists = [((1, round_start(today)), DayList::new(["2"]))];
        let league = League {
            id: String::new(),
            name: String::new(),
            zone: String::new(),
            limit: 2,
            owner: 0,
            members: vec![member(0), member(1)],
            picks: Vec::new(),
            lists: Rc::new(lists.into()),
            closed: false,
            invited_until: None,
        };
        let found = candidates(&[track(1), track(2)], &league, today);
        let verdicts: Vec<_> = found.iter().map(|song| song.verdict).collect();
        assert_eq!(verdicts, [Ok(()), Err(Rejection::TooHigh { rank: 1 })]);
        assert_eq!(found[1].track.title, "Song 2");
    }

    #[test]
    fn songs_that_can_be_picked_come_first_and_the_search_narrows_them() {
        let song = |n: usize| Candidate {
            track: track(n),
            verdict: if n < 3 {
                Err(Rejection::TooHigh { rank: 1 })
            } else {
                Ok(())
            },
        };
        let songs: Vec<_> = (0..14).map(song).collect();
        let titles = |text: &str| -> Vec<String> {
            let found = found(&songs, text).into_iter();
            found.map(|song| song.track.title.clone()).collect()
        };
        let all = titles(" ");
        assert_eq!((all.len(), all[0].as_str()), (12, "Song 3"));
        assert_eq!(all[11], "Song 0");
        assert_eq!(titles("song 13"), ["Song 13"]);
        assert!(titles("made up").is_empty());
    }
}
