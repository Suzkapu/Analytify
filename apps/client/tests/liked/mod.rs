//! Opening the liked songs, with simulated answers from Spotify.

use crate::support::Browser;
use serde_json::{Value, json};

fn open(count: usize, prepare: impl FnOnce(&mut Browser)) -> Browser {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.like_songs(count);
    page.fixtures.denied.clear();
    prepare(&mut page);
    // Nobody wants to wait for the real time limits here.
    page.call("Page.enable", json!({}));
    let hurry =
        "(wait=>{window.setTimeout=(work,time)=>wait(work,time/20)})(setTimeout.bind(window))";
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": hurry }),
    );
    crate::connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.click("Playlists");
    page.wait("!!document.querySelector('.liked')");
    page.js("document.querySelector('.liked').click()");
    page.wait("location.pathname==='/playlists/favourites'");
    page
}

const ARTIST_PICTURE: &str = "document.querySelector('.contents a.cover.round[href=\"https://open.spotify.com/artist/a1\"] img')?.src === 'https://i.scdn.co/image/invented'";

fn head(text: &str) -> String {
    format!("document.querySelector('.playlist-head')?.innerText.includes('{text}')")
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn many_liked_songs_open_page_by_page() {
    let mut page = open(1020, |_| {});
    page.wait("document.querySelector('main').innerText.includes('Liked 0')");
    page.click("Artists");
    page.wait("document.querySelector('.contents')?.innerText.includes('1,020 songs')");
    assert_eq!(page.js(&head("1,020 songs")), true);
    assert_eq!(page.fixtures.liked_asked.len(), 21);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_short_break_for_spotify_does_not_lose_the_liked_songs() {
    let mut page = open(220, |page| page.fixtures.busy = vec![3, 4]);
    page.click("Artists");
    page.wait("document.querySelector('.contents')?.innerText.includes('220 songs')");
    assert_eq!(
        page.js("document.querySelector('[role=alert]')"),
        Value::Null
    );
    assert_eq!(page.fixtures.liked_asked.len(), 7);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn liked_songs_show_while_the_rest_still_loads() {
    let mut page = open(220, |page| page.fixtures.stuck_at = Some(100));
    page.wait("document.querySelector('main').innerText.includes('Liked 0')");
    page.wait(&head("100 of 220 songs"));
    // A copy of half a list would look like the whole one.
    let copy = "[...document.querySelectorAll('button')].find(b=>b.innerText.includes('Save a copy')).disabled";
    assert_eq!(page.js(copy), true);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn coming_back_goes_on_where_the_liked_songs_stopped() {
    let mut page = open(220, |page| page.fixtures.stuck_at = Some(100));
    page.wait(&head("100 of 220 songs"));
    page.click("Settings");
    page.expect_page("/settings", "Settings");
    page.js("history.back()");
    // What had arrived is there again before the next answer.
    page.wait(&head("100 of 220 songs"));
    page.let_liked_go();
    page.click("Artists");
    page.wait("document.querySelector('.contents')?.innerText.includes('220 songs')");
    assert_eq!(page.fixtures.liked_asked.len(), 5);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn one_lost_connection_does_not_lose_the_liked_songs() {
    let mut page = open(220, |page| page.fixtures.dropped = vec![3]);
    page.click("Artists");
    page.wait("document.querySelector('.contents')?.innerText.includes('220 songs')");
    assert_eq!(
        page.js("document.querySelector('[role=alert]')"),
        Value::Null
    );
    assert_eq!(page.fixtures.liked_asked.len(), 6);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn an_answer_that_never_comes_does_not_load_forever() {
    let mut page = open(220, |page| page.fixtures.stuck_at = Some(100));
    page.wait(&head("100 of 220 songs"));
    page.wait("!!document.querySelector('[role=alert]')");
    page.wait("document.querySelector('main').innerText.includes('Liked 0')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn favourites_carry_a_heart_and_artists_their_picture() {
    let mut page = open(220, |_| {});
    page.wait("!!document.querySelector('.playlist-head .cover .heart svg')");
    page.wait(&head("220 songs"));
    page.click("Artists");
    page.wait(ARTIST_PICTURE);
    // Going back and forth does not cost another question.
    page.click("Albums");
    page.wait("document.querySelector('main').innerText.includes('Ufer')");
    page.click("Artists");
    page.wait(ARTIST_PICTURE);
    assert_eq!(page.fixtures.artists_asked, ["a1"]);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn artist_pictures_do_not_wait_for_the_last_song() {
    let mut page = open(220, |page| page.fixtures.stuck_at = Some(100));
    page.wait(&head("100 of 220 songs"));
    page.click("Artists");
    page.wait(ARTIST_PICTURE);
    assert_eq!(page.fixtures.artists_asked, ["a1"]);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn artist_pictures_come_one_by_one_if_groups_are_refused() {
    let mut page = open(3, |page| page.fixtures.no_artists = Some(false));
    page.click("Artists");
    page.wait(ARTIST_PICTURE);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn missing_artist_pictures_are_explained_and_can_be_asked_for_again() {
    let mut page = open(3, |page| page.fixtures.no_artists = Some(true));
    page.click("Artists");
    page.wait("document.querySelector('.picture-trouble')?.innerText.includes('No access')");
    page.fixtures.no_artists = None;
    page.click("Try again");
    page.wait(ARTIST_PICTURE);
    page.wait("!document.querySelector('.picture-trouble')");
}
