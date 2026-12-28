//! Every play by day. A day without a recording must never look like a day without music.

use analytify_core::{
    Coverage, CoverageResult, Date, Moment, Play, PlayLog, SourceError, SourceId,
};
use analytify_history::{HistoryScreen, HistoryState};
use analytify_stage::{Page, Shelf, Stage, note, play, song};
use dioxus::prelude::*;

fn at(day: u32, hour: u16) -> Moment {
    Moment::new(Date::new(2026, 5, day), hour, 30)
}

fn screen() -> Element {
    HistoryState::provide();
    let mut selected = use_signal(|| None::<String>);
    rsx! {
        HistoryScreen {
            selected: selected(),
            onselect: move |item: Option<String>| {
                note(item.as_deref().unwrap_or("nothing"));
                selected.set(item);
            },
        }
        button { onclick: move |_| selected.set(Some("gone".into())), "An old link" }
    }
}

fn plays() -> Vec<Play> {
    let (harbour, tau) = (song("Hafenkran", &["Lina"]), song("Tau", &["Juno"]));
    vec![
        play(&harbour, at(14, 9)),
        play(&tau, at(14, 8)),
        play(&harbour, at(12, 7)),
        play(&tau, at(1, 7)),
    ]
}

/// Nothing was recorded on 13 May.
fn with_gap() -> Shelf {
    let midnight = |day| Moment::new(Date::new(2026, 5, day), 0, 0);
    let gap = Coverage {
        source: SourceId::Sample,
        start: midnight(13),
        end: midnight(14),
        result: CoverageResult::Gap,
    };
    Shelf::default().with_log(PlayLog::new(plays(), vec![gap], at(14, 12)))
}

fn open() -> Page {
    Stage::new(screen, &with_gap()).open()
}

fn heads(page: &Page) -> Vec<String> {
    page.texts("section h2")
}

fn rows(page: &Page) -> Vec<String> {
    page.texts(".plays .item")
}

#[test]
fn plays_stand_by_day_and_a_gap_says_that_nobody_knows() {
    let page = open();
    assert!(page.text().contains("Updated 14 May, 12:30"));
    let days = page.texts("section.stack");
    assert_eq!(days.len(), 4, "{days:?}");
    assert!(days[0].starts_with("Thursday, 14 May 2 plays"), "{days:?}");
    assert!(days[1].contains("Not recorded.") && !days[1].contains("plays"));
    assert!(days[2].contains("1 play "), "{days:?}");
    assert_eq!(rows(&page)[0], "09:30 Hafenkran Lina");
}

#[test]
fn one_day_can_be_chosen_and_let_go() {
    let mut page = open();
    page.press_in(".week-day", "12 May 2026");
    assert_eq!(rows(&page), ["07:30 Hafenkran Lina"]);
    page.press("Remove filter: 12 May");
    assert_eq!(heads(&page).len(), 4);
    // The same day again does the same, and a gap can be looked at.
    page.press_in(".week-day", "13 May 2026");
    assert!(rows(&page).is_empty() && page.text().contains("Not recorded."));
    page.press_in(".week-day", "13 May 2026");
    assert_eq!(heads(&page).len(), 4);
    // Days without anything can't be chosen.
    let days = page.all(".week-day").into_iter();
    let off: Vec<_> = days.map(|day| day.get("disabled") == "true").collect();
    assert_eq!(off, [true, false, false, false, true, true, true]);
}

#[test]
fn an_earlier_day_is_reached_by_week_or_by_month() {
    let mut page = open();
    let week = |page: &Page| page.all(".week-day")[0].get("aria-label").to_string();
    assert_eq!(week(&page), "11 May 2026");
    assert!(!page.can_press("Next week"));
    page.press("Previous week");
    assert_eq!(week(&page), "4 May 2026");
    page.press("Next week");
    assert_eq!(week(&page), "11 May 2026");
    page.press("May");
    page.press_in(".calendar button", "1 May 2026");
    assert!(page.all(".calendar").is_empty());
    assert_eq!(rows(&page), ["07:30 Tau Juno"]);
    // The strip goes along, and nothing lies before the first day.
    assert_eq!(week(&page), "27 April 2026");
    assert!(!page.can_press("Previous week") && page.can_press("Next week"));
}

