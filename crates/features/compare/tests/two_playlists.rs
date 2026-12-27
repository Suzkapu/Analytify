//! Comparing two playlists of my own, used like a person would.

use analytify_compare::{CompareScreen, CompareState};
use analytify_core::{Capabilities, Owner, Playlist, SourceError, Track};
use analytify_stage::{Page, Shelf, Stage, everything, playlist, song};
use dioxus::prelude::*;
use std::rc::Rc;

fn screen() -> Element {
    CompareState::provide();
    rsx! {
        CompareScreen {}
    }
}

/// One song for each letter.
fn songs(letters: &str) -> Vec<Rc<Track>> {
    let song = |letter: char| song(&letter.to_string(), &["Mira Vale"]);
    letters.chars().map(song).collect()
}

/// Morning and Evening share B and C. Nothing is shared with Quiet.
fn shelf() -> Shelf {
    Shelf::default()
        .with(playlist("Morning"), &songs("ABBC"))
        .with(playlist("Evening"), &songs("CBD"))
        .with(playlist("Quiet"), &songs("XY"))
}

fn open(shelf: &Shelf) -> Page {
    Stage::new(screen, shelf).open()
}

fn pick(page: &mut Page, side: usize, name: &str) {
    page.press_nth(".sources button", side);
    let entries = page.all(".pick-list button");
    let entry = entries.iter().position(|b| b.one("strong").text() == name);
    page.press_nth(".pick-list button", entry.expect(name));
}

fn compare(shelf: &Shelf, first: &str, second: &str) -> Page {
    let mut page = open(shelf);
    pick(&mut page, 0, first);
    pick(&mut page, 1, second);
    page
}

/// Heading and songs of the result.
fn result(page: &Page) -> (String, String) {
    let songs = page.texts(".collection .item strong").concat();
    (page.one(".line h2").text(), songs)
}

fn shows(heading: &str, songs: &str) -> (String, String) {
    (heading.into(), songs.into())
}

/// Presses one of the four choices below the circles.
fn region(page: &mut Page, index: usize) {
    page.press_nth(".regions button", index);
}

#[test]
fn nothing_is_compared_before_both_playlists_are_chosen() {
    let mut page = open(&shelf());
    let sources = page.texts(".sources button");
    assert_eq!(
        sources,
        ["Choose the first playlist", "Choose the second playlist"]
    );
    assert_eq!(
        page.texts(".notice strong"),
        ["What do two playlists have in common?"]
    );
    // Closing the list chooses nothing.
    page.press_nth(".sources button", 0);
    page.escape();
    assert_eq!(page.dialog(), "");
    assert_eq!(page.texts(".sources button"), sources);
    pick(&mut page, 0, "Morning");
    assert_eq!(page.texts(".sources button")[0], "Morning By you");
    assert!(page.all(".venn").is_empty());
    pick(&mut page, 1, "Evening");
    assert_eq!(page.dialog(), "");
    assert_eq!(result(&page), shows("In both · 2 songs", "BC"));
}

#[test]
fn every_part_of_the_circles_shows_its_own_songs() {
    let mut page = compare(&shelf(), "Morning", "Evening");
    let counts = [
        "Only in Morning 1",
        "In both 2",
        "Only in Evening 1",
        "All songs 4",
    ];
    assert_eq!(page.texts(".regions button"), counts);
    let expected = [
        ("Only in Morning · 1 song", "A"),
        ("In both · 2 songs", "BC"),
        ("Only in Evening · 1 song", "D"),
        ("All songs · 4 songs", "ABCD"),
    ];
    for (index, (heading, songs)) in expected.into_iter().enumerate() {
        region(&mut page, index);
        assert_eq!(result(&page), shows(heading, songs));
        let pressed = |b: &&analytify_stage::Node| b.get("aria-pressed") == "true";
        let on: Vec<_> = page.all(".regions button");
        assert_eq!(on.iter().filter(|b| pressed(b)).count(), 1);
        assert!(pressed(&on[index]));
        // Drawn in the order first, second, both.
        let lit = [
            [true, false, false],
            [false, false, true],
            [false, true, false],
            [true; 3],
        ];
        let parts = page.all(".venn path");
        let drawn: Vec<_> = parts.iter().map(|p| p.get("class") == "part on").collect();
        assert_eq!(drawn, lit[index]);
    }
    // The drawing itself can be pressed as well: first, second, both.
    for (part, songs) in [(0, "A"), (1, "D"), (2, "BC")] {
        page.press_nth(".venn path", part);
        assert_eq!(result(&page).1, songs);
    }
}

