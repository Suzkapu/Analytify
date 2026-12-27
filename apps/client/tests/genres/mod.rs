//! Genres in Stats, with simulated answers from Spotify.
use crate::support::Browser;

fn open(with_genres: bool) -> Browser {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.top_artists(with_genres);
    page.fixtures.denied.clear();
    crate::connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.click("Genres");
    page
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_spotify_account_shows_its_genres() {
    let mut page = open(true);
    let shares = "[...document.querySelectorAll('.genre .entry')].map(e => e.innerText.replace(/\\s+/g, ' ').trim()).join('|')";
    page.wait(&format!(
        "{shares} === 'Unknown 50 %|dream pop 25 %|indie 25 %'"
    ));
    page.js("document.querySelectorAll('.genre .entry')[1].click()");
    page.wait("document.querySelector('.genre-artists')?.innerText.trim() === 'Mira Vale'");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn genres_that_spotify_no_longer_sends_are_explained() {
    let mut page = open(false);
    page.wait("document.querySelector('main').innerText.includes('Genres are incomplete')");
    assert_eq!(page.js("document.querySelectorAll('.genre').length"), 0);
}
