//! The whole way of a play without a server: a scrobbler sends it, it is saved, read again and
//! gives points. Everything here is invented.

use analytify_core::{Account, Date, Moment, PlayLog, Retention, SourceId, StorageRules};
use analytify_league::{Listening, score};
use analytify_scrobbler::read;
use analytify_storage::{Library, MemoryEngine, Origin, PlaysKept};
use serde_json::{Value, json};
use std::rc::Rc;

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("the memory answers at once"),
    }
}

fn today() -> Date {
    Date::new(2026, 5, 14)
}

fn now() -> Moment {
    Moment::new(today(), 12, 0)
}

fn heard(title: &str, hours_ago: i64, service: Value) -> Value {
    json!({
        "listened_at": now().utc_ms / 1000 - hours_ago * 3600,
        "track_metadata": {
            "artist_name": "Mira Vale",
            "track_name": title,
            "additional_info": { "music_service_name": service },
        },
    })
}

/// Saves what the scrobbler sent and reads it again.
fn deliver(library: &Library, listens: Value) -> PlaysKept {
    let body = json!({ "listen_type": "import", "payload": listens }).to_string();
    let plays = read(&body, now().utc_ms, |_| 0).unwrap().plays;
    let log = PlayLog::new(plays, vec![], now());
    wait(library.keep_plays(&log, Origin::Server)).unwrap()
}

#[test]
fn a_scrobbled_play_gives_points_only_without_spotify() {
    let account = Account {
        source: SourceId::Scrobbler,
        id: "invented".into(),
        former: None,
    };
    let rules = StorageRules {
        plays: Retention::Unlimited,
        ..Default::default()
    };
    let engine = Rc::new(MemoryEngine::default());
    let library = wait(Library::open(engine, account, rules)).unwrap();
    let day = json!([
        heard("Uferlicht", 1, json!("YouTube Music")),
        heard("Uferlicht", 5, json!("YouTube Music")),
        heard("Nordwind", 2, json!("Deezer")),
        heard("Laterne", 3, json!("Spotify")),
        heard("Kiesel", 4, json!(null)),
    ]);
    assert_eq!(deliver(&library, day.clone()).added, 5);
    // The scrobbler tries again when it did not hear the answer.
    let again = deliver(&library, day);
    assert_eq!((again.added, again.already), (0, 5));

    let saved = wait(library.plays(now())).unwrap();
    let listening = Listening::new(SourceId::Scrobbler, saved);
    let list = listening.day_list(today()).unwrap();
    let points = |title: &str| {
        let song = format!("mira vale/{title}");
        score(&song, today().plus(-1), 0, 2, today(), |_, _| Some(&list)).total()
    };
    assert_eq!((points("uferlicht"), points("nordwind")), (2, 1));
    assert_eq!((points("laterne"), points("kiesel")), (0, 0));
}
