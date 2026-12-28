//! Saving songs as a new private playlist, above all when something goes wrong on the way.

use analytify_core::{Obstacle, SourceError};
use analytify_platform::pretend;
use analytify_stage::{Page, Shelf, Stage, everything, playlist, song};
use analytify_ui::{CopyReturn, SaveCopy, use_load, use_ui};
use dioxus::prelude::*;

/// The songs of a playlist, and a button to come back from the question for permission.
fn screen() -> Element {
    let songs = use_load(|| (), |source, ()| source.playlist_songs("one"));
    let tracks: Vec<_> = songs
        .data
        .read()
        .iter()
        .flatten()
        .map(|s| s.track.clone())
        .collect();
    let mut back = use_ui().copy_return;
    let mut returns = move |from: &str, setback| {
        back.set(Some(CopyReturn {
            from: from.into(),
            name: "Chosen before".into(),
            setback,
        }));
    };
    rsx! {
        SaveCopy {
            name: "One, copy",
            from: "one",
            count: tracks.len(),
            songs: move |()| tracks.clone(),
        }
        button { onclick: move |_| returns("one", None), "Allowed" }
        button { onclick: move |_| returns("one", Some(SourceError::Permission)), "Refused" }
        button { onclick: move |_| returns("one", Some(SourceError::Offline)), "Broken" }
        button { onclick: move |_| returns("two", None), "Another" }
        if back.read().is_some() {
            p { class: "returning" }
        }
    }
}

fn shelf(count: usize) -> Shelf {
    let songs: Vec<_> = (0..count)
        .map(|n| song(&format!("Song {n}"), &[]))
        .collect();
    Shelf::default().with(playlist("One"), &songs)
}

fn open(shelf: &Shelf) -> Page {
    let mut page = Stage::new(screen, shelf).open();
    page.press("Save a copy");
    page
}

fn alert(page: &Page) -> String {
    let form = page.all(".dialog form div");
    let alerts = form.iter().filter(|node| node.get("role") == "alert");
    alerts.map(|node| node.text()).collect::<Vec<_>>().join("|")
}

fn submits(page: &Page) -> String {
    page.one(".dialog form .primary").text()
}

#[test]
fn a_copy_has_the_chosen_name_and_leads_to_spotify() {
    let shelf = shelf(2);
    let mut page = open(&shelf);
    assert_eq!(page.dialog(), "Save as a private playlist");
    assert_eq!(
        page.field("Name of the new playlist").get("initial_value"),
        "One, copy"
    );
    assert_eq!(
        page.texts(".dialog .note"),
        ["2 songs. Only you see the copy. The originals stay as they are."]
    );
    assert!(alert(&page).is_empty());
    page.fill("Name of the new playlist", "  Mine ");
    page.submit("Save");
    let ids = vec!["Song 0".to_string(), "Song 1".to_string()];
    assert_eq!(shelf.copies(), [("Mine".to_string(), ids)]);
    assert_eq!(page.texts(".dialog p"), ["2 songs saved."]);
    let link = page.one(".dialog a");
    assert_eq!(link.get("href"), "https://music.example/Mine");
    assert_eq!(link.text(), "Open in Spotify");
    page.press("Done");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), String::new())
    );
}

#[test]
fn nothing_can_be_saved_without_songs_a_name_or_the_permission_to_copy() {
    let page = Stage::new(screen, &shelf(0)).open();
    assert!(!page.can_press("Save a copy"));

    let mut page = open(&shelf(1));
    page.fill("Name of the new playlist", "  ");
    assert!(!page.can_press("Save"));
    page.fill("Name of the new playlist", "x");
    assert!(page.can_press("Save"));

    // The only song has to stay out.
    let page = open(&shelf(1).holds_back("Song 0", Obstacle::Podcast));
    assert!(!page.can_press("Save"));

    let mut can = everything();
    can.copies = false;
    let page = Stage::new(screen, &shelf(1).that_can(can)).open();
    assert!(!page.texts("button").contains(&"Save a copy".to_string()));
}

#[test]
fn songs_that_stay_out_are_named_with_the_reason() {
    let some = shelf(4)
        .holds_back("Song 0", Obstacle::LocalFile)
        .holds_back("Song 1", Obstacle::Podcast)
        .holds_back("Song 3", Obstacle::Unidentified);
    let page = open(&some);
    assert_eq!(page.texts("summary"), ["3 entries stay out"]);
    let reasons = [
        "Song 0 · local file",
        "Song 1 · Podcast",
        "Song 3 · not recognised",
    ];
    assert_eq!(page.texts("details li"), reasons);
    assert!(page.one(".dialog .note").text().starts_with("1 song."));

    let hold = |shelf: Shelf, n| shelf.holds_back(&format!("Song {n}"), Obstacle::Podcast);
    let page = open(&(0..20).fold(shelf(21), hold));
    assert_eq!(page.all("details li").len(), 20);
    let page = open(&(0..22).fold(shelf(23), hold));
    assert_eq!(page.all("details li").len(), 21);
    assert_eq!(page.texts("details li")[20], "+ 2");
    assert!(open(&shelf(1)).all("details").is_empty());
}

#[test]
fn without_a_connection_nothing_starts() {
    let shelf = shelf(1);
    let mut page = open(&shelf);
    pretend::lose_connection(true);
    page.submit("Save");
    assert!(alert(&page).starts_with("No connection"));
    assert!(shelf.copies().is_empty());
    pretend::lose_connection(false);
    page.submit("Try again");
    assert_eq!(shelf.copies().len(), 1);
}

