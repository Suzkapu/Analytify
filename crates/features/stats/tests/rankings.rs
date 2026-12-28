//! Top songs and artists, used like a person would. A day that is missing is never replaced
//! silently.

use analytify_core::{Basis, Capabilities, Date, Moment, Period, Ranking, SourceError, Track};
use analytify_stage::{Page, Shelf, Stage, artist, everything, note, play, ranking, song};
use analytify_stats::{StatsScreen, StatsState};
use analytify_ui::CompareStart;
use dioxus::prelude::*;

fn may(day: u32) -> Date {
    Date::new(2026, 5, day)
}

fn screen() -> Element {
    StatsState::provide();
    let mut selected = use_signal(|| None::<String>);
    rsx! {
        StatsScreen { selected: selected(), onselect: move |item: Option<String>| {
                note(item.as_deref().unwrap_or("nothing"));
                selected.set(item);
            },
        }
    }
}

fn songs(day: u32, names: &[&str]) -> Ranking<Track> {
    let songs = names.iter().map(|name| song(name, &["Lina"]));
    ranking(may(day), songs.collect())
}

/// Three days. “Kiesel” leaves the list after the first and “Hafenkran” climbs.
fn shelf() -> Shelf {
    let mira = song("Hafenkran", &["Lina"]);
    let at = |day, hour| Moment::new(may(day), hour, 30);
    Shelf::default()
        .with_songs(songs(5, &["Nordwind", "Kiesel", "Hafenkran"]))
        .with_songs(songs(7, &["Nordwind", "Tau", "Hafenkran"]))
        .with_songs(songs(14, &["Hafenkran", "Nordwind", "Neuland"]))
        .with_artists(ranking(
            may(7),
            vec![artist("Lina", None), artist("Juno", None)],
        ))
        .with_artists(ranking(
            may(14),
            vec![artist("Juno", None), artist("Lina", None)],
        ))
        .with_plays(vec![
            play(&mira, at(13, 9)),
            play(&mira, at(12, 9)),
            play(&song("Tau", &["Juno"]), at(11, 9)),
        ])
}

fn open() -> Page {
    Stage::new(screen, &shelf()).open()
}

fn open_with(start: CompareStart, shelf: &Shelf) -> Page {
    let stage = Stage::new(screen, shelf);
    stage.prefers(|prefs| prefs.compare_start = start).open()
}

fn rows(page: &Page) -> Vec<String> {
    page.texts(".ranking .item")
}

fn titles(page: &Page) -> Vec<String> {
    page.texts(".ranking .item .entry strong")
}

/// Chooses a day in the calendar behind a button.
fn pick(page: &mut Page, button: &str, day: &str) {
    page.press(button);
    page.press_in(".calendar button", day);
    assert!(page.all(".calendar").is_empty(), "the calendar closes");
}

#[test]
fn stats_open_with_the_latest_list_and_no_comparison() {
    let page = open();
    assert_eq!(titles(&page), ["Hafenkran", "Nordwind", "Neuland"]);
    assert!(page.text().contains("Last saved on"));
    assert!(page.all(".movement").is_empty() && page.can_press("Compare"));
}

#[test]
fn a_comparison_shows_who_moved_until_it_is_stopped() {
    let mut page = open();
    page.press("Compare");
    assert!(page.text().contains("with 7 May"), "{}", page.text());
    let rows_now = rows(&page);
    let moves = [
        "Up 2 places, from #3",
        "Down 1 place, from #1",
        "New, missing",
    ];
    let moved = |(row, text): (&String, &str)| row.contains(text);
    assert!(rows_now.iter().zip(moves).all(moved), "{rows_now:?}");
    assert_eq!(page.all(".movement").len(), 3);
    // Another day changes only the comparison.
    pick(&mut page, "with 7 May", "5 May 2026");
    assert!(page.can_press("with 5 May"));
    assert_eq!(titles(&page)[0], "Hafenkran");
    page.press("Stop comparing");
    assert!(page.all(".movement").is_empty() && page.can_press("Compare"));
}

