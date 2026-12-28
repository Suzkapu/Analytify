/// The same way to look at a page as in the first app. It opens `crate::app::App`.
#[allow(dead_code)]
#[path = "../../client/src/tests/page.rs"]
mod page;

mod joining;
mod league;
mod people;

use crate::{app::LOOK, server::Fault};
use analytify_ui::Palette;
use page::Node;

/// Opens a page for someone the server does not know.
fn open(path: &str) -> Node {
    people::server(vec![("Get /league", Err(Fault::SignedOut))]);
    page::open_signed_out(path)
}

#[test]
fn the_league_opens_at_once_and_says_that_it_is_invented() {
    let page = open("/");
    assert_eq!(page.one("h1").text(), "Song League");
    assert!(page.one(".week-head").text().starts_with("Freitagsrunde"));
    assert!(!page.all(".picks .item").is_empty());
    let note = page.one(".sample-note").text();
    assert!(note.contains("alles erfunden"), "{note}");
}

#[test]
fn every_address_leads_to_the_league() {
    for path in ["/league", "/settings/appearance", "/callback?code=1"] {
        assert_eq!(open(path).one("h1").text(), "Song League", "{path}");
    }
}

#[test]
fn spotify_is_only_named_to_explain_that_its_plays_do_not_count() {
    let page = open("/");
    let note = page.one(".sample-note").text();
    assert!(note.contains("Plays aus Spotify und ohne bekannten Dienst zählen nicht"));
    assert_eq!(page.text().matches("Spotify").count(), 1);
    assert_ne!(LOOK, Palette::Spotify);
}

#[test]
fn no_link_leads_to_a_page_that_only_the_first_app_has() {
    for link in open("/").all("a") {
        assert!(
            ["/", "/account"].contains(&link.get("href")),
            "{}",
            link.text()
        );
    }
}

/// The page that Dioxus makes on its own loads fonts from Google.
#[test]
fn the_page_loads_nothing_from_elsewhere() {
    let page = include_str!("../index.html");
    assert!(!page.contains("//"), "{page}");
}