#[test]
fn an_interrupted_copy_goes_on_where_it_stopped() {
    let shelf = shelf(1150);
    let mut page = open(&shelf);
    shelf.is_slow(true);
    page.submit("Save");
    let progress = |page: &Page| page.texts(".dialog p")[0].clone();
    // Spotify creates the playlist, then takes the first songs.
    assert_eq!(progress(&page), "0 of 1,150 songs saved…");
    shelf.lets_through();
    page.settle();
    assert_eq!(progress(&page), "0 of 1,150 songs saved…");
    shelf.lets_through();
    page.settle();
    assert_eq!(progress(&page), "100 of 1,150 songs saved…");
    // The first answer is on its way, the second question fails.
    shelf.fails(SourceError::Failed);
    shelf.is_slow(false);
    page.settle();
    let problem = alert(&page);
    assert!(problem.starts_with("Problem at Spotify"), "{problem}");
    assert!(problem.ends_with("Only songs are missing."), "{problem}");
    // The playlist has its name by now.
    let name = page.field("Name of the new playlist");
    assert_eq!(name.get("readonly"), "true");
    assert_eq!(shelf.copies()[0].1.len(), 200);
    shelf.fails(None);
    page.submit("Continue");
    let copies = shelf.copies();
    assert_eq!((copies.len(), copies[0].1.len()), (1, 1150));
    assert_eq!(copies[0].1[200], "Song 200");
    assert_eq!(page.texts(".dialog p"), ["1,150 songs saved."]);
}

#[test]
fn closing_stops_the_copy_and_says_so() {
    let shelf = shelf(1);
    shelf.is_slow(true);
    let mut page = Stage::new(screen, &shelf).german().open();
    shelf.is_slow(false);
    page.settle();
    page.press("Kopie speichern");
    shelf.is_slow(true);
    page.submit("Speichern");
    assert_eq!(page.texts(".dialog p")[0], "0 von 1 Song gespeichert …");
    page.press("Schließen");
    assert_eq!(page.dialog(), "");
    assert!(page.message().starts_with("Angehalten."));

    // Closing before that is nobody's business.
    let mut page = open(&self::shelf(1));
    page.press("Close");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), String::new())
    );
}

#[test]
fn every_refusal_says_what_to_do_next() {
    let refused = |error| {
        let shelf = shelf(1);
        let mut page = open(&shelf);
        shelf.fails(error);
        page.submit("Save");
        assert_eq!(
            page.field("Name of the new playlist").get("readonly"),
            "false"
        );
        let words = alert(&page);
        (words, submits(&page), shelf, page)
    };
    // Nobody knows whether the playlist exists now.
    let (words, button, shelf, mut page) = refused(SourceError::Offline);
    assert!(words.starts_with("Spotify did not answer"), "{words}");
    assert_eq!(button, "Create it anyway");
    shelf.fails(None);
    page.submit("Create it anyway");
    assert_eq!(shelf.copies().len(), 1);

    let (words, button, ..) = refused(SourceError::Denied);
    assert!(
        words.starts_with("Spotify refused Check the name"),
        "{words}"
    );
    assert_eq!(button, "Try again");
    assert!(!words.contains("Only songs are missing"));

    let (words, button, ..) = refused(SourceError::Busy);
    assert!(words.starts_with("Too many requests"), "{words}");
    assert_eq!(button, "Try again");

    let (words, button, shelf, mut page) = refused(SourceError::Permission);
    assert!(
        words.starts_with("Spotify asks for your permission once"),
        "{words}"
    );
    assert_eq!(button, "Allow in Spotify");
    page.fill("Name of the new playlist", "Changed");
    page.submit("Allow in Spotify");
    assert_eq!(page.notes(), ["allow one Changed"]);
    assert!(shelf.copies().is_empty());
}

#[test]
fn the_way_back_from_spotify_opens_the_copy_again() {
    let mut page = Stage::new(screen, &shelf(1)).open();
    page.press("Another");
    assert_eq!(
        (page.dialog(), page.all(".returning").len()),
        (String::new(), 1)
    );
    let opened = |button: &str| {
        let mut page = Stage::new(screen, &shelf(1)).open();
        page.press(button);
        assert_eq!(page.dialog(), "Save as a private playlist");
        let name = page.field("Name of the new playlist");
        assert_eq!(name.get("initial_value"), "Chosen before");
        assert!(page.all(".returning").is_empty());
        assert_eq!(submits(&page), "Save");
        let refused = page.all(".dialog form p");
        let refused = refused.iter().filter(|p| p.get("role") == "alert");
        let refused: Vec<_> = refused.map(|p| p.text()).collect();
        (alert(&page), refused.concat())
    };
    assert_eq!(opened("Allowed"), (String::new(), String::new()));
    let (problem, refused) = opened("Refused");
    assert!(problem.is_empty());
    assert!(
        refused.starts_with("Spotify did not allow saving."),
        "{refused}"
    );
    let (problem, refused) = opened("Broken");
    assert!(problem.starts_with("No connection"), "{problem}");
    assert!(refused.is_empty());

    // The songs are not there yet, so it waits for them.
    let shelf = shelf(1);
    shelf.is_slow(true);
    let mut page = Stage::new(screen, &shelf).open();
    page.press("Allowed");
    assert_eq!(page.dialog(), "");
    shelf.is_slow(false);
    page.settle();
    assert_eq!(page.dialog(), "Save as a private playlist");
}
