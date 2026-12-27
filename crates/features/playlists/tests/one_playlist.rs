//! One playlist with its songs, artists, albums and analysis, used like a person would.

use analytify_core::{
    Album, Capabilities, Date, Owner, Playlist, PlaylistSong, SourceError, Track,
};
use analytify_playlists::{PlaylistScreen, PlaylistsState};
use analytify_stage::{Page, Shelf, Stage, everything, note, playlist, song};
use dioxus::prelude::*;
use std::rc::Rc;

fn screen() -> Element {
    PlaylistsState::provide();
    rsx! {
        PlaylistScreen {
            id: "night",
            oncompare: |p: Playlist| note(format!("compare {}", p.name)),
            onshare: |p: Playlist| note(format!("share {}", p.name)),
        }
    }
}

struct Entry {
    title: &'static str,
    artists: &'static [&'static str],
    album: &'static str,
    released: Option<i32>,
    seconds: u32,
    added: Option<u32>,
}

fn entry(e: Entry) -> PlaylistSong {
    let plain = song(e.title, e.artists);
    PlaylistSong {
        track: Rc::new(Track {
            seconds: e.seconds,
            explicit: e.title == "Rauch",
            album: Rc::new(Album {
                id: e.album.to_lowercase(),
                title: e.album.into(),
                released: e.released.map(|year| Date::new(year, 1, 2)),
                total: Some(12),
                url: (e.album == "Hafen").then(|| "https://example.com/hafen".into()),
                ..(*plain.album).clone()
            }),
            ..(*plain).clone()
        }),
        added: e.added.map(|day| Date::new(2026, 5, day)),
    }
}

/// Four songs by Mira and Juno. Nobody knows when “Ufer” was added.
fn songs() -> Vec<PlaylistSong> {
    let entry = |title, artists, album, released, seconds, added| {
        entry(Entry {
            title,
            artists,
            album,
            released,
            seconds,
            added,
        })
    };
    vec![
        entry("Nebel", &["Mira"], "Hafen", Some(2020), 100, Some(3)),
        entry("Ufer", &["Mira", "Juno"], "Hafen", Some(2020), 200, None),
        entry("Anker", &["Juno"], "Segel", Some(1999), 300, Some(12)),
        entry("Rauch", &["Mira"], "", None, 240, Some(9)),
    ]
}

fn night() -> Playlist {
    Playlist {
        count: Some(4),
        url: Some("https://example.com/night".into()),
        ..playlist("Night")
    }
}

fn shelf() -> Shelf {
    let liked = Playlist {
        favourites: true,
        ..playlist("Liked")
    };
    let mine = songs();
    Shelf::default()
        .with_dated(night(), mine.clone())
        .with_dated(liked, mine[..1].to_vec())
}

fn open(shelf: &Shelf) -> Page {
    Stage::new(screen, shelf).open()
}

fn titles(page: &Page) -> String {
    page.texts(".collection .entry strong").join(" ")
}

fn tab(page: &mut Page, name: &str) {
    page.press_in(".toolbar .segmented button", name);
}

/// Chooses one of the filters by the day a song was added.
fn added(page: &mut Page, kind: &str) {
    page.press_in(".toolbar .anchor button", "Added");
    page.press_in(".popover .segmented button", kind);
}

#[test]
fn songs_show_in_their_order_and_open_their_details() {
    let mut page = open(&shelf());
    assert_eq!(page.one("h1").text(), "Night");
    assert_eq!(page.one(".playlist-head small").text(), "By you · 4 songs");
    assert_eq!(titles(&page), "Nebel Ufer Anker Rauch");
    page.press_nth(".collection button.entry", 3);
    let facts = page.one(".facts").text();
    assert_eq!(
        facts,
        "Length 4:00 Released unknown Added 9 May 2026 Explicit Yes"
    );
    page.press_nth(".collection button.entry", 0);
    let facts = page.one(".facts").text();
    assert_eq!(
        facts,
        "Length 1:40 Released 2 January 2020 Added 3 May 2026 Explicit No"
    );
    page.press_nth(".collection button.entry", 0);
    assert!(page.all(".facts").is_empty());
}

#[test]
fn songs_can_be_sorted_and_searched() {
    let mut page = open(&shelf());
    for (now, order, songs) in [
        ("Playlist order", "Name", "Anker Nebel Rauch Ufer"),
        ("Name", "Recently added", "Anker Rauch Nebel Ufer"),
        ("Recently added", "Playlist order", "Nebel Ufer Anker Rauch"),
    ] {
        page.press_in(".toolbar .anchor button", now);
        page.press_in(".popover button.choice-row", order);
        assert_eq!(titles(&page), songs);
    }
    page.fill("Search songs or artists", "juno");
    assert_eq!(titles(&page), "Ufer Anker");
    page.fill("Search songs or artists", "nothing");
    assert!(page.text().contains("No matches"));
    page.press_in(".notice button", "Clear search");
    assert_eq!(titles(&page), "Nebel Ufer Anker Rauch");
}

