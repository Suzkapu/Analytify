//! Friends and requests, used like a person would. Being friends must never share anything.

use analytify_core::Period;
use analytify_social::{
    Direction, FriendsScreen, Item, Person, Share, SharingScreen, Social, SocialState, Status,
};
use analytify_stage::{Page, Shelf, Stage, note};
use dioxus::prelude::*;

fn person(name: &str) -> Person {
    Person {
        id: name.to_lowercase(),
        name: name.into(),
    }
}

fn share(id: u32, name: &str, direction: Direction) -> Share {
    Share {
        id,
        person: person(name),
        item: Item::Stats(Period::FourWeeks),
        direction,
        status: Status::Active,
        until: None,
        ranking: Vec::new(),
    }
}

fn everyone() -> Social {
    Social {
        friends: ["Jonas", "Lena"].map(person).to_vec(),
        incoming: ["Mika", "Nora"].map(person).to_vec(),
        sent: vec![person("Frida")],
        blocked: Vec::new(),
        shares: vec![
            share(1, "Lena", Direction::Mine),
            share(2, "Lena", Direction::Theirs),
            share(3, "Jonas", Direction::Mine),
        ],
    }
}

/// Writes down who has access after every change, so that a test sees more than the screen says.
fn with(social: fn() -> Social) -> Element {
    let state = SocialState::provide();
    use_hook(|| state.load(social()));
    use_effect(move || {
        let social = state.social.read();
        let with: Vec<_> = social
            .shares
            .iter()
            .map(|s| s.person.name.clone())
            .collect();
        note(format!("shares {}", with.join(" ")));
    });
    rsx! {
        FriendsScreen {
            invite_link: "https://example.com",
            onreport: |(name, text): (String, String)| note(format!("report {name}: {text}")),
        }
    }
}

fn screen() -> Element {
    with(everyone)
}

fn open() -> Page {
    let page = Stage::new(screen, &Shelf::default()).open();
    assert_eq!(page.notes(), ["shares Lena Lena Jonas"]);
    page
}

fn friends(page: &Page) -> Vec<String> {
    page.texts(".people .entry")
}

const JONAS: &str = "Jonas 1 share";
const LENA: &str = "Lena 2 shares";

/// Opens someone's row and presses one of the buttons in it.
fn ask(page: &mut Page, friend: &str, action: &str) {
    page.press(friend);
    page.press_in(".expanded button", action);
}

#[test]
fn accepting_a_request_makes_a_friend_and_shares_nothing() {
    let mut page = open();
    assert_eq!(page.texts(".requests h2"), ["Pending requests 2"]);
    page.press_nth(".reply button", 0);
    assert_eq!(friends(&page), [JONAS, LENA, "Mika Nothing shared"]);
    assert_eq!(page.texts(".requests h2"), ["Pending request 1"]);
    assert!(
        page.notes()
            .iter()
            .all(|note| note == "shares Lena Lena Jonas")
    );
}

#[test]
fn declining_a_request_leaves_no_trace() {
    let mut page = open();
    page.press_nth(".reply button", 1);
    assert_eq!(friends(&page), [JONAS, LENA]);
    assert_eq!(page.texts(".request strong"), ["Nora"]);
    // The invitation I sent still waits when nobody waits for me any more.
    page.press_nth(".reply button", 1);
    assert!(page.all(".request").is_empty());
    assert_eq!(page.texts(".sent strong"), ["Frida"]);
}

#[test]
fn a_sent_invitation_can_be_withdrawn() {
    let mut page = open();
    assert_eq!(page.texts(".sent strong"), ["Frida"]);
    page.press("Withdraw");
    assert!(page.all(".sent").is_empty());
    assert_eq!(friends(&page), [JONAS, LENA]);
}

#[test]
fn blocking_ends_every_access_but_only_after_a_yes() {
    let mut page = open();
    ask(&mut page, LENA, "Block…");
    assert_eq!(page.dialog(), "Block Lena?");
    page.press("Cancel");
    assert_eq!(friends(&page), [JONAS, LENA]);
    assert!(page.notes().is_empty());

    page.press_in(".expanded button", "Block…");
    page.press_in(".dialog button", "Block");
    assert_eq!(friends(&page), [JONAS]);
    assert_eq!(page.notes(), ["shares Jonas"]);
    assert_eq!(page.texts("details summary").last().unwrap(), "Blocked (1)");
}

#[test]
fn someone_can_be_blocked_instead_of_answered() {
    let mut page = open();
    page.press_nth(".request button.quiet", 0);
    assert_eq!(page.dialog(), "Block Mika?");
    page.press_in(".dialog button", "Block");
    assert_eq!(page.texts(".request strong"), ["Nora"]);
    assert_eq!(friends(&page), [JONAS, LENA]);
}

