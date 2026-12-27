//! The switches for sync and automatic collection, with an invented server.

use super::world::{
    World, comes_back, look_around, minutes_pass, open_settings, place, signed_in, start,
    stays_away, visited,
};
use crate::{
    server::Fault,
    tests::office::{play, plays, ranking},
};
use analytify_core::Date;
use analytify_platform::{Store, pretend, read, remove, write};
use analytify_stage::Page;
use analytify_ui::{CompareStart, Preferences};
use std::rc::Rc;

const SYNC: &str = "Sync rankings and plays";
const COLLECT: &str = "Collect automatically";

/// Signed in, on the page with both switches.
fn switches() -> (Rc<World>, Page) {
    let world = World::new();
    signed_in();
    stays_away();
    let page = start("/settings/sync");
    world.asked();
    (world, page)
}

/// Whether it is on, and all it says.
fn switch(page: &Page, name: &str) -> (bool, String) {
    let all = page.all("button.switch-row").into_iter();
    let mut found = all.filter(|node| node.text().starts_with(name));
    let node = found.next().expect("a switch");
    (node.get("aria-checked") == "true", node.text())
}

fn press(page: &mut Page, name: &str) {
    let place = page.all("button.switch-row").into_iter();
    let place = place.map(|node| node.text()).collect::<Vec<_>>();
    let place = place.iter().position(|text| text.starts_with(name));
    page.press_nth("button.switch-row", place.expect("a switch"));
}

fn turn_on_sync(page: &mut Page) {
    press(page, SYNC);
    page.press("Turn on");
}

fn turn_on_collecting(page: &mut Page) {
    press(page, COLLECT);
    page.press("Continue to Spotify");
}

#[test]
fn nothing_goes_online_before_someone_agrees() {
    let world = World::new();
    let mut page = signed_in();
    minutes_pass(&mut page, 11);
    page.meanwhile(pretend::come_back);
    assert!(world.office.asked.borrow().is_empty());
    open_settings(&mut page, "Sync");
    assert_eq!(switch(&page, SYNC), (false, SYNC.into()));
    press(&mut page, SYNC);
    assert_eq!(page.dialog(), "Turn on sync?");
    page.escape();
    assert!(!switch(&page, SYNC).0);
    assert!(
        world
            .office
            .paths()
            .iter()
            .all(|path| path == "Get /status")
    );
    assert!(read(Store::Device, "saved").is_none());
}

#[test]
fn sync_brings_plays_here_and_sends_the_own_ones() {
    let (world, mut page) = switches();
    play(&world.office.library, 1);
    turn_on_sync(&mut page);
    assert_eq!(page.message(), "Sync is on.");
    let (on, text) = switch(&page, SYNC);
    assert!(on && text.contains("Last synced: 14 May, 12:00"), "{text}");
    // The play of today is only here so far. History shows both, and the next round sends it.
    page.press_in(".tabs a", "History");
    assert!(page.text().contains("Hafenkran") && page.text().contains("Uferlicht"));
    open_settings(&mut page, "Sync");
    page.press("Sync now");
    assert_eq!(plays(&world.office.library), 2);
}

#[test]
fn turning_sync_off_keeps_what_is_there() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    let before = plays(&world.office.library);
    world.office.paths();
    press(&mut page, SYNC);
    assert!(page.message().contains("Saved music stays."));
    assert!(!switch(&page, SYNC).0);
    minutes_pass(&mut page, 11);
    assert!(world.office.paths().is_empty());
    assert_eq!(plays(&world.office.library), before);
    // It is still off after the next start.
    drop(page);
    assert!(!switch(&start("/settings/sync"), SYNC).0);
}

#[test]
fn sync_that_cannot_start_says_why_and_stays_off() {
    let (world, mut page) = switches();
    for (fault, reason) in [
        (Fault::Offline, "cannot be reached"),
        (Fault::Denied, "refuses"),
        (Fault::Full, "no more room"),
    ] {
        world.office.faults.borrow_mut().push(fault);
        turn_on_sync(&mut page);
        assert!(page.message().contains(reason), "{}", page.message());
        assert!(!switch(&page, SYNC).0);
    }
    turn_on_sync(&mut page);
    assert!(switch(&page, SYNC).0);
}

