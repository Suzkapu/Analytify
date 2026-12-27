//! A comparison with other people. Nobody may learn anything before everyone agreed to it.

use analytify_compare::{CompareScreen, CompareState, Member, MemberState};
use analytify_core::{Owner, Playlist, SourceError, Track};
use analytify_stage::{Page, Shelf, Stage, playlist, song};
use dioxus::prelude::*;
use std::rc::Rc;

fn songs(letters: &str) -> Vec<Rc<Track>> {
    let song = |letter: char| song(&letter.to_string(), &["Mira Vale"]);
    letters.chars().map(song).collect()
}

fn guests() -> Vec<Member> {
    let guest = |name: &str, letters| Member {
        name: name.into(),
        state: MemberState::Choosing,
        songs: songs(letters),
    };
    vec![guest("Lena", "BCD"), guest("Jonas", "BCE")]
}

fn screen() -> Element {
    let state = CompareState::provide();
    use_hook(|| state.load(guests()));
    rsx! {
        CompareScreen {}
    }
}

fn shelf() -> Shelf {
    let private = Playlist {
        owner: Owner::SharedBy("Lena".into()),
        ..playlist("Secret")
    };
    Shelf::default()
        .with(playlist("Mine"), &songs("AABC"))
        .with(playlist("More"), &songs("CD"))
        .with(playlist("Other"), &songs("Z"))
        .with(private, &songs("S"))
}

/// Opens a room without choosing anything.
fn room(shelf: &Shelf) -> Page {
    let mut page = Stage::new(screen, shelf).open();
    page.press("With others");
    page.press("Open a room");
    page
}

fn toggle(page: &mut Page, name: &str) {
    let rows = page.all("button.check-row");
    let row = rows.iter().position(|b| b.one("strong").text() == name);
    page.press_nth("button.check-row", row.expect(name));
}

/// A room in which everyone confirmed the songs of “Mine”.
fn agreed() -> Page {
    let mut page = room(&shelf());
    toggle(&mut page, "Mine");
    page.press("Confirm for the group");
    page
}

fn states(page: &Page) -> Vec<String> {
    page.texts(".members li span")
}

/// The songs the group sees. `None` as long as there is no result.
fn result(page: &Page) -> Option<String> {
    let shown = page.text().contains("Your group’s result");
    let songs = page.texts(".collection .item .entry strong").concat();
    assert!(shown || songs.is_empty());
    shown.then_some(songs)
}

#[test]
fn a_room_starts_without_any_choice() {
    let mut page = Stage::new(screen, &shelf()).open();
    page.press("With others");
    assert!(page.text().contains("Joining in the sample: Lena, Jonas."));
    page.press("Open a room");
    assert_eq!(page.texts(".members strong"), ["You", "Lena", "Jonas"]);
    assert_eq!(states(&page), ["choosing"; 3]);
    assert_eq!(result(&page), None);
    // Nobody can agree to nothing.
    assert!(!page.can_press("Confirm for the group"));
}

#[test]
fn a_list_someone_shared_with_me_never_reaches_a_group() {
    let page = room(&shelf());
    assert_eq!(
        page.texts("button.check-row strong"),
        ["Mine", "More", "Other"]
    );
}

#[test]
fn my_songs_count_once_and_can_be_taken_back() {
    let mut page = room(&shelf());
    let count = |page: &Page| page.one(".build-bar strong").text();
    toggle(&mut page, "Mine");
    assert_eq!(count(&page), "3 songs");
    toggle(&mut page, "More");
    assert_eq!(count(&page), "4 songs");
    toggle(&mut page, "Mine");
    assert_eq!(count(&page), "2 songs");
    toggle(&mut page, "More");
    assert_eq!(count(&page), "0 songs");
    assert!(!page.can_press("Confirm for the group"));
}

#[test]
fn the_result_appears_when_everyone_confirmed() {
    let mut page = room(&shelf());
    toggle(&mut page, "Mine");
    assert_eq!(result(&page), None);
    page.press("Confirm for the group");
    assert_eq!(states(&page), ["ready"; 3]);
    assert_eq!(result(&page).as_deref(), Some("BC"));
    assert!(page.text().contains("2 of your 3 songs made it in."));
}