#[test]
fn only_an_earlier_day_can_be_compared() {
    let mut page = open();
    page.press("Compare");
    page.press("with 7 May");
    let calendar = page.one(".calendar");
    let days = calendar.all("button").into_iter();
    let days = days.filter(|b| b.get("disabled") != "true" && !b.get("aria-pressed").is_empty());
    assert_eq!(days.map(|b| b.text()).collect::<Vec<_>>(), ["5", "7"]);
    page.escape();
    // The first list of all has nothing before it, and a comparison from the future ends.
    pick(&mut page, "14 May", "5 May 2026");
    assert_eq!(titles(&page), ["Nordwind", "Kiesel", "Hafenkran"]);
    assert!(!page.can_press("Compare"));
    assert!(!page.can_press("Stop comparing"));
}

#[test]
fn the_chosen_comparison_starts_on_its_own() {
    let mut page = open_with(CompareStart::Previous, &shelf());
    assert!(page.can_press("with 7 May"));
    page.press("Stop comparing");
    // It does not come back with the next list.
    page.press("Artists");
    assert!(page.can_press("Compare"));
    // Nothing to compare with is no reason to complain.
    let first = Shelf::default().with_songs(songs(14, &["Hafenkran"]));
    let page = open_with(CompareStart::Previous, &first);
    assert!(!page.can_press("Compare") && page.all(".notice").is_empty());
}

#[test]
fn a_day_that_the_comparison_misses_is_not_replaced_silently() {
    let month = |button: &str| {
        let mut page = open_with(CompareStart::MonthEarlier, &shelf());
        let notice = page.one(".notice").text();
        assert!(notice.contains("No ranking was saved on"), "{notice}");
        assert!(notice.contains("14 April"), "{notice}");
        assert!(page.all(".movement").is_empty());
        // The list itself is there meanwhile.
        assert_eq!(titles(&page).len(), 3);
        page.press(button);
        assert!(page.all(".notice").is_empty());
        page
    };
    assert!(month("Don’t compare").can_press("Compare"));
    let mut page = month("Compare");
    page.press("Stop comparing");
    // The question was answered, so it does not come back.
    assert!(page.all(".notice").is_empty());

    let shelf = shelf().with_songs(songs(15, &["Hafenkran"]));
    let mut page = open_with(CompareStart::WeekEarlier, &shelf);
    assert!(page.one(".notice").text().contains("8 May"));
    page.press("7 May");
    assert!(page.can_press("with 7 May") && page.all(".notice").is_empty());
}

#[test]
fn a_day_can_be_missing_in_another_period() {
    let mut long = songs(3, &["Alt"]);
    long.period = Period::SixMonths;
    let mut longer = songs(9, &["Neu"]);
    longer.period = Period::SixMonths;
    let shelf = shelf().with_songs(long).with_songs(longer);
    let start = |shelf: &Shelf| {
        let mut page = Stage::new(screen, shelf).open();
        pick(&mut page, "14 May", "7 May 2026");
        page.press("Compare");
        page.press("Period of the ranking: 4 weeks");
        page.press_in(".popover button", "6 months");
        page
    };
    let mut page = start(&shelf);
    let notice = page.one(".notice").text();
    assert!(notice.contains("7 May 2026"), "{notice}");
    assert!(rows(&page).is_empty() && page.can_press("Pick a day"));
    page.press("Latest ranking");
    assert_eq!(titles(&page), ["Neu"]);
    let mut page = start(&shelf);
    page.press("3 May");
    assert_eq!(titles(&page), ["Alt"]);
}

#[test]
fn a_comparison_that_another_period_lacks_can_be_replaced() {
    let mut long = songs(14, &["Alt"]);
    long.period = Period::SixMonths;
    let mut page = Stage::new(screen, &shelf().with_songs(long)).open();
    page.press("Compare");
    page.press("Period of the ranking: 4 weeks");
    page.press_in(".popover button", "6 months");
    assert!(page.one(".notice").text().contains("7 May 2026"));
    assert_eq!(titles(&page), ["Alt"]);
    page.press("Don’t compare");
    assert!(page.all(".notice").is_empty());
}

