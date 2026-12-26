//! What happens over time, without a network. Everything is invented.

use analytify_members::{DAY, Secret};
use analytify_song_league_server::House;
use analytify_storage::{Change, Engine, MemoryEngine, StoreError, Task, contract::now as wait};
use serde_json::json;
use std::{cell::Cell, rc::Rc};

const NOW: i64 = 1_777_788_000_000;

/// The owner and the key of their scrobbler.
fn owner(house: &House) -> (String, String) {
    let link = wait(house.club.first_link([1; 32], NOW)).unwrap().text;
    let (session, id) = (Secret::new([2; 32]), Secret::new([3; 32]));
    let session = wait(house.club.join(&link, "Mira", session, id, NOW)).unwrap();
    let key = wait(house.club.new_key(&session.text, [4; 32], NOW)).unwrap();
    (session.text, key.text)
}

fn deliver(house: &House, key: &str, service: &str, at: i64) -> u16 {
    let body = json!({ "listen_type": "single", "payload": [{
        "listened_at": at / 1000,
        "track_metadata": {
            "artist_name": "Mira Vale", "track_name": "Uferlicht",
            "additional_info": { "music_service_name": service },
        },
    }]});
    wait(house.receive(key, &body.to_string(), at, |_| 0)).0
}

fn saved(engine: &dyn Engine) -> String {
    format!("{:?}", wait(engine.scan(String::new())).unwrap())
}

#[test]
fn nothing_from_spotify_is_ever_written_down() {
    let engine = Rc::<MemoryEngine>::default();
    let house = House::new(engine.clone());
    let (_, key) = owner(&house);
    let before = saved(&*engine);
    assert_eq!(deliver(&house, &key, "Spotify", NOW), 200);
    assert_eq!(deliver(&house, &key, "Radio", NOW), 200);
    assert_eq!(saved(&*engine), before);
    assert_eq!(deliver(&house, &key, "Deezer", NOW), 200);
    assert!(saved(&*engine).contains("Uferlicht"));
}

#[test]
fn plays_go_when_no_round_needs_them_any_more() {
    let house = House::new(Rc::<MemoryEngine>::default());
    let (session, key) = owner(&house);
    deliver(&house, &key, "Deezer", NOW);
    deliver(&house, &key, "Deezer", NOW + DAY);
    let plays = |at| {
        wait(house.tidy(at)).unwrap();
        wait(house.me(&session, at)).unwrap().1.len()
    };
    assert_eq!(plays(NOW + 100 * DAY), 2);
    assert_eq!(plays(NOW + 100 * DAY + 1), 1);
    assert_eq!(plays(NOW + 101 * DAY + 1), 0);
}

#[test]
fn whoever_leaves_takes_their_plays_along() {
    let engine = Rc::<MemoryEngine>::default();
    let house = House::new(engine.clone());
    let (session, _) = owner(&house);
    let link = wait(house.club.invite(&session, None, [5; 32], NOW))
        .unwrap()
        .text;
    let (theirs, id) = (Secret::new([6; 32]), Secret::new([7; 32]));
    let theirs = wait(house.club.join(&link, "Jon", theirs, id, NOW))
        .unwrap()
        .text;
    let key = wait(house.club.new_key(&theirs, [8; 32], NOW))
        .unwrap()
        .text;
    deliver(&house, &key, "Deezer", NOW);
    let id = wait(house.me(&theirs, NOW)).unwrap().0.id;
    // Someone who may not remove changes nothing.
    assert!(wait(house.remove("made up", &id, NOW)).is_err());
    assert!(saved(&*engine).contains("Uferlicht"));
    wait(house.remove(&theirs, &id, NOW)).unwrap();
    assert!(!saved(&*engine).contains("Uferlicht") && !saved(&*engine).contains(&id));
}

/// Stops saving, like a full disk.
#[derive(Default)]
struct Full(MemoryEngine, Cell<bool>);

impl Engine for Full {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        self.0.read(keys)
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        self.0.keys(prefix)
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        self.0.scan(prefix)
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        if self.1.get() {
            return Box::pin(std::future::ready(Err(StoreError::Blocked)));
        }
        self.0.commit(changes)
    }
}

#[test]
fn the_scrobbler_tries_again_when_nothing_could_be_saved() {
    let engine = Rc::<Full>::default();
    let house = House::new(engine.clone());
    let (_, key) = owner(&house);
    engine.1.set(true);
    assert_eq!(deliver(&house, &key, "Deezer", NOW), 503);
    engine.1.set(false);
    assert_eq!(deliver(&house, &key, "Deezer", NOW), 200);
}
