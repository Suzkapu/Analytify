//! Joining and the own account, with a server that only exists in here.

use super::page::open_signed_out as open;
use crate::server::{Fault, Pending, Server, Way, replace_server};
use analytify_core::Date;
use analytify_ui::Language;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};

/// Answers with what a test wrote down and remembers the questions.
#[derive(Default)]
pub struct Fake {
    answers: Vec<(&'static str, Result<Value, Fault>)>,
    pub asked: RefCell<Vec<String>>,
    /// Answers arrive only once this is over. The page then has to be looked at again.
    slow: Rc<Cell<bool>>,
    waiting: Rc<RefCell<Vec<Waker>>>,
}

impl Fake {
    pub fn is_slow(&self, slow: bool) {
        self.slow.set(slow);
        if !slow {
            self.waiting.take().into_iter().for_each(Waker::wake);
        }
    }
}

impl Server for Fake {
    fn ask(&self, way: Way, path: &str, body: Value) -> Pending<Value> {
        let line = format!("{way:?} {path}");
        self.asked.borrow_mut().push(format!("{line} {body}"));
        let found = self.answers.iter().find(|(known, _)| *known == line);
        let answer = found.map_or(Err(Fault::Offline), |(_, answer)| answer.clone());
        let (slow, waiting) = (self.slow.clone(), self.waiting.clone());
        Box::pin(poll_fn(move |context| {
            if slow.get() {
                waiting.borrow_mut().push(context.waker().clone());
                return Poll::Pending;
            }
            Poll::Ready(answer.clone())
        }))
    }
}

pub fn server(answers: Vec<(&'static str, Result<Value, Fault>)>) -> Rc<Fake> {
    let fake = Rc::new(Fake {
        answers,
        ..Default::default()
    });
    replace_server(fake.clone());
    fake
}

const LOOK: &str = "Post /invitations/look";

pub fn me(owner: bool, scrobbler: bool, plays: usize) -> Value {
    // Noon in the headless clock of the tests, two days earlier.
    let last =
        (plays > 0).then(|| analytify_core::Moment::new(Date::new(2026, 5, 12), 9, 0).utc_ms);
    json!({
        "id": "jon", "name": "Jon", "owner": owner, "scrobbler": scrobbler,
        "plays": plays, "last_play_ms": last,
    })
}

pub fn everyone() -> Value {
    json!([
        { "id": "jon", "name": "Jon", "owner": false },
        { "id": "mira", "name": "Mira", "owner": true },
    ])
}

#[test]
fn an_invitation_says_who_sent_it_and_what_others_will_see() {
    let fake = server(vec![(LOOK, Ok(json!({ "from": "Mira", "renews": null })))]);
    let page = open("/join#abc");
    assert_eq!(
        page.one("h1").text(),
        "Mira lädt dich in die Song League ein"
    );
    assert_eq!(page.all("input").len(), 1);
    assert_eq!(page.one("button.primary").text(), "Beitreten");
    let text = page.text();
    assert!(text.contains("Die anderen sehen deinen Namen"), "{text}");
    assert!(text.contains("nicht, bei wem"), "{text}");
    assert!(text.contains("nach 100 Tagen"), "{text}");
    assert!(
        text.contains("Sicherungskopie noch bis zu 7 Tage"),
        "{text}"
    );
    // The league underneath is invented, so it does not belong on this page.
    assert!(page.all(".picks").is_empty() && page.all(".sample-note").is_empty());
    assert_eq!(
        *fake.asked.borrow(),
        [r#"Post /invitations/look {"invitation":"abc"}"#]
    );
}

#[test]
fn the_link_of_the_owner_comes_from_nobody() {
    server(vec![(LOOK, Ok(json!({ "from": "", "renews": null })))]);
    assert_eq!(
        open("/join#abc").one("h1").text(),
        "Willkommen in der Song League"
    );
}

#[test]
fn whoever_lost_a_device_does_not_need_a_new_name() {
    server(vec![(LOOK, Ok(json!({ "from": "Mira", "renews": "Jon" })))]);
    let page = open("/join#abc");
    assert_eq!(page.one("h1").text(), "Willkommen zurück, Jon");
    assert!(page.all("input").is_empty());
    assert_eq!(
        page.one("button.primary").text(),
        "Auf diesem Gerät anmelden"
    );
    assert!(
        page.text()
            .contains("Andere Geräte werden dabei abgemeldet")
    );
}

#[test]
fn a_link_that_does_not_work_says_why() {
    for (fault, words) in [
        (Fault::Used, "schon benutzt"),
        (Fault::Expired, "abgelaufen"),
        (Fault::Unknown, "nicht vollständig"),
        (Fault::Offline, "Keine Verbindung"),
        (Fault::TryLater, "Später noch einmal"),
    ] {
        server(vec![(LOOK, Err(fault))]);
        let page = open("/join#abc");
        let text = page.one(".notice").text();
        assert!(text.contains(words), "{text}");
        // Trying again only helps if the link itself is fine.
        let again = page.all(".notice button").len();
        assert_eq!(
            again == 1,
            matches!(fault, Fault::Offline | Fault::TryLater)
        );
    }
}

#[test]
fn a_page_without_a_link_does_not_ask_the_server() {
    let fake = server(vec![]);
    assert!(
        open("/join")
            .one(".notice")
            .text()
            .contains("nicht vollständig")
    );
    assert!(fake.asked.borrow().is_empty());
}

#[test]
fn the_account_without_a_session_explains_how_to_get_in() {
    server(vec![("Get /me", Err(Fault::SignedOut))]);
    let page = open("/account");
    let text = page.one(".notice").text();
    assert!(text.contains("Einladungslink"), "{text}");
    assert!(page.all("input").is_empty());
}

#[test]
fn a_new_member_is_told_how_to_connect_a_scrobbler() {
    server(vec![
        ("Get /me", Ok(me(false, false, 0))),
        ("Get /members", Ok(everyone())),
    ]);
    let page = open("/account");
    assert_eq!(page.one("h1").text(), "Hallo Jon");
    let panel = page.one(".scrobbler");
    assert_eq!(panel.one("button.primary").text(), "Schlüssel erstellen");
    let text = panel.text();
    // The version from Google Play does not say which app played a song.
    assert!(
        text.contains("Pano Scrobbler von GitHub, nicht aus Google Play"),
        "{text}"
    );
    assert!(text.contains("Web Scrobbler"), "{text}");
    assert!(text.contains("Spotify"), "{text}");
    // Inviting is up to the owner.
    assert!(page.all(".invite-friends").is_empty());
    let people = page.texts(".members li");
    assert_eq!(people.len(), 2);
    assert!(
        people[0].contains("Jon") && people[0].contains("Verlassen"),
        "{people:?}"
    );
    assert!(people[1].contains("Mira") && page.all(".members li button").len() == 1);
}

#[test]
fn a_member_sees_whether_plays_arrive() {
    let state = |scrobbler, plays| {
        server(vec![
            ("Get /me", Ok(me(false, scrobbler, plays))),
            ("Get /members", Ok(everyone())),
        ]);
        open("/account").one(".scrobbler .state").text()
    };
    assert!(state(true, 0).contains("Noch nichts angekommen"));
    let text = state(true, 12);
    assert!(
        text.contains("12 Plays") && text.contains("12. Mai"),
        "{text}"
    );
    assert!(state(true, 1).contains("1 Play,"));
    assert!(state(false, 0).contains("Noch kein Scrobbler"));
}

#[test]
fn the_owner_invites_and_helps_after_a_lost_device() {
    let mut mira = me(true, false, 0);
    mira["id"] = json!("mira");
    server(vec![
        ("Get /me", Ok(mira)),
        ("Get /members", Ok(everyone())),
    ]);
    let page = open("/account");
    assert_eq!(
        page.one(".invite-friends button").text(),
        "Einladung erstellen"
    );
    let people = page.all(".members li");
    let buttons = |person: usize| people[person].texts("button");
    assert_eq!(buttons(0), ["Neuer Link", "Entfernen"]);
    // The owner can't leave, because nobody else could invite.
    assert!(buttons(1).is_empty());
}

pub fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(task).poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("the server in here answers at once"),
    }
}

#[test]
fn every_question_goes_to_the_right_place() {
    use crate::server::*;
    let fake = server(vec![
        (LOOK, Ok(json!({ "from": "Mira", "renews": null }))),
        ("Post /join", Ok(json!({}))),
        ("Post /sign-out", Ok(json!({}))),
        ("Post /invitations", Ok(json!({ "invitation": "new" }))),
        ("Post /scrobbler-key", Ok(json!({ "key": "secret" }))),
        ("Delete /scrobbler-key", Ok(json!({}))),
        ("Delete /members/jon", Ok(json!({}))),
        ("Get /members", Ok(everyone())),
    ]);
    let offer = Offer {
        from: "Mira".into(),
        renews: None,
    };
    assert_eq!(wait(look("abc")), Ok(offer));
    assert_eq!(wait(join("abc", "Jon")), Ok(()));
    assert_eq!(wait(sign_out()), Ok(()));
    assert_eq!(wait(invite(None)), Ok("new".into()));
    assert_eq!(wait(invite(Some("jon"))), Ok("new".into()));
    assert_eq!(wait(new_key()), Ok("secret".into()));
    assert_eq!(wait(remove_key()), Ok(()));
    assert_eq!(wait(remove("jon")), Ok(()));
    let mira = Person {
        id: "mira".into(),
        name: "Mira".into(),
        owner: true,
    };
    assert_eq!(wait(members()).unwrap()[1], mira);
    let expected = [
        r#"Post /invitations/look {"invitation":"abc"}"#,
        r#"Post /join {"invitation":"abc","name":"Jon"}"#,
        "Post /sign-out {}",
        r#"Post /invitations {"member":null}"#,
        r#"Post /invitations {"member":"jon"}"#,
        "Post /scrobbler-key {}",
        "Delete /scrobbler-key {}",
        "Delete /members/jon {}",
        "Get /members null",
    ];
    assert_eq!(*fake.asked.borrow(), expected);
}

/// The names stand in `apps/song-league-server/src/web.rs`.
#[test]
fn every_refusal_of_the_server_is_understood() {
    for (name, fault) in [
        ("signed-out", Fault::SignedOut),
        ("not-allowed", Fault::NotAllowed),
        ("unknown", Fault::Unknown),
        ("expired", Fault::Expired),
        ("used", Fault::Used),
        ("bad-name", Fault::BadName),
        ("name-taken", Fault::NameTaken),
        ("not-possible", Fault::NotPossible),
        ("try-later", Fault::TryLater),
        ("not-json", Fault::TryLater),
    ] {
        let body = json!({ "error": name }).to_string();
        assert_eq!(Fault::from_answer(&body), fault);
        for l in [Language::De, Language::En] {
            let (title, text) = fault.explain(l);
            assert!(!title.is_empty() && !text.is_empty());
        }
    }
    // A web server in front of it can answer with a page of its own.
    assert_eq!(Fault::from_answer("<html>"), Fault::TryLater);
    // An answer that lacks something is no answer.
    server(vec![("Post /scrobbler-key", Ok(json!({})))]);
    assert_eq!(wait(crate::server::new_key()), Err(Fault::TryLater));
}

#[test]
fn links_and_problems_read_well() {
    use crate::account::{address, message};
    assert_eq!(address("abc"), "http://127.0.0.1:8080/join#abc");
    let text = message(Fault::Offline, Language::En);
    assert_eq!(text, "No connection. Check your internet connection.");
}
