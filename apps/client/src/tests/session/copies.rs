//! Saving a copy when Spotify first has to allow it. Whatever the answer is, the copy is open again
//! afterwards and nobody is signed out.

use super::world::{World, comes_back, place, signed_in, start, stays_away, token, visited};
use analytify_platform::{Store, read, write};
use analytify_stage::Page;
use std::rc::Rc;

const MAY_SAVE: &str = "user-top-read playlist-modify-private";

/// Someone chose a name for the copy and heard that Spotify has to be asked first.
fn asked_to_allow() -> (Rc<World>, Page) {
    let world = World::new();
    signed_in();
    stays_away();
    let mut page = start("/playlists/mix");
    page.press("Save a copy");
    page.fill("Name of the new playlist", "For the train");
    page.submit("Save");
    assert!(page.text().contains("asks for your permission once"));
    world.asked();
    (world, page)
}

fn name(page: &Page) -> String {
    let field = page.field("Name of the new playlist");
    field.get("initial_value").to_string()
}

/// The same copy is open on the same page, and the person is still signed in.
fn is_open_again(page: &Page) {
    assert_eq!(place(page), "/playlists/mix");
    assert_eq!(name(page), "For the train");
    assert!(page.text().contains("Regenbogen"));
}

#[test]
fn after_a_yes_the_copy_is_saved_under_the_chosen_name() {
    let (world, mut page) = asked_to_allow();
    world.answers("TOKEN", token(MAY_SAVE));
    comes_back("code=invented");
    page.submit("Allow in Spotify");
    assert!(visited().contains("playlist-modify-private"));
    is_open_again(&page);
    assert!(!page.text().contains("did not allow"));
    page.submit("Save");
    assert!(page.text().contains("2 songs saved."), "{}", page.text());
    let [made] = world.sent("POST /v1/me/playlists").try_into().unwrap();
    assert!(made.contains("For the train") && made.contains(r#""public":false"#));
    let [songs] = world.sent("POST /v1/playlists/copy").try_into().unwrap();
    assert!(songs.contains("spotify:track:s1") && songs.contains("spotify:track:s2"));
    page.press("Done");
    assert_eq!(page.dialog(), "");
}

#[test]
fn after_a_no_the_copy_says_so_and_saves_nothing() {
    let (world, mut page) = asked_to_allow();
    comes_back("error=access_denied");
    page.submit("Allow in Spotify");
    is_open_again(&page);
    assert!(page.text().contains("did not allow saving"));
    assert!(world.sent("POST").is_empty());
}

#[test]
fn a_lost_connection_is_not_called_a_no() {
    let (world, mut page) = asked_to_allow();
    world.answers("TOKEN", None);
    comes_back("code=invented");
    page.submit("Allow in Spotify");
    is_open_again(&page);
    assert!(!page.text().contains("did not allow saving"));
    assert!(page.text().contains("connection"), "{}", page.text());
}

/// Without a place for the way back nobody is sent away, and the copy stays as it is.
#[test]
fn a_damaged_client_id_leaves_the_copy_open() {
    let (_world, mut page) = asked_to_allow();
    write(Store::Device, "spotify.client", "damaged").unwrap();
    page.submit("Allow in Spotify");
    is_open_again(&page);
    assert!(page.text().contains("did not allow saving"));
    assert!(read(Store::Tab, "copy").is_none());
}

#[test]
fn without_a_client_id_nothing_happens() {
    let (_world, mut page) = asked_to_allow();
    let before = visited();
    analytify_platform::remove(Store::Device, "spotify.client");
    page.submit("Allow in Spotify");
    assert_eq!(visited(), before);
    assert!(read(Store::Tab, "copy").is_none());
    assert_eq!(page.dialog(), "Save as a private playlist");
}

/// On the website the whole page starts again after Spotify.
#[test]
fn the_website_finds_the_copy_again_with_its_filter() {
    let (world, mut page) = asked_to_allow();
    page.submit("Allow in Spotify");
    drop(page);
    world.answers("TOKEN", token(MAY_SAVE));
    comes_back("code=invented");
    let mut page = start("/callback");
    is_open_again(&page);
    page.submit("Save");
    assert!(page.text().contains("2 songs saved."));
    // It is only brought back once.
    assert_eq!(start("/playlists/mix").dialog(), "");
}

/// Whoever signs in anew does not get a copy that someone left open before.
#[test]
fn an_old_copy_does_not_come_back_with_a_new_sign_in() {
    let (world, mut page) = asked_to_allow();
    page.submit("Allow in Spotify");
    drop(page);
    assert!(read(Store::Tab, "copy").is_some());
    world.recovers();
    let page = signed_in();
    assert_eq!(page.dialog(), "");
    assert_eq!(start("/playlists/mix").dialog(), "");
}
