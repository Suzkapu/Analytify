//! What shows after a restart, and how little is loaded for it. The answers are simulated.

use crate::support::Browser;
use serde_json::{Value, json};

/// How many answers the browser keeps.
const KEPT: &str = "new Promise(done => {
    const open = indexedDB.open('analytify-answers');
    open.onsuccess = () => {
        const all = open.result.transaction('records').objectStore('records').count();
        all.onsuccess = () => { open.result.close(); done(all.result); };
    };
})";

/// Everyone who signs in has 220 liked songs and has just opened them.
fn open() -> Browser {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.like_songs(220);
    page.fixtures.denied.clear();
    page.call("Page.enable", json!({}));
    crate::connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.click("Playlists");
    page.wait("!!document.querySelector('.liked')");
    page.js("document.querySelector('.liked').click()");
    page.wait("location.pathname==='/playlists/favourites'");
    page.wait(&head("220 songs"));
    page.wait(SETTLED);
    assert_eq!(page.fixtures.liked_asked.len(), 5);
    page
}

pub const SETTLED: &str = "!!document.querySelector('.playlist-head') && !document.querySelector('main [role=status].note, main .notice')";

fn head(text: &str) -> String {
    format!("document.querySelector('.playlist-head')?.innerText.includes('{text}')")
}

/// Loads the whole app again, ten minutes later.
fn restart_later(page: &mut Browser) {
    let later = "{const now=Date.now.bind(Date);Date.now=()=>now()+600000}";
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": later }),
    );
    page.reload();
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_restart_loads_only_the_new_liked_songs() {
    let mut page = open();
    page.like_more(2, 220);
    restart_later(&mut page);
    page.wait(&head("222 songs"));
    page.wait("document.querySelector('main')?.innerText.includes('Newly liked 1')");
    page.wait("document.querySelector('main')?.innerText.includes('Liked 0')");
    page.wait(SETTLED);
    // One page instead of five.
    assert_eq!(page.fixtures.liked_asked.len(), 6);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_restart_without_an_answer_shows_the_last_state() {
    let mut page = open();
    page.fixtures.dropped = (6..20).collect();
    restart_later(&mut page);
    page.wait("document.querySelector('main')?.innerText.includes('Liked 0')");
    page.wait("document.querySelector('[role=alert]')?.innerText.includes('You are seeing the last loaded result')");
    assert_eq!(page.js(&head("220 songs")), true);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_playlist_with_the_same_mark_is_not_loaded_again() {
    let mut page = open();
    let mix = "document.querySelector('a.entry[href=\"/playlists/mix\"]')";
    page.click("Playlists");
    page.wait(&format!("!!{mix}"));
    page.js(&format!("{mix}.click()"));
    page.wait(&head("Invented Mix"));
    page.wait("document.querySelector('main')?.innerText.includes('Invented 0')");
    page.wait(SETTLED);
    assert_eq!(page.fixtures.content_asked, 1);
    restart_later(&mut page);
    page.wait("document.querySelector('main')?.innerText.includes('Invented 0')");
    page.click("Playlists");
    page.wait(&format!("!!{mix}"));
    page.js(&format!("{mix}.click()"));
    page.wait("document.querySelector('main')?.innerText.includes('Invented 0')");
    page.wait(SETTLED);
    assert_eq!(page.fixtures.content_asked, 1);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn signing_out_deletes_every_answer() {
    let mut page = open();
    assert!(page.js(KEPT).as_u64().unwrap() >= 3);
    page.click("Settings");
    page.expect_page("/settings", "Settings");
    page.click("Account & connections");
    page.click("Sign out");
    page.wait("location.pathname==='/' && !!document.querySelector('.login-card')");
    page.wait("localStorage.getItem('analytify.answers')==='1'");
    assert_eq!(page.js(KEPT), json!(0));
    assert_eq!(page.js("sessionStorage.length"), Value::from(0));
}