#[test]
fn every_tab_keeps_its_own_search() {
    let mut page = open(&shelf());
    page.fill("Search songs or artists", "nebel");
    tab(&mut page, "Artists");
    assert_eq!(
        page.texts(".collection .entry"),
        ["Mira 3 songs", "Juno 2 songs"]
    );
    page.fill("Search artists", "jun");
    assert_eq!(page.texts(".collection .entry"), ["Juno 2 songs"]);
    tab(&mut page, "Songs");
    assert_eq!(titles(&page), "Nebel");
}

#[test]
fn guests_can_be_left_out() {
    let mut page = open(&shelf());
    tab(&mut page, "Artists");
    page.press_nth(".features-switch button", 0);
    assert_eq!(
        page.texts(".collection .entry"),
        ["Mira 3 songs", "Juno 1 song"]
    );
    page.press("Juno 1 song");
    assert_eq!(page.texts(".song-lines strong"), ["Anker"]);
    page.press_in(".toolbar .anchor button", "Most songs");
    page.press_in(".popover button.choice-row", "Name");
    assert_eq!(titles(&page), "Juno Mira");
    page.fill("Search artists", "x");
    assert!(page.text().contains("No matches"));
}

#[test]
fn an_album_keeps_here_and_liked_apart() {
    let mut page = open(&shelf());
    tab(&mut page, "Albums");
    assert_eq!(titles(&page), "Hafen No album Segel");
    page.press_nth(".collection button.entry", 0);
    let facts = page.one(".facts").text();
    let expected =
        "In this playlist 2 In your favourite tracks 1 On the album 12 Released 2 January 2020";
    assert_eq!(facts, expected);
    assert_eq!(page.texts(".song-lines strong"), ["Nebel", "Ufer"]);
    assert!(page.text().contains("Full album in Spotify"));
    page.press_in(".toolbar .anchor button", "Most songs");
    page.press_in(".popover button.choice-row", "Name");
    assert_eq!(titles(&page), "No album Hafen Segel");
    page.fill("Search albums or artists", "sege");
    assert_eq!(titles(&page), "Segel");
    page.fill("Search albums or artists", "x");
    assert!(page.text().contains("No matches"));
}

#[test]
fn an_unknown_number_of_liked_songs_is_not_zero() {
    let shelf = Shelf::default().with_dated(night(), songs());
    let mut page = open(&shelf);
    tab(&mut page, "Albums");
    page.press_nth(".collection button.entry", 0);
    assert!(!page.one(".facts").text().contains("favourite"));
}

#[test]
fn the_analysis_counts_and_admits_what_it_does_not_know() {
    let mut page = open(&shelf());
    tab(&mut page, "Analysis");
    let numbers = page.texts(".numbers-grid div");
    let expected = [
        "Songs 4",
        "Artists 2",
        "Albums 3",
        "Total length 14:00",
        "Explicit songs 1",
        "Average length 3:30",
    ];
    assert_eq!(numbers, expected);
    assert_eq!(page.texts(".bars")[0], "Mira 3 Juno 2");
    let records = page.texts(".records li");
    assert_eq!(records[0], "Oldest song Anker 2 January 1999");
    assert_eq!(records[3], "Longest song Anker 5:00");

    let empty = Shelf::default().with_dated(night(), songs()[3..].to_vec());
    let mut page = open(&empty);
    tab(&mut page, "Analysis");
    assert_eq!(page.texts(".records li")[0], "Oldest song unavailable");
}

#[test]
fn the_latest_songs_say_who_is_missing() {
    let mut page = open(&shelf());
    added(&mut page, "Latest");
    page.fill("How many songs?", "2");
    assert_eq!(titles(&page), "Anker Rauch");
    assert!(
        page.text()
            .contains("2 of 4 songs · 1 song without a date is left out")
    );
    // Nonsense changes nothing.
    for wrong in ["0", "-1", "", "x"] {
        page.fill("How many songs?", wrong);
        assert_eq!(titles(&page), "Anker Rauch", "{wrong}");
    }
    page.escape();
    page.press("Reset filter: Latest added: 2");
    assert_eq!(titles(&page), "Nebel Ufer Anker Rauch");
}