#[test]
fn every_song_says_which_playlist_it_comes_from() {
    let mut page = compare(&shelf(), "Morning", "Evening");
    region(&mut page, 3);
    let sources = page.texts(".song-sources");
    assert_eq!(
        sources,
        ["Morning", "Morning Evening", "Morning Evening", "Evening"]
    );
}

#[test]
fn an_empty_part_leads_to_all_songs() {
    let mut page = compare(&shelf(), "Morning", "Quiet");
    assert_eq!(result(&page), shows("In both · 0 songs", ""));
    assert!(page.text().contains("There are no songs here"));
    assert!(!page.can_press("Save a copy"));
    page.press_in(".notice button", "All songs");
    assert_eq!(result(&page), shows("All songs · 5 songs", "ABCXY"));
    assert!(!page.text().contains("There are no songs here"));
}

#[test]
fn a_playlist_is_never_compared_with_itself() {
    let mut page = open(&shelf());
    pick(&mut page, 0, "Morning");
    page.press_nth(".sources button", 1);
    assert_eq!(page.texts(".pick-list strong"), ["Evening", "Quiet"]);
    // The side itself may keep what it has.
    page.escape();
    page.press_nth(".sources button", 0);
    assert_eq!(
        page.texts(".pick-list strong"),
        ["Morning", "Evening", "Quiet"]
    );
}

#[test]
fn a_selection_by_hand_only_counts_once_it_is_applied() {
    let mut page = compare(&shelf(), "Morning", "Evening");
    page.press("Build manually");
    // It starts with what was shown.
    assert_eq!(page.one(".build-bar strong").text(), "2 songs selected");
    page.press_nth("button.check-row", 0);
    page.press_nth("button.check-row", 1);
    let ticks: Vec<_> = page.all("button.check-row");
    let ticks: Vec<_> = ticks.iter().map(|b| b.get("aria-pressed")).collect();
    assert_eq!(ticks, ["true", "false", "true", "false"]);
    page.press("Cancel");
    assert_eq!(result(&page), shows("In both · 2 songs", "BC"));

    page.press("Build manually");
    page.press_nth("button.check-row", 0);
    page.press_nth("button.check-row", 1);
    page.press("Apply");
    assert_eq!(result(&page), shows("Your selection · 2 songs", "AC"));
    let pressed = page.all(".regions button");
    assert!(pressed.iter().all(|b| b.get("aria-pressed") == "false"));
    // A part of the circles replaces the selection.
    region(&mut page, 1);
    assert_eq!(result(&page), shows("In both · 2 songs", "BC"));
}

#[test]
fn a_filter_while_selecting_keeps_what_is_out_of_sight() {
    let mut page = compare(&shelf(), "Morning", "Evening");
    page.press("Build manually");
    page.press("Only in Morning");
    assert_eq!(page.all("button.check-row").len(), 1);
    page.press_nth("button.check-row", 0);
    page.press("Apply");
    assert_eq!(result(&page), shows("Your selection · 3 songs", "ABC"));
}

#[test]
fn another_playlist_discards_the_selection_and_says_so() {
    let mut page = compare(&shelf(), "Morning", "Evening");
    region(&mut page, 0);
    pick(&mut page, 1, "Quiet");
    // Nothing was selected by hand, so there is nothing to say.
    assert_eq!(page.message(), "");
    assert_eq!(result(&page).0, "In both · 0 songs");
    region(&mut page, 3);
    page.press("Build manually");
    page.press("Apply");
    pick(&mut page, 1, "Evening");
    assert_eq!(
        page.message(),
        "Your own selection no longer fits and was discarded."
    );
    assert_eq!(result(&page), shows("In both · 2 songs", "BC"));
    // A selection that is still being made is lost as well.
    page.press("Build manually");
    pick(&mut page, 0, "Quiet");
    assert!(page.all(".build-bar").is_empty());
}

#[test]
fn a_copy_contains_exactly_what_is_shown() {
    let shelf = shelf();
    let mut page = compare(&shelf, "Morning", "Evening");
    region(&mut page, 2);
    page.press("Save a copy");
    assert_eq!(
        page.field("Name of the new playlist").get("initial_value"),
        "Morning + Evening"
    );
    page.submit("Save");
    assert_eq!(
        shelf.copies(),
        [("Morning + Evening".into(), vec!["D".into()])]
    );
}

#[test]
fn a_locked_playlist_shows_the_reason_and_no_result() {
    let shelf = shelf();
    shelf.keeps_closed("evening", SourceError::Denied);
    let page = compare(&shelf, "Morning", "Evening");
    assert!(page.all(".venn").is_empty());
    assert!(!page.text().contains("There are no songs here"));
    assert!(page.all("*").iter().any(|n| n.get("role") == "alert"));
}