#[test]
fn details_tell_the_way_through_the_ranks() {
    let mut page = open();
    page.press("Compare");
    page.press("Hafenkran Lina");
    let details = page.one(".details").text();
    for part in [
        "Selected song",
        "Up 2 places, from #3 to #1",
        "Album Album",
        "Best rank #1 · 14 May 2026",
        "Recorded plays 2 since 11 May",
        "Last played 13 May, 09:30",
    ] {
        assert!(details.contains(part), "{part}: {details}");
    }
    let days = page.texts(".past-ranks li");
    let expected = ["14 May 2026 #1", "7 May 2026 #3", "5 May 2026 #3"];
    assert!(
        days.iter()
            .zip(expected)
            .all(|(day, end)| day.ends_with(end)),
        "{days:?}"
    );
    let pressed = page.all(".past-ranks button").into_iter();
    let pressed: Vec<_> = pressed.map(|b| b.get("aria-pressed")).collect();
    assert_eq!(pressed, ["true", "false", "false"]);
    assert_eq!(page.texts(".ranking .active strong"), ["Hafenkran"]);
    // A day opens the list from back then, and the details stay.
    page.press_nth(".past-ranks button", 2);
    assert_eq!(titles(&page), ["Nordwind", "Kiesel", "Hafenkran"]);
    assert!(page.one(".details").text().contains("Number 3"));
    page.press("Close details");
    assert!(page.all(".details").is_empty());
    // The entry itself opens and closes them, too.
    page.press("Hafenkran Lina");
    page.press("Hafenkran Lina");
    assert!(page.all(".details").is_empty());
}

#[test]
fn only_a_long_climb_earns_a_flame() {
    let mut names: Vec<_> = (0..12).map(|n| format!("Song {n:02}")).collect();
    let list = |day, names: &[String]| {
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        songs(day, &names)
    };
    let shelf = Shelf::default().with_songs(list(7, &names));
    names.rotate_right(1);
    let shelf = shelf.with_songs(list(14, &names));
    let page = open_with(CompareStart::Previous, &shelf);
    let flames = page.all(".ranking .item").into_iter();
    let flames: Vec<_> = flames.map(|row| row.all(".flame").len()).collect();
    assert_eq!((flames[0], flames[1..].iter().sum::<usize>()), (1, 0));
}

#[test]
fn details_say_what_nobody_knows() {
    let shelf = Shelf::default().with_songs(songs(14, &["Hafenkran"]));
    let mut can = everything();
    can.history = false;
    let mut page = Stage::new(screen, &shelf.clone().that_can(can)).open();
    page.press("Hafenkran Lina");
    let details = page.one(".details").text();
    assert!(details.contains("There is no earlier ranking to compare with yet."));
    assert!(page.all(".chart-card").is_empty());
    assert!(!details.contains("Recorded plays") && !shelf.asked().contains(&"plays".into()));
    // The plays can fail while the list is there.
    let mut page = Stage::new(screen, &shelf.that_can(everything())).open();
    page.press("Hafenkran Lina");
    let details = page.one(".details");
    assert!(!details.text().contains("Recorded plays"));
    assert_eq!(details.all(".notice").len(), 1);
}

#[test]
fn a_song_that_left_the_list_is_found_in_the_past() {
    let mut page = open();
    page.press("Hafenkran Lina");
    page.press_nth(".past-ranks button", 2);
    page.press("Kiesel Lina");
    page.press_nth(".past-ranks button", 0);
    // It is not in the open list, but the details still know it.
    let details = page.one(".details").text();
    assert!(details.contains("Kiesel") && details.contains("Not in this ranking"));
    assert!(details.contains("not in the list"));
    // Earlier lists are loaded for the details, but nobody asked to search them.
    page.fill("Search songs or artists", "kiesel");
    assert!(page.text().contains("No matches in this ranking"));
    assert!(!page.text().contains("In past rankings"));
    page.press("Close details");
    page.press_nth("button.switch-row", 0);
    page.fill("Search songs or artists", "");
    assert!(!page.text().contains("In past rankings"));
    page.fill("Search songs or artists", "kiesel");
    let found = page.one(".collection.rows .item").text();
    assert!(
        found.contains("Kiesel") && found.contains("#2 · 4 weeks"),
        "{found}"
    );
    assert!(!page.text().contains("No matches in this ranking"));
    page.press("Open list");
    assert_eq!(titles(&page), ["Kiesel"]);
    assert!(page.can_press("5 May"));
}

