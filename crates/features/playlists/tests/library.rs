//! The list of all playlists, used like a person would.

use analytify_core::{Owner, Playlist, SourceError};
use analytify_playlists::{LibraryScreen, PlaylistsState};
use analytify_stage::{Page, Shelf, Stage, playlist};
use dioxus::prelude::*;

fn screen() -> Element {
    PlaylistsState::provide();
    rsx! {
        LibraryScreen {}
    }
}

fn shelf() -> Shelf {
    let count = |name: &str, count| Playlist {
        count,
        ..playlist(name)
    };
    let favourites = Playlist {
        favourites: true,
        ..count("Liked", Some(7))
    };
    let saved = Playlist {
        owner: Owner::Other("Nora".into()),
        ..count("Zebra", None)
    };
    let shared = Playlist {
        owner: Owner::SharedBy("Lena".into()),
        ..count("Beach", Some(9))
    };
    let all = [
        count("Night", Some(3)),
        favourites,
        saved,
        shared,
        count("Attic", Some(1)),
    ];
    let add = |shelf: Shelf, one| shelf.with(one, &[]);
    all.into_iter().fold(Shelf::default(), add)
}

fn open(shelf: &Shelf) -> Page {
    Stage::new(screen, shelf).open()
}

/// The names in their order, without the favourites, which have a place of their own.
fn names(page: &Page) -> String {
    page.texts(".collection .entry strong").join(" ")
}

const ORDER: &str = "Night Zebra Beach Attic";

/// Opens the menu that shows `now` and chooses something in it.
fn sort(page: &mut Page, now: &str, order: &str) {
    page.press_in(".library-bar button", now);
    page.press_in(".popover button.choice-row", order);
}

fn owners(page: &mut Page, now: &str, chosen: &[&str]) {
    page.press_in(".library-bar button", now);
    for owner in chosen {
        page.press_in("button.check-row", owner);
    }
    page.press("Done");
}

#[test]
fn favourites_stand_alone_and_everything_else_follows() {
    let mut page = open(&shelf());
    assert_eq!(page.one(".liked").get("href"), "/playlists/liked");
    assert!(page.one(".liked").text().ends_with("7 songs"));
    assert_eq!(names(&page), ORDER);
    assert_eq!(page.one(".library-bar small.numbers").text(), "4 playlists");
    let counts = page.texts(".collection .aside");
    assert_eq!(counts, ["3 songs", "Count unknown", "9 songs", "1 song"]);
    page.press_nth(".collection a.entry", 0);
    assert_eq!(page.address(), "/playlists/night");
}

#[test]
fn the_search_counts_what_it_finds_and_can_be_undone() {
    let mut page = open(&shelf());
    page.fill("Search playlists", "ATT");
    assert_eq!(names(&page), "Attic");
    assert_eq!(page.one(".library-bar small.numbers").text(), "1 of 4");
    page.fill("Search playlists", "nothing");
    assert_eq!(names(&page), "");
    assert!(page.text().contains("No playlist matches"));
    page.press("Show all playlists");
    assert_eq!(names(&page), ORDER);
}

#[test]
fn owners_can_be_filtered_together_and_removed_one_by_one() {
    let mut page = open(&shelf());
    owners(&mut page, "All playlists", &["Shared with me"]);
    assert_eq!(names(&page), "Beach");
    owners(&mut page, "Shared with me", &["Saved from others"]);
    assert_eq!(names(&page), "Zebra Beach");
    assert_eq!(page.all("button.chip").len(), 2);
    page.press("Remove filter: Shared with me");
    assert_eq!(names(&page), "Zebra");
    // Pressing the same entry again takes it out.
    owners(&mut page, "Saved from others", &["Saved from others"]);
    assert_eq!(names(&page), ORDER);
}

#[test]
fn another_order_can_be_undone() {
    let mut page = open(&shelf());
    sort(&mut page, "Custom", "Name A–Z");
    assert_eq!(names(&page), "Attic Beach Night Zebra");
    sort(&mut page, "A–Z", "Most songs");
    assert_eq!(names(&page), "Beach Night Attic Zebra");
    assert_eq!(page.message(), "Order changed");
    page.press("Undo");
    assert_eq!(
        (names(&page), page.message()),
        ("Attic Beach Night Zebra".into(), String::new())
    );
    // The same order again is no change, so there is nothing to undo.
    sort(&mut page, "A–Z", "Name A–Z");
    assert_eq!(page.message(), "");
}

#[test]
fn my_own_order_is_kept_and_can_be_undone() {
    let mut page = open(&shelf());
    assert!(page.all(".steps").is_empty());
    page.press_in(".library-bar button", "Custom");
    page.press("Change the order");
    // The ends of the list lead nowhere.
    assert!(!page.can_press("Night: move up"));
    assert!(!page.can_press("Attic: move down"));
    page.press("Attic: move up");
    assert_eq!(names(&page), "Night Zebra Attic Beach");
    page.press("Night: move down");
    assert_eq!(names(&page), "Zebra Night Attic Beach");
    assert_eq!(
        page.prefs().playlist_order,
        ["zebra", "night", "attic", "beach"]
    );
    page.press("Undo");
    assert_eq!(names(&page), "Night Zebra Attic Beach");
    page.press("Finish arranging");
    assert!(page.all(".steps").is_empty());
}

#[test]
fn only_the_whole_list_can_be_arranged() {
    let mut page = open(&shelf());
    page.fill("Search playlists", "a");
    page.press_in(".library-bar button", "Custom");
    assert!(!page.can_press("Change the order"));
    assert!(page.text().contains("Clear search and filters first."));
    page.escape();
    // A search while arranging must not write down half a list.
    let mut page = open(&shelf());
    page.press_in(".library-bar button", "Custom");
    page.press("Change the order");
    page.fill("Search playlists", "a");
    assert!(page.all(".steps").is_empty());
    page.fill("Search playlists", "");
    assert_eq!(page.all(".steps").len(), 4);
}

#[test]
fn an_empty_library_is_not_the_same_as_a_broken_one() {
    let page = open(&Shelf::default());
    assert!(page.text().contains("No playlists yet"));
    assert!(!page.can_press("Show all playlists"));

    let shelf = shelf();
    shelf.fails(SourceError::Failed);
    let mut page = open(&shelf);
    assert!(!page.text().contains("No playlists yet"));
    assert!(page.text().contains("Problem at Spotify"));
    assert_eq!(page.one(".library-bar small.numbers").text(), "");
    shelf.fails(None);
    page.press("Try again");
    assert_eq!(names(&page), ORDER);
}

#[test]
fn a_failed_refresh_keeps_the_list() {
    let shelf = shelf();
    let mut page = open(&shelf);
    shelf.asked();
    shelf.fails(SourceError::Offline);
    page.press("Refresh");
    assert_eq!(shelf.asked(), ["refresh", "playlists"]);
    assert_eq!(names(&page), ORDER);
    assert!(
        page.text()
            .contains("You are seeing the last loaded result.")
    );
}

#[test]
fn the_list_is_german_too() {
    let mut page = Stage::new(screen, &shelf()).german().open();
    page.fill("Playlist suchen", "att");
    assert_eq!(page.one(".library-bar small.numbers").text(), "1 von 4");
}