#[test]
fn a_lost_connection_is_not_an_empty_result() {
    let shelf = shelf();
    let mut page = open(&shelf);
    pick(&mut page, 0, "Morning");
    shelf.fails(SourceError::Offline);
    page.press_nth(".sources button", 1);
    assert!(page.all(".pick-list button").is_empty());
    assert!(!page.text().contains("No playlist matches"));
    shelf.fails(None);
    page.press("Try again");
    page.press_nth(".pick-list button", 0);
    assert_eq!(result(&page).1, "BC");
}

#[test]
fn nothing_is_claimed_while_songs_are_loading() {
    let shelf = shelf();
    let mut page = open(&shelf);
    pick(&mut page, 0, "Morning");
    page.press_nth(".sources button", 1);
    shelf.is_slow(true);
    page.press_nth(".pick-list button", 0);
    assert!(page.all(".venn").is_empty());
    assert!(!page.text().contains("There are no songs here"));
    shelf.is_slow(false);
    page.settle();
    assert_eq!(result(&page).1, "BC");
}

#[test]
fn a_long_result_continues_on_request() {
    let many: Vec<_> = (0..200)
        .map(|n| song(&format!("s{n}"), &["Juno"]))
        .collect();
    let shelf = Shelf::default()
        .with(playlist("Long"), &many)
        .with(playlist("Longer"), &many);
    let mut page = compare(&shelf, "Long", "Longer");
    assert_eq!(page.one(".line h2").text(), "In both · 200 songs");
    for shown in [80, 160, 200] {
        assert_eq!(page.all(".collection .item").len(), shown);
        if shown < 200 {
            page.press("Show more");
        }
    }
    // Another part starts at the top again, and so does the list for selecting.
    region(&mut page, 3);
    assert_eq!(page.all(".collection .item").len(), 80);
    page.press("Show more");
    page.press("Build manually");
    assert_eq!(page.all("button.check-row").len(), 80);
    page.press("Show more");
    assert_eq!(page.all("button.check-row").len(), 160);
}

#[test]
fn a_playlist_is_found_by_name_or_link() {
    let mine = Playlist {
        count: Some(1),
        ..playlist("Ab1")
    };
    let shelf = Shelf::default()
        .with(mine, &songs("A"))
        .with(playlist("Zebra"), &[]);
    let mut page = open(&shelf);
    page.press_nth(".sources button", 0);
    let found = |page: &mut Page, text: &str| {
        page.fill("Name or Spotify link", text);
        (
            page.texts(".pick-list strong").join(" "),
            page.texts(".dialog .notice").concat(),
        )
    };
    assert_eq!(
        page.texts(".pick-list small"),
        ["By you · 1 song", "By you"]
    );
    assert_eq!(found(&mut page, "zeb"), ("Zebra".into(), String::new()));
    let link = "https://open.spotify.com/playlist/";
    assert_eq!(found(&mut page, &format!("{link}ab1?si=x")).0, "Ab1");
    let (names, problem) = found(&mut page, "nothing like it");
    assert_eq!(
        (names.as_str(), problem.as_str()),
        ("", "No playlist matches")
    );
    let (names, problem) = found(&mut page, &format!("{link}gone"));
    assert!(names.is_empty() && problem.starts_with("This playlist is not available"));
    let (names, problem) = found(&mut page, "https://example.com/playlist/ab1");
    assert!(names.is_empty() && problem.starts_with("This is not a playlist link"));
}

fn started() -> Element {
    let state = CompareState::provide();
    use_hook(|| state.start_with(playlist("Evening")));
    rsx! {
        CompareScreen {}
    }
}

#[test]
fn a_comparison_can_start_with_a_playlist() {
    let mut page = Stage::new(started, &shelf()).open();
    assert!(page.texts(".sources button")[0].starts_with("Evening"));
    pick(&mut page, 1, "Morning");
    assert_eq!(result(&page).1, "CB");
}

#[test]
fn without_a_server_there_is_nobody_to_compare_with() {
    let alone = Capabilities {
        online: false,
        ..everything()
    };
    let page = open(&shelf().that_can(alone));
    assert!(!page.can_press("With others"));
    assert!(open(&shelf()).can_press("With others"));
}

#[test]
fn a_playlist_of_someone_else_names_its_owner_in_german_too() {
    let theirs = Playlist {
        owner: Owner::Other("Nora".into()),
        ..playlist("Theirs")
    };
    let shelf = Shelf::default().with(theirs, &songs("A"));
    let mut page = Stage::new(screen, &shelf).german().open();
    page.press("Erste Playlist wählen");
    assert_eq!(page.dialog(), "Playlist wählen");
    assert_eq!(page.texts(".pick-list small"), ["Von Nora"]);
}
