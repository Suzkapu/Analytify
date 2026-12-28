//! Whether a copy of the data could take its place. Every name in here is invented.

use analytify_core::{Account, SourceId};
use analytify_storage::contract::now as wait;
use analytify_storage::*;
use std::rc::Rc;

const SONG: &str = r#"{"kind":"song","id":"a","title":"Uferlicht","album":null,"seconds":1,"explicit":false,"url":null,"isrc":null,"artists":[]}"#;
const TIME: &str = r#"{"utc_ms":1778320800000,"offset_minutes":120}"#;

/// Two people with one play each, and one of them with a list.
fn filled() -> Rc<MemoryEngine> {
    let engine = Rc::<MemoryEngine>::default();
    for (id, list) in [("mira", true), ("jon/50%", false)] {
        let account = Account {
            source: SourceId::Spotify,
            id: id.into(),
            former: None,
        };
        let rules = analytify_core::StorageRules {
            song_rankings: analytify_core::Retention::Unlimited,
            plays: analytify_core::Retention::Unlimited,
            ..Default::default()
        };
        let list = format!(
            r#"{{"list":"songs","period":"4-weeks","at":{TIME},"basis":"reported","completeness":"complete","origin":"device","entries":["a"]}}"#
        )
        .repeat(usize::from(list));
        let text = format!(
            r#"{{"format":"analytify-archive","version":1,"source":"spotify","account":"{id}",
            "rankings":[{list}],"plays":[{{"song":"a","at":{TIME},"origin":"device"}}],"items":[{SONG}]}}"#
        );
        let library = wait(Library::open(engine.clone(), account, rules)).unwrap();
        wait(library.import(Archive::parse(&text).unwrap())).unwrap();
    }
    engine
}

fn put(engine: &MemoryEngine, key: &str, text: &str) {
    wait(engine.commit(vec![Change::Put(key.into(), text.into())])).unwrap();
}

#[test]
fn a_good_copy_is_counted_and_stays_as_it_is() {
    let engine = filled();
    put(&engine, "server/device/x", "{}");
    let before = wait(engine.scan(String::new())).unwrap();
    let held = Held {
        accounts: 2,
        rankings: 1,
        plays: 2,
    };
    assert_eq!(wait(inspect(&*engine)), Ok(held));
    assert_eq!(wait(engine.scan(String::new())).unwrap(), before);
    assert_eq!(wait(inspect(&MemoryEngine::default())), Ok(Held::default()));
}

/// Each of these leaves something that no device could show any more.
#[test]
fn every_kind_of_damage_is_found() {
    let first = |engine: &MemoryEngine, part: &str| {
        let keys = wait(engine.keys(format!("spotify/mira/{part}"))).unwrap();
        keys.into_iter()
            .next()
            .unwrap_or_else(|| panic!("no {part}"))
    };
    for part in ["play/", "ranking/", "item/"] {
        let engine = filled();
        put(&engine, &first(&engine, part), "{}");
        let found = wait(inspect(&*engine));
        assert!(matches!(found, Err(StoreError::Damaged(_))), "{part}");
    }
    for key in [
        "spotify/mira/coverage/play/x",
        "spotify/mira/deleted/x",
        "spotify/mira/something/new",
        "server/device/x",
        "format",
    ] {
        let engine = filled();
        put(&engine, key, "{");
        assert_eq!(
            wait(inspect(&*engine)),
            Err(StoreError::Damaged(key.into()))
        );
    }
    for key in ["spotify/mira/coverage/play/x", "spotify/mira/deleted/x"] {
        let engine = filled();
        put(&engine, key, r#""no record""#);
        assert_eq!(
            wait(inspect(&*engine)),
            Err(StoreError::Damaged(key.into()))
        );
    }
    // The play is fine, but nobody knows any more which song it was.
    let engine = filled();
    let song = first(&engine, "item/");
    wait(engine.commit(vec![Change::Remove(song)])).unwrap();
    assert!(wait(inspect(&*engine)).is_err());
}
