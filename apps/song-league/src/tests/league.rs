//! The league as the server describes it, with a server that only exists in here.

use super::{
    page::open_signed_out as open,
    people::{server, wait},
};
use crate::{board, server::Fault};
use analytify_core::Date;
use analytify_league::Rejection;
use serde_json::{Value, json};

const LEAGUE: &str = "Get /league";

fn song(title: &str) -> Value {
    let id = format!("mira vale/{}", title.to_lowercase());
    json!({
        "id": id, "title": title, "album": "Ufer",
        "artists": [{ "id": "mira vale", "name": "Mira Vale" }],
    })
}

/// Lena picked a song a day ago and Mira has it on her list.
pub fn answer() -> Value {
    json!({
        "name": "Song League", "zone": "UTC+2", "today": "2026-05-14",
        "members": [
            { "name": "Jon", "me": true, "owner": false, "points": 7 },
            { "name": "Lena", "me": false, "owner": false, "points": 0 },
            { "name": "Mira", "me": false, "owner": true, "points": 3 },
        ],
        "picks": [{ "member": 1, "date": "2026-05-13", "song": song("Uferlicht") }],
        "lists": [
            { "member": 0, "date": "2026-05-14", "size": 4, "ranks": {} },
            { "member": 2, "date": "2026-05-14", "size": 12,
              "ranks": { "mira vale/uferlicht": 3 } },
        ],
        "songs": [
            { "song": song("Nordwind"), "problem": null },
            { "song": song("Kiesel"), "problem": { "reason": "too-high" } },
        ],
    })
}

#[test]
fn a_member_sees_the_real_league() {
    let fake = server(vec![(LEAGUE, Ok(answer()))]);
    let page = open("/");
    assert_eq!(*fake.asked.borrow(), ["Get /league null"]);
    assert_eq!(page.one("h1").text(), "Song League");
    assert!(!page.text().contains("erfunden"));
    let head = page.one(".week-head").text();
    assert!(
        head.contains("Diese Woche") && head.contains("UTC+2"),
        "{head}"
    );
    let pick = page.one(".picks .item").text();
    for part in ["Uferlicht", "Mira Vale", "Lena", "10 Punkte"] {
        assert!(pick.contains(part), "{pick}");
    }
    let podium = page.texts(".podium li");
    assert!(
        podium[0].contains("Lena") && podium[0].contains("10"),
        "{podium:?}"
    );
    assert!(
        podium[1].contains("Du") && podium[1].contains('7'),
        "{podium:?}"
    );
    let choose = page.one("button.primary");
    assert_eq!(
        (choose.text().as_str(), choose.get("disabled")),
        ("Song auswählen", "false")
    );
    assert!(page.all(".notice").is_empty());
    assert!(
        page.all("a")
            .iter()
            .any(|link| link.get("href") == "/account")
    );
    // Nothing sends alerts here, so nothing offers them.
    let buttons = page.all("button");
    let names = buttons.iter().map(|b| b.get("aria-label").to_string());
    let names: Vec<_> = names.collect();
    assert!(names.contains(&"Ansicht".into()), "{names:?}");
    assert!(
        !names.iter().any(|name| name.contains("Hinweise")),
        "{names:?}"
    );
    // There is one league, so nothing of the sample may start another one.
    assert!(page.all(".more-leagues").is_empty() && !page.text().contains("Neue Liga"));
}

#[test]
fn whoever_can_not_pick_yet_reads_what_is_missing() {
    let mut alone = answer();
    alone["members"].as_array_mut().unwrap().truncate(1);
    alone["picks"] = json!([]);
    let mut silent = answer();
    silent["songs"] = json!([]);
    for (answer, words) in [
        (alone, "Noch ist niemand außer dir dabei"),
        (silent, "Von dir ist noch kein Song angekommen"),
    ] {
        server(vec![(LEAGUE, Ok(answer))]);
        let page = open("/");
        let notices = page.texts(".notice");
        assert!(notices[0].contains(words), "{notices:?}");
        assert_eq!(page.all(".notice a")[0].get("href"), "/account");
        assert_eq!(page.one("button.primary").get("disabled"), "true");
    }
}

#[test]
fn two_people_are_enough_to_begin() {
    let mut two = answer();
    two["members"].as_array_mut().unwrap().truncate(2);
    two["lists"].as_array_mut().unwrap().truncate(1);
    server(vec![(LEAGUE, Ok(two))]);
    let page = open("/");
    assert!(page.all(".notice").is_empty());
    assert_eq!(page.one("button.primary").get("disabled"), "false");
}

#[test]
fn a_problem_does_not_look_like_the_sample() {
    for fault in [Fault::Offline, Fault::TryLater] {
        server(vec![(LEAGUE, Err(fault))]);
        let page = open("/");
        assert!(page.all(".picks").is_empty());
        assert_eq!(page.all(".notice button").len(), 1);
    }
}

#[test]
fn an_answer_becomes_a_league() {
    server(vec![(LEAGUE, Ok(answer()))]);
    let board = wait(board::load()).unwrap();
    assert_eq!(board.today, Date::new(2026, 5, 14));
    assert_eq!(board.league.owner, 2);
    assert_eq!(board.league.me().unwrap().name, "Jon");
    let track = &board.league.picks[0].track;
    assert_eq!(track.artist_names(), "Mira Vale");
    assert_eq!(track.album.title, "Ufer");
    let verdicts: Vec<_> = board.songs.iter().map(|song| song.verdict).collect();
    assert_eq!(verdicts, [Ok(()), Err(Rejection::TooHigh)]);
}

#[test]
fn every_reason_against_a_song_arrives() {
    for (problem, rejection) in [
        (
            json!({ "reason": "too-known", "missing_from": 1, "needed": 3 }),
            Rejection::TooKnown {
                missing_from: 1,
                needed: 3,
            },
        ),
        (
            json!({ "reason": "unproven", "without_ranking": 2 }),
            Rejection::Unproven { without_ranking: 2 },
        ),
    ] {
        let mut answer = answer();
        answer["songs"][0]["problem"] = problem;
        server(vec![(LEAGUE, Ok(answer))]);
        let board = wait(board::load()).unwrap();
        assert_eq!(board.songs[0].verdict, Err(rejection));
    }
}

#[test]
fn an_answer_with_an_impossible_day_is_no_answer() {
    for path in ["/today", "/picks/0/date", "/lists/0/date"] {
        let mut answer = answer();
        *answer.pointer_mut(path).unwrap() = json!("2026-02-31");
        server(vec![(LEAGUE, Ok(answer))]);
        assert_eq!(wait(board::load()).err(), Some(Fault::TryLater), "{path}");
    }
}

#[test]
fn a_pick_goes_to_the_server() {
    let fake = server(vec![("Post /league/picks", Ok(json!({})))]);
    assert_eq!(wait(crate::server::pick("mira vale/nordwind")), Ok(()));
    let expected = r#"Post /league/picks {"song":"mira vale/nordwind"}"#;
    assert_eq!(*fake.asked.borrow(), [expected]);
}