/// The server asks who this is, and only Spotify can say so.
#[test]
fn a_spotify_that_does_not_answer_is_no_reason_to_turn_sync_on() {
    let world = World::new();
    let soon = serde_json::json!({"access_token": "access-me", "expires_in": 30.0});
    world.answers("TOKEN", Some((200, soon.to_string())));
    signed_in();
    let mut page = start("/settings/sync");
    for (status, reason) in [(400, "your permission once more"), (500, "Try again later")] {
        world.refuses("TOKEN", status);
        turn_on_sync(&mut page);
        assert!(page.message().contains(reason), "{}", page.message());
        assert!(!switch(&page, SYNC).0);
    }
    world.answers("TOKEN", None);
    turn_on_sync(&mut page);
    assert!(page.message().contains("cannot be reached"));
}

#[test]
fn a_website_without_the_server_keeps_both_switches_off() {
    let world = World::new();
    signed_in();
    world.office.refuses("", Fault::Missing);
    let page = start("/settings/sync");
    for name in [SYNC, COLLECT] {
        let (on, text) = switch(&page, name);
        assert!(!on && text.contains("does not have a server"), "{text}");
    }
    assert!(
        page.all("button.switch-row")
            .iter()
            .all(|s| s.get("disabled") == "true")
    );
}

#[test]
fn a_round_that_fails_says_why_until_the_next_one_works() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    world.office.faults.borrow_mut().push(Fault::Full);
    page.press("Sync now");
    let (on, text) = switch(&page, SYNC);
    assert!(on && text.contains("no more room"), "{text}");
    page.press("Sync now");
    assert!(switch(&page, SYNC).1.contains("Last synced"));
}

#[test]
fn data_that_another_device_deleted_does_not_come_back() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    look_around(&mut page);
    open_settings(&mut page, "Sync");
    page.press("Sync now");
    assert_eq!(plays(&world.office.library), 1);
    world.office.start_over();
    page.press("Sync now");
    assert!(page.message().contains("online data was deleted"));
    let (on, text) = switch(&page, SYNC);
    assert!(!on && text.contains("online data was deleted"), "{text}");
    assert_eq!(plays(&world.office.library), 0);
}

#[test]
fn collecting_starts_with_a_permission_of_its_own() {
    let (world, mut page) = switches();
    comes_back("code=for-the-server");
    turn_on_collecting(&mut page);
    let address = visited();
    assert!(
        address.contains("scope=user-top-read%20user-read-recently-played&"),
        "{address}"
    );
    assert_eq!(page.message(), "Collection is on.");
    assert_eq!(place(&page), "/settings/sync");
    let (on, text) = switch(&page, COLLECT);
    assert!(on && text.contains("Last collected"), "{text}");
    assert!(!switch(&page, SYNC).0);
    let asked = world.office.asked.borrow();
    let permit = asked.iter().find(|q| q.path == "/collecting").unwrap();
    assert!(permit.body.contains("refresh-me") && !permit.body.contains("access-me"));
    drop(asked);
    // The permission never stays here.
    assert_eq!(world.sent("TOKEN").len(), 1);
    press(&mut page, COLLECT);
    assert!(page.message().contains("What is there stays."));
    assert!(!switch(&page, COLLECT).0);
    assert!(world.office.collecting.borrow().is_none());
}

