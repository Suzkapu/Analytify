//! Saving a playlist as a private copy, in the sample and with simulated answers from Spotify.

use crate::support::Browser;
use serde_json::{Value, json};

const OPEN: &str = "!!document.querySelector('.dialog input')";

fn says(page: &mut Browser, text: &str) {
    page.wait(&format!(
        "document.querySelector('.dialog')?.innerText.includes({})",
        json!(text)
    ));
}

fn rename(page: &mut Browser, name: &str) {
    page.wait(OPEN);
    page.js("(e=>{e.focus();e.select()})(document.querySelector('.dialog input'))");
    page.call("Input.insertText", json!({ "text": name }));
}

fn connected() -> Browser {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    crate::connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.click("Playlists");
    page.click("Invented Mix");
    page.wait("location.pathname==='/playlists/mix'");
    page
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_file_without_details_leaves_no_empty_line() {
    let mut page = connected();
    page.wait("document.querySelector('main').innerText.includes('Invented Demo Tape')");
    page.click("Albums");
    page.wait("document.querySelector('main').innerText.includes('No album')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn going_back_finds_the_same_place_without_asking_again() {
    let mut page = connected();
    page.resize(402, 500);
    page.wait("document.querySelectorAll('main .item').length > 20");
    // The hint above the list goes away after loading. Chrome then keeps the same song in view, which
    // changes the number.
    page.wait(crate::cache::SETTLED);
    page.js("scrollTo(0, 900)");
    page.wait("scrollY === 900");
    page.js("[...document.querySelectorAll('.bottom a')].find(a=>a.innerText.includes('Playlists')).click()");
    page.wait("location.pathname==='/playlists' && scrollY < 900");
    page.js("history.back()");
    page.wait("location.pathname==='/playlists/mix' && scrollY === 900");
    // The list was asked for once, although three pages have shown it.
    assert_eq!(page.fixtures.library, 1);
    page.click("Playlists");
    // The note about loading can be over before a question about it arrives, so count the requests.
    page.click("Refresh");
    let start = std::time::Instant::now();
    while page.fixtures.library < 2 && start.elapsed().as_secs() < 8 {
        page.wait("new Promise(done => setTimeout(() => done(true), 40))");
    }
    page.wait("!document.body.innerText.includes('Refreshing')");
    assert_eq!(page.fixtures.library, 2);
}

/// The names of the new playlists and the songs that went into them.
fn arrived(page: &Browser) -> (Vec<Value>, Vec<usize>) {
    let written = page.fixtures.written.iter();
    let (new, songs): (Vec<_>, Vec<_>) = written.partition(|(to, _)| to == "me/playlists");
    assert!(songs.iter().all(|(to, _)| to == "playlists/new/items"));
    assert!(new.iter().all(|(_, body)| body["public"] == false));
    (
        new.iter().map(|(_, body)| body["name"].clone()).collect(),
        songs
            .iter()
            .map(|(_, body)| body["uris"].as_array().unwrap().len())
            .collect(),
    )
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_copy_of_the_sample_appears_among_the_playlists() {
    let mut page = Browser::open();
    page.click("Try it with sample data");
    page.click("Playlists");
    page.click("Night Drive");
    page.click("Save a copy");
    rename(&mut page, "Invented Copy");
    page.click("Save");
    says(&mut page, "42 songs saved.");
    page.click("Done");
    page.click("Playlists");
    page.click("Invented Copy");
    page.wait("document.querySelector('.playlist-head')?.innerText.includes('42 songs')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn spotify_asks_once_and_the_copy_goes_on_after_a_no_and_a_yes() {
    let mut page = connected();
    page.click("Save a copy");
    says(&mut page, "101 songs");
    says(&mut page, "1 entry stays out");
    rename(&mut page, "Invented Copy");
    page.click("Save");
    says(&mut page, "Spotify asks for your permission once");
    // No. The sign-in, the page and the name are still there.
    page.fixtures.denied = vec![1];
    page.click("Allow in Spotify");
    says(&mut page, "Spotify did not allow saving");
    page.wait("location.pathname==='/playlists/mix'");
    page.wait("document.querySelector('.dialog input').value==='Invented Copy'");
    assert!(page.fixtures.written.is_empty());
    // Yes.
    page.click("Save");
    page.click("Allow in Spotify");
    page.wait("!document.querySelector('.dialog') || !document.querySelector('.dialog').innerText.includes('did not allow')");
    page.wait(OPEN);
    page.wait("document.querySelector('.dialog input').value==='Invented Copy'");
    page.click("Save");
    says(&mut page, "101 songs saved.");
    page.wait("document.querySelector('.dialog a').href==='https://open.spotify.com/playlist/new'");
    let expected = (vec![json!("Invented Copy")], vec![100, 1]);
    assert_eq!(arrived(&page), expected);
    // Nothing about the copy stays behind.
    page.wait("!sessionStorage.getItem('analytify.copy')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_lost_answer_never_creates_a_second_playlist_without_asking() {
    let mut page = connected();
    page.click("Save a copy");
    page.click("Save");
    page.click("Allow in Spotify");
    page.wait("!document.querySelector('.dialog [role=alert]')");
    page.wait(OPEN);
    page.fixtures.lost = 1;
    page.click("Save");
    says(&mut page, "Spotify did not answer");
    assert_eq!(arrived(&page).0.len(), 1);
    page.click("Create it anyway");
    says(&mut page, "101 songs saved.");
    assert_eq!(
        arrived(&page),
        (vec![json!("Invented Mix"); 2], vec![100, 1])
    );
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_connection_lost_after_the_yes_is_not_taken_for_a_no() {
    let mut page = connected();
    page.click("Save a copy");
    page.click("Save");
    page.fixtures.token_lost = true;
    page.click("Allow in Spotify");
    says(&mut page, "No connection");
    says(&mut page, "101 songs");
    assert_eq!(
        page.js("document.querySelector('.dialog').innerText.includes('did not allow')"),
        false
    );
}
