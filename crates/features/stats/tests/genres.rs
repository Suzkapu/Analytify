//! Genres. A share is only shown if it is true for every artist of the list.

use analytify_core::{Artist, Date, Ranking, SourceError};
use analytify_stage::{Page, Shelf, Stage, artist, ranking, song};
use analytify_stats::{StatsScreen, StatsState};
use dioxus::prelude::*;

type Listed<'a> = &'a [(&'a str, Option<&'a [&'a str]>)];

fn screen() -> Element {
    StatsState::provide();
    rsx! {
        StatsScreen { selected: None, onselect: |_| {} }
    }
}

fn day(day: u32, artists: Listed) -> Ranking<Artist> {
    let artists = artists.iter().map(|(name, genres)| artist(name, *genres));
    ranking(Date::new(2026, 5, day), artists.collect())
}

/// Folk leads, one artist has no genre, and a week ago there was no pop.
fn now() -> Ranking<Artist> {
    day(
        14,
        &[
            ("Lina", Some(&["folk"])),
            ("Juno", Some(&["folk", "pop"])),
            ("Ada", Some(&[])),
            ("Ben", Some(&["folk"])),
        ],
    )
}

fn before() -> Ranking<Artist> {
    day(7, &[("Lina", Some(&["folk"])), ("Ada", Some(&[]))])
}

fn open(shelf: &Shelf) -> Page {
    let mut page = Stage::new(screen, shelf).open();
    page.press("Genres");
    page
}

fn rows(page: &Page) -> Vec<String> {
    page.texts(".genres .item")
}

#[test]
fn every_artist_counts_once_and_shows_on_demand() {
    let mut page = open(&Shelf::default().with_artists(now()));
    assert_eq!(rows(&page), ["folk 63 %", "Unknown 25 %", "pop 12 %"]);
    // The longest bar fills the row.
    let first = page.all(".bar-now")[0].get("style");
    assert_eq!(first, "width:100%");
    page.press("folk 63 %");
    assert_eq!(page.texts(".genre-artists li"), ["Lina", "Juno", "Ben"]);
    // One at a time, and the same one closes it.
    page.press("Unknown 25 %");
    assert_eq!(page.texts(".genre-artists li"), ["Ada"]);
    page.press("Unknown 25 %");
    assert!(page.all(".genre-artists").is_empty());
}

#[test]
fn a_comparison_says_how_it_was_before() {
    let shelf = Shelf::default().with_artists(before()).with_artists(now());
    let mut page = open(&shelf);
    assert!(page.all(".bar-then").is_empty());
    page.press("Compare");
    let expected = [
        "folk before 50 % 63 %",
        "Unknown before 50 % 25 %",
        "pop absent before 12 %",
    ];
    assert_eq!(rows(&page), expected);
    assert!(!page.text().contains("can’t be compared"));
    // Both days share one scale, so that the bars can be compared.
    let styles = |class| {
        let all = page.all(class).into_iter();
        all.map(|bar| bar.get("style").to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(styles(".bar-now"), ["width:100%", "width:40%", "width:20%"]);
    assert_eq!(styles(".bar-then"), ["left:80%", "left:80%", "left:0%"]);
    let changes = [
        "left:80%;width:20%",
        "left:40%;width:40%",
        "left:0%;width:20%",
    ];
    assert_eq!(styles(".bar-change"), changes);
}

#[test]
fn a_day_without_saved_genres_is_not_compared() {
    let shelf = Shelf::default()
        .with_artists(day(7, &[("Lina", None)]))
        .with_artists(now());
    let mut page = open(&shelf);
    page.press("Compare");
    assert!(
        page.text()
            .contains("The earlier day can’t be compared here")
    );
    assert_eq!(rows(&page)[0], "folk 63 %");
    assert!(page.all(".bar-then").is_empty());
}

#[test]
fn shares_are_not_guessed_while_an_answer_is_missing() {
    let gaps: Listed = &[("Lina", Some(&["folk"])), ("Juno", None), ("Ada", None)];
    let shelf = Shelf::default().with_artists(day(14, gaps));
    let mut page = open(&shelf);
    let notice = page.one(".notice").text();
    assert!(notice.contains("did not answer for 2 artists"), "{notice}");
    assert!(page.all(".genres").is_empty() && !page.text().contains('%'));
    shelf.asked();
    page.press("Try again");
    assert_eq!(shelf.asked(), ["refresh", "artists 2026-05-14"]);
    let mut german = Stage::new(screen, &shelf).german().open();
    german.press("Genres");
    assert!(german.text().contains("Für 2 Artists fehlt die Antwort"));
}

#[test]
fn a_list_without_artists_has_no_genres() {
    let page = open(&Shelf::default().with_artists(day(14, &[])));
    assert!(
        page.one(".notice")
            .text()
            .contains("No artists in this ranking yet")
    );
}

#[test]
fn a_search_finds_genres_and_the_artists_without_one() {
    let mut page = open(&Shelf::default().with_artists(now()));
    page.fill("Search genres", "unkn");
    let found = rows(&page);
    assert_eq!(found, ["Unknown 25 %", "Other (2) 75 %"]);
    // The rest did not match, so there is nothing more to show.
    assert!(!page.can_press("Show all"));
    page.fill("Search genres", "metal");
    assert!(page.text().contains("No genre matches"));
    page.press_in(".notice button", "Clear search");
    assert_eq!(rows(&page).len(), 3);
}

#[test]
fn a_long_list_starts_with_ten_and_adds_up() {
    let names: Vec<_> = (0..20).map(|n| format!("genre {n:02}")).collect();
    let artists = names.iter().take(12).map(|name| {
        let genres = [name.as_str()];
        artist(name, Some(&genres))
    });
    let list = ranking(Date::new(2026, 5, 14), artists.collect());
    let mut page = open(&Shelf::default().with_artists(list));
    let shown = rows(&page);
    assert_eq!(shown.len(), 11);
    let last = page.texts(".genres .item").pop().unwrap();
    assert!(last.starts_with("Other (2)"), "{last}");
    let percent = |row: &String| {
        let words: Vec<_> = row.split(' ').collect();
        let place = words.iter().position(|word| *word == "%").unwrap();
        words[place - 1].parse::<u32>().unwrap()
    };
    assert_eq!(shown.iter().map(percent).sum::<u32>(), 100);
    page.press("Show all");
    assert_eq!(rows(&page).len(), 12);
    assert!(!page.can_press("Show all"));

    // Ten fit without a rest.
    let artists = names
        .iter()
        .take(10)
        .map(|name| artist(name, Some(&[name.as_str()])));
    let list = ranking(Date::new(2026, 5, 14), artists.collect());
    let page = open(&Shelf::default().with_artists(list));
    assert_eq!(rows(&page).len(), 10);
}

#[test]
fn a_failure_can_be_tried_again() {
    let shelf = Shelf::default().with_artists(now()).with_songs(ranking(
        Date::new(2026, 5, 14),
        vec![song("Tau", &["Lina"])],
    ));
    let mut page = Stage::new(screen, &shelf).open();
    shelf.fails(SourceError::Offline);
    page.press("Genres");
    assert!(page.one(".notice").text().contains("No connection"));
    shelf.fails(None);
    page.press("Try again");
    assert_eq!(rows(&page).len(), 3);
}