#[test]
fn without_the_permission_collecting_stays_off() {
    let (world, mut page) = switches();
    let mut fails = |world: &World, reason: &str| {
        turn_on_collecting(&mut page);
        assert!(page.message().contains(reason), "{}", page.message());
        assert!(!switch(&page, COLLECT).0);
        assert_eq!(place(&page), "/settings/sync");
        assert!(world.office.collecting.borrow().is_none());
    };
    comes_back("error=access_denied");
    fails(&world, "Without the permission");
    comes_back("code=invented");
    world.answers("TOKEN", None);
    fails(&world, "cannot be reached");
    world.refuses("TOKEN", 500);
    fails(&world, "Try again later");
    // An answer without a key for the server is as good as none.
    let useless = r#"{"access_token":"access-me","expires_in":3600.0}"#;
    world.answers("TOKEN", Some((200, useless.into())));
    fails(&world, "Try again later");
    world.recovers();
    // The server compares whose permission it is.
    for (fault, reason) in [
        (Fault::OtherAccount, "another Spotify account"),
        (Fault::Offline, "cannot be reached"),
    ] {
        world.office.refuses("/collecting", fault);
        fails(&world, reason);
    }
}

#[test]
fn a_device_that_cannot_send_anyone_to_spotify_says_so() {
    let (world, mut page) = switches();
    write(Store::Device, "spotify.client", "damaged").unwrap();
    turn_on_collecting(&mut page);
    assert!(page.message().contains("Without the permission"));
    remove(Store::Device, "spotify.client");
    let before = visited();
    turn_on_collecting(&mut page);
    assert_eq!(visited(), before);
    write(Store::Device, "spotify.client", super::world::CLIENT).unwrap();
    pretend::refuse_saving(true);
    turn_on_collecting(&mut page);
    assert!(page.message().contains("cannot save"), "{}", page.message());
    assert!(world.asked().is_empty());
}

#[test]
fn collecting_that_cannot_end_stays_on() {
    let (world, mut page) = switches();
    comes_back("code=for-the-server");
    turn_on_collecting(&mut page);
    world.office.faults.borrow_mut().push(Fault::Offline);
    press(&mut page, COLLECT);
    assert!(page.message().contains("cannot be reached"));
    assert!(switch(&page, COLLECT).0);
}

#[test]
fn deleting_online_data_turns_everything_off() {
    let (world, mut page) = switches();
    comes_back("code=for-the-server");
    turn_on_collecting(&mut page);
    turn_on_sync(&mut page);
    look_around(&mut page);
    open_settings(&mut page, "Sync");
    page.press("Sync now");
    assert_eq!(plays(&world.office.library), 1);
    let ask = |page: &mut Page| {
        page.press("Delete online data…");
        page.press("Delete");
    };
    world.office.faults.borrow_mut().push(Fault::Offline);
    ask(&mut page);
    assert!(page.message().contains("cannot be reached"));
    assert!(switch(&page, SYNC).0 && switch(&page, COLLECT).0);
    ask(&mut page);
    assert_eq!(page.message(), "Nothing is left online.");
    assert!(!switch(&page, SYNC).0 && !switch(&page, COLLECT).0);
    assert_eq!(plays(&world.office.library), 0);
}

/// An answer for someone who is gone must not show up for whoever comes next.
#[test]
fn an_answer_that_comes_after_signing_out_changes_nothing() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    play(&world.office.library, 1);
    pretend::hold("/marks");
    page.press("Sync now");
    assert!(switch(&page, SYNC).1.contains("Syncing…"));
    assert!(!page.can_press("Sync now"));
    open_settings(&mut page, "Account");
    page.press("Sign out");
    page.meanwhile(pretend::let_go);
    assert_eq!((&*place(&page), page.message()), ("/", String::new()));
    assert!(world.office.keys.borrow().is_empty());
    page.press("Try it with sample data");
    open_settings(&mut page, "Sync");
    assert!(switch(&page, SYNC).1.contains("not with the sample"));
}