#[test]
fn unblocking_brings_neither_friendship_nor_access_back() {
    let mut page = open();
    ask(&mut page, LENA, "Block…");
    page.press_in(".dialog button", "Block");
    page.press("Unblock…");
    assert_eq!(page.dialog(), "Unblock Lena?");
    page.press_in(".dialog button", "Unblock");
    assert!(!page.text().contains("Blocked"));
    assert_eq!(friends(&page), [JONAS]);
    assert_eq!(page.notes().last().unwrap(), "shares Jonas");
}

#[test]
fn removing_a_friend_ends_the_shares_unless_someone_keeps_them() {
    let mut page = open();
    ask(&mut page, LENA, "Remove…");
    assert_eq!(page.dialog(), "Remove Lena?");
    assert!(
        page.one(".dialog")
            .text()
            .contains("Still between you: 2 shares")
    );
    page.press_in(".dialog button", "Remove");
    assert_eq!(
        (page.dialog().as_str(), friends(&page)),
        ("", vec![JONAS.into()])
    );
    assert_eq!(page.notes(), ["shares Jonas"]);

    let mut page = open();
    ask(&mut page, LENA, "Remove…");
    page.press_nth(".dialog button.switch-row", 0);
    page.press_in(".dialog button", "Remove");
    assert_eq!(friends(&page), [JONAS]);
    assert_eq!(page.notes(), ["shares Lena Lena Jonas"]);
}

#[test]
fn a_friend_without_shares_is_removed_without_a_question_about_them() {
    let mut page = open();
    page.press_nth(".reply button", 0);
    ask(&mut page, "Mika Nothing shared", "Remove…");
    assert!(page.all(".dialog button.switch-row").is_empty());
    page.press("Cancel");
    assert_eq!(friends(&page).len(), 3);
}

#[test]
fn a_report_needs_words_and_goes_to_whoever_runs_the_app() {
    let mut page = open();
    ask(&mut page, JONAS, "Report…");
    assert_eq!(page.dialog(), "Report Jonas");
    assert!(!page.can_press("Send report"));
    page.fill("What happened?", "   ");
    assert!(!page.can_press("Send report"));
    page.fill("What happened?", "Spam");
    page.press("Send report");
    assert_eq!(page.dialog(), "");
    assert_eq!(page.notes(), ["report Jonas: Spam"]);
    // The next report starts empty.
    page.press_in(".expanded button", "Report…");
    assert!(!page.can_press("Send report"));
}

#[test]
fn only_one_row_is_open_and_it_closes_again() {
    let mut page = open();
    page.press(LENA);
    assert_eq!(page.all(".expanded").len(), 1);
    page.press(JONAS);
    assert_eq!(page.all(".expanded").len(), 1);
    assert_eq!(page.one(".item.active .entry").text(), JONAS);
    page.press(JONAS);
    assert!(page.all(".expanded").is_empty());
}

#[test]
fn sharing_from_here_opens_the_page_for_it() {
    /// The app shows one after the other, and both know the same people.
    fn both() -> Element {
        rsx! {
            {screen()}
            SharingScreen {}
        }
    }
    let mut page = Stage::new(both, &Shelf::default()).open();
    assert_eq!(page.dialog(), "");
    ask(&mut page, LENA, "Share something");
    assert_eq!(page.address(), "/sharing");
    assert_eq!(page.dialog(), "Share privately");
    page.choose("My stats");
    page.press("Offer");
    assert_eq!(page.notes().last().unwrap(), "shares Lena Lena Jonas Lena");
}

#[test]
fn the_search_narrows_friends_and_says_when_nobody_fits() {
    let mut page = open();
    page.fill("Search friends", "LEN");
    assert_eq!(friends(&page), [LENA]);
    page.fill("Search friends", "x");
    assert!(friends(&page).is_empty());
    assert!(page.text().contains("Nobody by that name"));
}

#[test]
fn a_cancelled_invitation_is_never_shown_again() {
    let mut page = open();
    page.press("Add friend");
    let link = page.one("code.link").text();
    assert!(link.starts_with("https://example.com/friends?invite="));
    page.press("Cancel invitation");
    assert_eq!(page.message(), "Invitation cancelled");
    page.press("Add friend");
    assert_ne!(page.one("code.link").text(), link);
}

fn nobody() -> Element {
    with(Social::default)
}

#[test]
fn without_friends_the_page_says_how_to_start() {
    let page = Stage::new(nobody, &Shelf::default()).german().open();
    assert!(page.text().contains("Noch keine Freunde hier"));
    assert!(page.all(".requests").is_empty());
    assert!(page.all(".search").is_empty());
}

#[test]
fn questions_name_the_person_in_german_too() {
    let mut page = Stage::new(screen, &Shelf::default()).german().open();
    page.press("Lena 2 Freigaben");
    page.press("Blockieren …");
    assert_eq!(page.dialog(), "Lena blockieren?");
}