#[test]
fn a_search_looks_at_every_day_and_can_be_cleared() {
    let mut page = open();
    page.fill("Search songs or artists", "juno");
    assert_eq!(rows(&page), ["08:30 Tau Juno", "07:30 Tau Juno"]);
    // A search asks for songs, so it says nothing about gaps.
    assert!(!page.text().contains("Not recorded."));
    page.press_in(".week-day", "12 May 2026");
    assert!(page.one(".notice").text().contains("No matches"));
    // One button lets go of both.
    page.press("Show all plays");
    assert_eq!(rows(&page).len(), 4);
    assert!(page.all(".chip").is_empty());
}

#[test]
fn details_count_the_plays_of_one_song() {
    let mut page = open();
    page.press_nth(".plays .entry", 0);
    let details = page.one(".details").text();
    for part in [
        "Plays of this song",
        "2 recorded plays",
        "Recorded since 1 May 2026.",
        "There are gaps, so there may have been more.",
    ] {
        assert!(details.contains(part), "{part}: {details}");
    }
    let times = page.texts(".play-times li");
    assert_eq!(times.len(), 2);
    assert!(
        times[0].contains("14 May") && times[0].ends_with("09:30"),
        "{times:?}"
    );
    assert_eq!(page.all(".plays .item.active").len(), 2);
    // The same song on another day closes them as well.
    page.press_nth(".plays .entry", 2);
    assert!(page.all(".details").is_empty());
    page.press_nth(".plays .entry", 1);
    page.press("Close details");
    assert_eq!(page.notes(), ["Hafenkran", "nothing", "Tau", "nothing"]);
}

#[test]
fn an_old_link_says_that_the_song_is_gone() {
    let mut page = Stage::new(screen, &Shelf::default().with_plays(plays())).open();
    page.press("An old link");
    let details = page.one(".details").text();
    assert!(
        details.contains("This song is no longer in the history."),
        "{details}"
    );
    page.press_nth(".plays .entry", 1);
    // Without a known gap nothing hints at one.
    assert!(!page.one(".details").text().contains("There are gaps"));
}

#[test]
fn a_long_history_arrives_in_parts() {
    let tau = song("Tau", &["Juno"]);
    let many = (0..130).map(|n| play(&tau, Moment::new(Date::new(2026, 5, 14), n * 5, 0)));
    let mut page = Stage::new(screen, &Shelf::default().with_plays(many.collect())).open();
    assert_eq!(rows(&page).len(), 60);
    assert_eq!(page.one(".show-more small").text(), "60 of 130");
    // A day whose plays come later does not show yet.
    let days = page.all("section.stack").into_iter();
    assert!(
        days.map(|day| day.all(".item").len())
            .all(|plays| plays > 0)
    );
    page.press("Show more");
    assert_eq!(rows(&page).len(), 120);
    page.press("Show more");
    assert_eq!(rows(&page).len(), 130);
    assert!(page.all(".show-more").is_empty());
    // A new search starts with the first part again.
    page.fill("Search songs or artists", "tau");
    assert_eq!(rows(&page).len(), 60);
}

#[test]
fn the_days_appear_as_soon_as_the_first_play_arrives() {
    let shelf = Shelf::default().with_plays(vec![]);
    let mut page = Stage::new(screen, &shelf).open();
    assert!(page.one(".notice").text().contains("Nothing recorded yet"));
    assert!(!page.can_press("Show all plays") && page.all(".week-day").is_empty());
    let _ = shelf.with_plays(plays());
    page.press("Refresh");
    assert_eq!(rows(&page).len(), 4);
    assert_eq!(page.all(".week-day").len(), 7);
}

#[test]
fn a_failure_keeps_what_was_there() {
    let shelf = with_gap();
    shelf.fails(SourceError::Offline);
    let mut page = Stage::new(screen, &shelf).open();
    assert!(page.one(".notice").text().contains("No connection"));
    assert!(page.all(".search").is_empty() && page.all(".week-strip").is_empty());
    shelf.fails(None);
    page.press("Try again");
    assert_eq!(rows(&page).len(), 4);
    shelf.asked();
    shelf.fails(SourceError::Offline);
    page.press("Refresh");
    assert_eq!(shelf.asked(), ["refresh", "plays"]);
    assert_eq!(rows(&page).len(), 4);
    assert!(
        page.text()
            .contains("You are seeing the last loaded result.")
    );
}
