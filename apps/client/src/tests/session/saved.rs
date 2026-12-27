//! The saved music of whoever is signed in: taking it along and deleting it.

use super::world::{World, look_around, open_settings, place, signed_in, start, stays_away};
use crate::tests::office::{play, plays};
use analytify_platform::{Store, pretend, read};
use analytify_stage::Page;
use std::rc::Rc;

/// Sync is on, so music stays on this device and on the server.
fn with_music() -> (Rc<World>, Page) {
    let world = World::new();
    signed_in();
    stays_away();
    let mut page = start("/settings/sync");
    page.press_nth("button.switch-row", 0);
    page.press("Turn on");
    look_around(&mut page);
    open_settings(&mut page, "Sync");
    page.press("Sync now");
    page.press("Privacy & data");
    (world, page)
}

fn file(name: &str) -> String {
    read(Store::Tab, name).unwrap_or_default()
}

#[test]
fn saved_music_can_be_taken_along_as_a_file_or_as_tables() {
    let (_world, mut page) = with_music();
    page.press("Export as a file");
    assert_eq!(
        page.message(),
        "“analytify-spotify-2026-05-14.json” is in your downloads."
    );
    assert!(file("analytify-spotify-2026-05-14.json").contains("Hafenkran"));
    page.press("Plays as a table");
    let plays = file("analytify-spotify-plays-2026-05-14.csv");
    assert!(
        plays.contains("Hafenkran") && plays.contains(','),
        "{plays}"
    );
    page.press("Rankings as a table");
    assert!(file("analytify-spotify-rankings-2026-05-14.csv").contains("Hafenkran"));
}

#[test]
fn deleting_saved_music_ends_sync_here_and_leaves_the_server_alone() {
    let (world, mut page) = with_music();
    world.office.paths();
    page.press("Delete saved music…");
    page.press("Delete");
    assert_eq!(page.message(), "Deleted.");
    page.press("Export as a file");
    assert!(!file("analytify-spotify-2026-05-14.json").contains("Hafenkran"));
    assert_eq!(plays(&world.office.library), 1);
    assert!(
        !world
            .office
            .paths()
            .iter()
            .any(|path| path.starts_with("Post"))
    );
    page.press("Sync & automatic collection");
    let switch = page.all("button.switch-row")[0].get("aria-checked");
    assert_eq!(switch, "false");
}

/// A round that is on its way would bring everything back.
#[test]
fn deleting_waits_until_nothing_more_arrives() {
    let (world, mut page) = with_music();
    play(&world.office.library, 1);
    page.press("Sync & automatic collection");
    pretend::hold("/marks");
    page.press("Sync now");
    page.press("Privacy & data");
    page.press("Delete saved music…");
    page.press("Delete");
    assert_ne!(page.message(), "Deleted.");
    page.meanwhile(pretend::let_go);
    assert_eq!(page.message(), "Deleted.");
    page.press("Export as a file");
    let left = file("analytify-spotify-2026-05-14.json");
    assert!(!left.contains("Uferlicht") && !left.contains("Hafenkran"));
}

#[test]
fn deleting_everything_leaves_nothing_on_the_device() {
    let (world, mut page) = with_music();
    page.press("Delete everything on this device…");
    page.press("Delete");
    assert_eq!(place(&page), "/");
    for key in ["spotify.client", "online", "saved", "answers"] {
        assert!(read(Store::Device, key).is_none(), "{key}");
    }
    assert!(read(Store::Tab, "spotify.session").is_none());
    // The key of this device is void, and what is online stays there.
    assert!(world.office.keys.borrow().is_empty());
    assert_eq!(plays(&world.office.library), 1);
}

#[test]
fn a_device_that_cannot_delete_keeps_everyone_signed_in() {
    let (_world, mut page) = with_music();
    pretend::refuse_saving(true);
    page.press("Delete everything on this device…");
    page.press("Delete");
    assert!(
        page.message().contains("did not allow it"),
        "{}",
        page.message()
    );
    assert!(read(Store::Tab, "spotify.session").is_some());
}