#[test]
fn another_choice_takes_the_result_away() {
    let mut page = agreed();
    toggle(&mut page, "More");
    assert_eq!(result(&page), None);
    assert_eq!(states(&page), ["choosing"; 3]);
    page.press("Confirm for the group");
    assert!(page.text().contains("2 of your 4 songs made it in."));
}

#[test]
fn a_confirmation_can_be_withdrawn() {
    let mut page = agreed();
    page.press("Withdraw confirmation");
    assert_eq!(result(&page), None);
    page.press("Confirm for the group");
    assert_eq!(result(&page).as_deref(), Some("BC"));
}

#[test]
fn showing_all_songs_needs_a_new_yes_and_a_warning() {
    let mut page = agreed();
    let warning = "All songs also shows the group what only one person chose.";
    assert!(!page.text().contains(warning));
    page.press("All songs");
    assert!(page.text().contains(warning));
    assert_eq!(result(&page), None);
    assert_eq!(states(&page), ["choosing"; 3]);
    page.press("Confirm for the group");
    assert_eq!(result(&page).as_deref(), Some("ABCDE"));
    // Pressing the same choice again changes nothing.
    page.press("All songs");
    assert_eq!(result(&page).as_deref(), Some("ABCDE"));
}

#[test]
fn the_mode_can_be_chosen_before_the_room_opens() {
    let mut page = Stage::new(screen, &shelf()).open();
    page.press("With others");
    page.press("All songs");
    page.press("Open a room");
    toggle(&mut page, "Other");
    page.press("Confirm for the group");
    assert_eq!(result(&page).as_deref(), Some("BCDEZ"));
}

#[test]
fn a_lost_connection_pauses_everything() {
    let mut page = agreed();
    let paused = "Paused until everyone is connected again.";
    assert!(!page.text().contains(paused));
    page.press_nth(".members button", 1);
    assert_eq!(states(&page), ["choosing", "choosing", "disconnected"]);
    assert_eq!(result(&page), None);
    assert!(page.text().contains(paused));
    // Even if everyone else agrees.
    page.press("Confirm for the group");
    assert_eq!(states(&page), ["ready", "ready", "disconnected"]);
    assert_eq!(result(&page), None);

    page.press("Reconnect");
    assert!(!page.text().contains(paused));
    // The old confirmations are gone.
    assert_eq!(states(&page), ["choosing"; 3]);
    page.press("Confirm for the group");
    assert_eq!(result(&page).as_deref(), Some("BC"));
}

#[test]
fn a_group_without_a_common_song_hears_what_helps() {
    let mut page = room(&shelf());
    toggle(&mut page, "Other");
    page.press("Confirm for the group");
    assert_eq!(result(&page).as_deref(), Some(""));
    assert!(page.text().contains("No song is in everyone’s selection"));
    assert!(page.text().contains("0 of your 1 songs made it in."));
    assert!(!page.can_press("Save a copy"));
}

#[test]
fn a_copy_takes_the_result_and_nothing_else() {
    let shelf = shelf();
    let mut page = room(&shelf);
    toggle(&mut page, "Mine");
    page.press("Confirm for the group");
    page.press("Save a copy");
    page.submit("Save");
    assert_eq!(
        shelf.copies(),
        [("Our songs".into(), vec!["B".into(), "C".into()])]
    );
}

#[test]
fn ending_needs_a_yes_and_forgets_my_choice() {
    let mut page = agreed();
    page.press("End comparison");
    page.press("Cancel");
    assert_eq!(page.dialog(), "");
    assert!(result(&page).is_some());
    page.press("End comparison");
    page.press("End");
    assert_eq!(result(&page), None);
    page.press("Open a room");
    assert_eq!(page.one(".build-bar strong").text(), "0 songs");
}

#[test]
fn songs_that_cannot_be_read_are_never_confirmed() {
    let shelf = shelf();
    shelf.keeps_closed("more", SourceError::Denied);
    let mut page = room(&shelf);
    toggle(&mut page, "More");
    assert!(!page.can_press("Confirm for the group"));
    toggle(&mut page, "Mine");
    // Half a selection must not look like the whole one.
    assert!(!page.can_press("Confirm for the group"));
    toggle(&mut page, "More");
    assert!(page.can_press("Confirm for the group"));
}
