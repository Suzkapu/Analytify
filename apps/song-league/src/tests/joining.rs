//! What members do with their account, step by step.

use super::{
    league::answer,
    people::{Fake, everyone, me, server},
};
use crate::{app::App, server::Fault};
use analytify_platform::{Store, write};
use analytify_stage::{Page, open_app};
use analytify_ui::{Language, Preferences};
use serde_json::{Value, json};
use std::rc::Rc;

type Answers = Vec<(&'static str, Result<Value, Fault>)>;

const OFFLINE: &str = "No connection. Check your internet connection.";

fn open(path: &str) -> Page {
    let prefs = Preferences {
        language: Some(Language::En),
        ..Default::default()
    };
    write(Store::Device, "preferences", &prefs.to_text()).unwrap();
    open_app(App, path)
}

fn look(renews: Option<&str>) -> (&'static str, Result<Value, Fault>) {
    let offer = json!({ "from": "Mira", "renews": renews });
    ("Post /invitations/look", Ok(offer))
}

/// The account of a member, together with other answers.
fn with(owner: bool, scrobbler: bool, others: Answers) -> Rc<Fake> {
    let mut own = me(owner, scrobbler, 0);
    if owner {
        own["id"] = json!("mira");
        own["name"] = json!("Mira");
    }
    let known: Answers = vec![("Get /me", Ok(own)), ("Get /members", Ok(everyone()))];
    server(others.into_iter().chain(known).collect())
}

fn asked(fake: &Fake) -> Vec<String> {
    fake.asked.take()
}

fn alert(page: &Page) -> String {
    let all = page.all("*").into_iter();
    let alerts = all.filter(|node| node.get("role") == "alert");
    alerts.map(|node| node.text()).collect()
}

#[test]
fn a_friend_joins_with_a_name_and_lands_on_the_account() {
    let fake = with(
        false,
        false,
        vec![look(None), ("Post /join", Ok(json!({})))],
    );
    let mut page = open("/join#abc");
    assert!(!page.can_press("Join"));
    page.fill("Your name in the league", "   ");
    assert!(!page.can_press("Join"));
    page.fill("Your name in the league", "Jon");
    asked(&fake);
    page.submit("Join");
    assert!(!page.can_go_back());
    assert_eq!(
        asked(&fake)[0],
        r#"Post /join {"invitation":"abc","name":"Jon"}"#
    );
    // The used link does not stay in the address.
    assert_eq!(page.address(), "/account");
    assert_eq!(page.one("h1").text(), "Hi Jon");
}

#[test]
fn nobody_joins_twice_with_one_link() {
    let fake = with(
        false,
        false,
        vec![look(None), ("Post /join", Ok(json!({})))],
    );
    let mut page = open("/join#abc");
    page.fill("Your name in the league", "Jon");
    asked(&fake);
    fake.is_slow(true);
    page.submit("Join");
    assert!(!page.can_press("Join"));
    assert_eq!(page.address(), "/join#abc");
    fake.is_slow(false);
    page.settle();
    assert_eq!(page.address(), "/account");
    let joined = asked(&fake).into_iter();
    assert_eq!(joined.filter(|line| line.contains("/join")).count(), 1);
}

#[test]
fn a_name_that_does_not_work_can_be_changed() {
    with(
        false,
        false,
        vec![look(None), ("Post /join", Err(Fault::NameTaken))],
    );
    let mut page = open("/join#abc");
    page.fill("Your name in the league", "Mira");
    page.submit("Join");
    assert_eq!(page.address(), "/join#abc");
    assert!(alert(&page).contains("The name is taken"));
    // The old complaint does not stand next to the new name.
    page.fill("Your name in the league", "Jon");
    assert_eq!(alert(&page), "");
    with(false, false, vec![("Post /join", Ok(json!({})))]);
    page.submit("Join");
    assert_eq!(page.address(), "/account");
}

#[test]
fn a_lost_device_is_replaced_without_a_name() {
    let fake = with(
        false,
        false,
        vec![look(Some("Jon")), ("Post /join", Ok(json!({})))],
    );
    let mut page = open("/join#abc");
    asked(&fake);
    page.submit("Sign in on this device");
    assert_eq!(
        asked(&fake)[0],
        r#"Post /join {"invitation":"abc","name":""}"#
    );
    assert_eq!(page.address(), "/account");
}

#[test]
fn a_page_that_did_not_load_can_be_tried_again() {
    server(vec![]);
    let mut page = open("/join#abc");
    assert!(alert(&page).contains("No connection"));
    server(vec![look(None)]);
    page.press("Try again");
    assert_eq!(page.one("h1").text(), "Mira invites you to the Song League");
    server(vec![]);
    let mut page = open("/account");
    assert!(alert(&page).contains("No connection"));
    with(false, false, vec![]);
    page.press("Try again");
    assert_eq!(page.one("h1").text(), "Hi Jon");
}

#[test]
fn a_key_is_shown_with_both_addresses_until_it_is_gone() {
    let key: Answers = vec![
        ("Post /scrobbler-key", Ok(json!({ "key": "secret" }))),
        ("Delete /scrobbler-key", Ok(json!({}))),
    ];
    let fake = with(false, false, key);
    let mut page = open("/account");
    assert!(!page.can_press("Disconnect the scrobbler"));
    page.press("Make a key");
    let shown = [
        "secret",
        "http://127.0.0.1:8080/",
        "http://127.0.0.1:8080/1/submit-listens",
    ];
    assert_eq!(page.texts(".to-copy code"), shown);
    assert!(page.can_press("Make a new key"));
    // A device without a clipboard says so.
    page.press("Key: copy");
    assert!(page.message().contains("Could not copy"));
    asked(&fake);
    page.press("Disconnect the scrobbler");
    // The page then asks how things are now.
    let expected = [
        "Delete /scrobbler-key {}",
        "Get /me null",
        "Get /members null",
    ];
    assert_eq!(asked(&fake), expected);
    assert!(page.all(".to-copy").is_empty());
    assert!(page.can_press("Make a key"));
}

#[test]
fn a_scrobbler_that_the_server_cannot_change_stays_as_it_is() {
    with(false, true, vec![]);
    for button in ["Make a new key", "Disconnect the scrobbler"] {
        let mut page = open("/account");
        assert!(page.text().contains("A new key replaces the old one."));
        page.press(button);
        assert_eq!(page.message(), OFFLINE);
        assert!(page.all(".to-copy").is_empty() && page.can_press("Disconnect the scrobbler"));
    }
}

#[test]
fn the_owner_makes_an_invitation_for_each_friend() {
    let fake = with(
        true,
        false,
        vec![("Post /invitations", Ok(json!({ "invitation": "new" })))],
    );
    let mut page = open("/account");
    asked(&fake);
    page.press("Make an invitation");
    assert_eq!(asked(&fake), [r#"Post /invitations {"member":null}"#]);
    let invite = page.one(".invite-friends");
    assert!(format!("{invite:?}").contains("http://127.0.0.1:8080/join#new"));
    with(true, false, vec![]);
    page.press("Another invitation");
    assert_eq!(page.message(), OFFLINE);
}

#[test]
fn the_owner_makes_a_link_for_a_lost_device() {
    let fake = with(
        true,
        false,
        vec![("Post /invitations", Ok(json!({ "invitation": "new" })))],
    );
    let mut page = open("/account");
    asked(&fake);
    page.press("New link");
    assert_eq!(asked(&fake), [r#"Post /invitations {"member":"jon"}"#]);
    assert_eq!(page.dialog(), "New link for Jon");
    assert!(page.text().contains("Only send it to that person."));
    page.escape();
    assert_eq!(page.dialog(), "");
    with(true, false, vec![]);
    page.press("New link");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), OFFLINE.into())
    );
}

#[test]
fn removing_someone_asks_first_and_names_the_right_person() {
    let fake = with(true, false, vec![("Delete /members/jon", Ok(json!({})))]);
    let mut page = open("/account");
    asked(&fake);
    page.press("Remove");
    assert_eq!(page.dialog(), "Remove Jon?");
    page.escape();
    assert!(page.dialog().is_empty() && asked(&fake).is_empty());
    page.press("Remove");
    page.press_in(".dialog button", "Remove");
    let expected = [
        "Delete /members/jon {}",
        "Get /me null",
        "Get /members null",
    ];
    assert_eq!(asked(&fake), expected);
    assert_eq!(page.dialog(), "");
}

#[test]
fn whoever_leaves_is_signed_out_at_once() {
    with(false, false, vec![]);
    let mut page = open("/account");
    page.press("Leave");
    assert_eq!(page.dialog(), "Leave the league?");
    page.press_in(".dialog button", "Leave");
    // Without a connection nothing was deleted, and the page says so.
    assert_eq!(page.message(), OFFLINE);
    assert_eq!(page.one("h1").text(), "Hi Jon");
    server(vec![
        ("Delete /members/jon", Ok(json!({}))),
        ("Get /me", Err(Fault::SignedOut)),
    ]);
    page.press("Leave");
    page.press_in(".dialog button", "Leave");
    assert!(alert(&page).contains("You are not signed in here"));
}

#[test]
fn signing_out_asks_first() {
    let fake = with(false, false, vec![]);
    let mut page = open("/account");
    asked(&fake);
    page.press("Sign out on this device");
    assert_eq!(page.dialog(), "Sign out?");
    page.escape();
    assert!(page.dialog().is_empty() && asked(&fake).is_empty());
    page.press("Sign out on this device");
    page.press("Sign out");
    assert_eq!(page.message(), OFFLINE);
    assert_eq!(page.one("h1").text(), "Hi Jon");
    server(vec![
        ("Post /sign-out", Ok(json!({}))),
        ("Get /me", Err(Fault::SignedOut)),
    ]);
    page.press("Sign out on this device");
    page.press("Sign out");
    assert!(alert(&page).contains("You are not signed in here"));
}

#[test]
fn a_pick_is_sent_and_the_league_is_read_again() {
    let league = ("Get /league", Ok(answer()));
    let fake = server(vec![league.clone(), ("Post /league/picks", Ok(json!({})))]);
    let mut page = open("/");
    asked(&fake);
    let pick = |page: &mut Page| {
        page.press("Choose a song");
        page.press("Nordwind Mira Vale");
        page.press("Recommend this song");
    };
    pick(&mut page);
    assert_eq!(page.message(), "Your pick is in");
    let expected = [
        r#"Post /league/picks {"song":"mira vale/nordwind"}"#,
        "Get /league null",
    ];
    assert_eq!(asked(&fake), expected);
    // Someone else can be faster. The new list then shows it.
    let refused = ("Post /league/picks", Err(Fault::NotPossible));
    let fake = server(vec![league, refused]);
    pick(&mut page);
    assert!(page.message().starts_with("This song doesn’t work now."));
    assert_eq!(asked(&fake).last().unwrap(), "Get /league null");
}

#[test]
fn a_league_that_did_not_load_can_be_tried_again() {
    server(vec![]);
    let mut page = open("/");
    assert!(alert(&page).contains("No connection"));
    server(vec![("Get /league", Ok(answer()))]);
    page.press("Try again");
    assert_eq!(alert(&page), "");
    assert!(page.one(".picks .item").text().contains("Uferlicht"));
}