#[test]
fn a_search_without_a_match_can_be_cleared() {
    let mut page = open();
    page.fill("Search songs or artists", "LINA");
    assert_eq!(titles(&page).len(), 3);
    page.fill("Search songs or artists", "nord");
    // The place in the whole list stays.
    assert!(rows(&page)[0].starts_with("Rank 2"), "{:?}", rows(&page));
    page.fill("Search songs or artists", "nothing");
    page.press_in(".notice button", "Clear search");
    assert_eq!(titles(&page).len(), 3);
    assert_eq!(page.field("Search songs or artists").get("value"), "");
}

#[test]
fn artists_are_a_list_of_their_own() {
    let mut page = open();
    page.press("Hafenkran Lina");
    page.press("Artists");
    // Nothing of the songs stays open.
    assert_eq!(page.notes(), ["Hafenkran", "nothing"]);
    assert!(page.all(".details").is_empty());
    assert_eq!(titles(&page), ["Juno", "Lina"]);
    page.press("Compare");
    page.press("Lina");
    let details = page.one(".details").text();
    assert!(details.contains("Selected artist") && details.contains("Down 1 place"));
    // Plays count for everyone who takes part.
    assert!(details.contains("Recorded plays 2") && !details.contains("Album"));
}

#[test]
fn lists_that_count_differently_are_not_compared() {
    let mut other = songs(7, &["Nordwind", "Hafenkran"]);
    other.basis = Basis::Calculated;
    let shelf = Shelf::default()
        .with_songs(other)
        .with_songs(songs(14, &["Hafenkran", "Nordwind"]));
    let mut page = Stage::new(screen, &shelf).open();
    page.press("Compare");
    assert!(page.all(".movement").is_empty());
    page.press("Hafenkran Lina");
    assert!(page.one(".details").text().contains("Number 1"));
    assert!(page.all(".past-ranks").is_empty());
}

#[test]
fn a_source_without_saved_lists_offers_only_today() {
    let shelf = shelf().that_can(Capabilities::default());
    let mut page = open_with(CompareStart::Previous, &shelf);
    assert!(page.text().contains("As of 14 May"));
    assert!(!page.can_press("Compare") && !page.can_press("14 May"));
    assert!(!page.can_press("Genres") && page.all(".movement").is_empty());
    page.fill("Search songs or artists", "kiesel");
    assert!(page.all("button.switch-row").is_empty());
}

#[test]
fn without_a_list_the_page_says_so() {
    let page = Stage::new(screen, &Shelf::default()).open();
    assert!(page.one(".notice").text().contains("No ranking yet"));
    assert!(page.can_press("Pick a day") && !page.can_press("Compare"));
    // A list can also be there and empty.
    let page = Stage::new(screen, &Shelf::default().with_songs(songs(14, &[]))).open();
    assert!(page.one(".notice").text().contains("Nothing played yet"));
}

#[test]
fn a_failure_keeps_the_list_and_can_be_tried_again() {
    let shelf = shelf();
    shelf.fails(SourceError::Offline);
    let mut page = Stage::new(screen, &shelf).open();
    assert!(page.one(".notice").text().contains("No connection") && rows(&page).is_empty());
    shelf.fails(None);
    page.press("Try again");
    assert_eq!(titles(&page).len(), 3);
    shelf.asked();
    shelf.fails(SourceError::Offline);
    page.press("Refresh");
    let asked = shelf.asked();
    assert_eq!(asked[..2], ["refresh", "songs 2026-05-14"], "{asked:?}");
    assert!(
        page.text()
            .contains("You are seeing the last loaded result.")
    );
    assert_eq!(titles(&page).len(), 3);
}

#[test]
fn the_first_place_stands_out_only_if_wanted() {
    let first = |on| {
        let stage = Stage::new(screen, &shelf());
        let page = stage.prefers(|prefs| prefs.highlight_first = on).open();
        page.all(".ranking .first").len()
    };
    assert_eq!((first(true), first(false)), (1, 0));
}