/// Without the ID that never changes nobody could tell later whose music it was.
#[test]
fn an_account_without_a_lasting_id_cannot_sync() {
    let world = World::new();
    world.answers("GET /v1/me$", Some((200, r#"{"id":"mira"}"#.into())));
    signed_in();
    world.recovers();
    let page = start("/settings/sync");
    let (on, text) = switch(&page, SYNC);
    assert!(!on && text.contains("Try again later"), "{text}");
    assert!(world.office.asked.borrow().is_empty());
}

#[test]
fn an_open_app_asks_the_server_every_ten_minutes() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    page.press_in(".tabs a", "History");
    // The first round after the start comes a little earlier.
    minutes_pass(&mut page, 2);
    play(&world.office.library, 1);
    world.office.paths();
    minutes_pass(&mut page, 10);
    assert!(world.office.paths().is_empty());
    assert!(!page.text().contains("Uferlicht"));
    minutes_pass(&mut page, 1);
    // The open page shows what arrived without being asked.
    assert!(page.text().contains("Uferlicht"), "{}", page.text());
    assert_eq!(place(&page), "/history");
}

#[test]
fn coming_back_to_the_app_asks_the_server_unless_it_just_did() {
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    let rounds = |world: &World| {
        let paths = world.office.paths();
        paths.iter().filter(|path| *path == "Get /marks").count()
    };
    minutes_pass(&mut page, 2);
    rounds(&world);
    page.meanwhile(pretend::come_back);
    assert_eq!(rounds(&world), 0);
    minutes_pass(&mut page, 1);
    page.meanwhile(pretend::come_back);
    assert_eq!(rounds(&world), 0);
    minutes_pass(&mut page, 1);
    page.meanwhile(pretend::come_back);
    assert_eq!(rounds(&world), 1);
    page.meanwhile(pretend::come_back);
    assert_eq!(rounds(&world), 0);
}

#[test]
fn stats_compare_with_a_day_that_just_arrived() {
    let prefs = Preferences {
        compare_start: CompareStart::Previous,
        ..Default::default()
    };
    write(Store::Device, "preferences", &prefs.to_text()).unwrap();
    let (world, mut page) = switches();
    turn_on_sync(&mut page);
    page.press_in(".tabs a", "Stats");
    assert!(!page.text().contains("1 May"));
    ranking(&world.office.library, Date::new(2026, 5, 1));
    minutes_pass(&mut page, 12);
    assert!(page.text().contains("1 May"), "{}", page.text());
}

#[test]
fn the_switches_wait_until_the_server_answered() {
    let world = World::new();
    signed_in();
    pretend::hold("/status");
    let mut page = start("/settings/sync");
    let (on, text) = switch(&page, SYNC);
    assert!(!on && text.contains("Checking…"), "{text}");
    page.meanwhile(pretend::let_go);
    assert_eq!(switch(&page, SYNC), (false, SYNC.into()));
    assert_eq!(world.office.paths(), ["Get /status"]);
}

/// Two people can use the same device. What the server says about the first never counts for the
/// second.
#[test]
fn a_late_answer_about_someone_else_changes_no_switch() {
    let (world, mut page) = switches();
    comes_back("code=for-the-server");
    turn_on_collecting(&mut page);
    pretend::hold("/status");
    page.press_in(".tabs a", "Stats");
    open_settings(&mut page, "Sync");
    pretend::hold("nothing");
    open_settings(&mut page, "Account");
    page.press("Sign out");
    let other = r#"{"id":"noah","account_id":"other"}"#;
    world.answers("GET /v1/me$", Some((200, other.into())));
    page.press("Connect Spotify");
    open_settings(&mut page, "Sync");
    assert_eq!(switch(&page, COLLECT), (false, COLLECT.into()));
    page.meanwhile(pretend::let_go);
    assert_eq!(switch(&page, COLLECT), (false, COLLECT.into()));
}

/// Another window can have the saved music open, or there is no room for it.
#[test]
fn sync_without_a_place_for_music_says_so_and_sends_nothing() {
    let (world, mut page) = switches();
    write(Store::Tab, "closed", "1").unwrap();
    turn_on_sync(&mut page);
    let (on, text) = switch(&page, SYNC);
    assert!(on && text.contains("cannot save the data"), "{text}");
    let paths = world.office.paths();
    assert!(
        !paths.iter().any(|path| path.contains("/marks")),
        "{paths:?}"
    );
}