#[test]
fn two_days_count_in_any_order_and_include_themselves() {
    let mut page = open(&shelf());
    added(&mut page, "Date range");
    // Starts with the last three months.
    let days = ["From", "Until"].map(|day| page.field(day).get("value").to_string());
    assert_eq!(days, ["2026-02-14", "2026-05-14"]);
    page.fill("From", "2026-05-12");
    page.fill("Until", "2026-05-09");
    assert_eq!(titles(&page), "Anker Rauch");
    let chip = page.one("button.chip").text();
    assert_eq!(chip, "Added 9 May 2026 – 12 May 2026");
    page.fill("From", "no day");
    assert_eq!(titles(&page), "Anker Rauch");
    page.press_in(".popover .segmented button", "All");
    assert!(page.all("button.chip").is_empty());
}

#[test]
fn a_copy_follows_the_filter() {
    let shelf = shelf();
    let mut page = open(&shelf);
    added(&mut page, "Latest");
    page.fill("How many songs?", "1");
    page.escape();
    page.press("Save a copy");
    page.submit("Save");
    assert_eq!(shelf.copies(), [("Night".into(), vec!["Anker".into()])]);
}

#[test]
fn comparing_and_sharing_are_left_to_others() {
    let mut page = open(&shelf());
    page.press("Compare");
    page.press("Share");
    assert_eq!(page.notes(), ["compare Night", "share Night"]);
}

#[test]
fn only_what_is_mine_and_allowed_is_offered() {
    let theirs = Playlist {
        owner: Owner::Other("Nora".into()),
        ..night()
    };
    let page = open(&Shelf::default().with_dated(theirs, songs()));
    assert!(!page.can_press("Share"));
    assert!(page.can_press("Compare"));
    let little = Capabilities {
        online: false,
        analysis: false,
        copies: false,
        ..everything()
    };
    let page = open(&shelf().that_can(little));
    for button in ["Share", "Save a copy", "Analysis"] {
        assert!(!page.can_press(button), "{button}");
    }
}

#[test]
fn a_closed_playlist_explains_itself_and_leads_to_spotify() {
    let shelf = shelf();
    shelf.keeps_closed("night", SourceError::Denied);
    let page = open(&shelf);
    assert!(page.text().contains("Spotify keeps the content closed"));
    assert_eq!(
        page.one(".notice a").get("href"),
        "https://example.com/night"
    );
    assert!(page.all(".toolbar").is_empty());
    assert!(!page.can_press("Save a copy"));
}

#[test]
fn a_playlist_that_is_gone_leads_back() {
    let shelf = Shelf::default().with(playlist("Other"), &[]);
    let mut page = open(&shelf);
    assert_eq!(page.one("h1").text(), "This playlist is not here");
    page.press("Go to Playlists");
    assert_eq!(page.address(), "/playlists");
}

#[test]
fn a_lost_connection_is_not_an_empty_playlist() {
    let shelf = shelf();
    shelf.keeps_closed("night", SourceError::Offline);
    let page = open(&shelf);
    assert!(page.text().contains("No connection"));
    assert!(!page.text().contains("This playlist is empty"));
    assert!(!page.can_press("Save a copy"));

    shelf.fails(SourceError::Offline);
    let page = open(&shelf);
    assert!(page.text().contains("No connection"));
    assert!(!page.text().contains("This playlist is not here"));
}

#[test]
fn an_empty_playlist_says_so() {
    let page = open(&Shelf::default().with(playlist("Night"), &[]));
    assert!(page.text().contains("This playlist is empty"));
    assert!(!page.can_press("Save a copy"));
}

#[test]
fn a_long_list_continues_on_request_in_every_tab() {
    let artist = |n: usize| -> &'static [&'static str] {
        let name: &'static str = format!("Artist {n}").leak();
        vec![name].leak()
    };
    let many = (0..100).map(|n| {
        entry(Entry {
            title: format!("Song {n}").leak(),
            artists: artist(n),
            album: format!("Album {n}").leak(),
            released: None,
            seconds: 0,
            added: None,
        })
    });
    let mut page = open(&Shelf::default().with_dated(night(), many.collect()));
    for name in ["Songs", "Artists", "Albums"] {
        tab(&mut page, name);
        assert_eq!(page.all(".collection .item").len(), 80, "{name}");
        page.press("Show more");
        assert_eq!(page.all(".collection .item").len(), 100, "{name}");
    }
    // Songs without a length have no average.
    tab(&mut page, "Analysis");
    assert!(
        page.one(".numbers-grid")
            .text()
            .contains("Average length unavailable")
    );
}

#[test]
fn the_page_is_german_too() {
    let mut page = Stage::new(screen, &shelf()).german().open();
    page.press_in(".toolbar .anchor button", "Hinzugefügt");
    page.press("Neueste");
    page.fill("Wie viele Songs?", "2");
    assert!(page.text().contains("2 von 4 Songs"));
    page.escape();
    assert_eq!(page.one("button.chip").text(), "Zuletzt hinzugefügt: 2");
}
