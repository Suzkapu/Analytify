//! One play can arrive twice with different times. Two plays must never become one by mistake.
//! All songs and times are invented.

use analytify_core::*;
use analytify_storage::*;
use std::{cell::Cell, rc::Rc};

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("these engines answer at once"),
    }
}

fn library() -> Library {
    library_on(Rc::new(MemoryEngine::default()))
}

fn library_on(engine: Rc<dyn Engine>) -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: "me".into(),
        former: None,
    };
    let rules = StorageRules {
        plays: Retention::Unlimited,
        ..Default::default()
    };
    wait(Library::open(engine, account, rules)).unwrap()
}

/// Some morning in May. Every time below is in seconds after it.
const MORNING: i64 = 1_777_788_000_000;
const HEARD: i64 = 200;

fn play(song: &str, second: i64, time: &str, heard: Option<i64>) -> PlayRecord {
    PlayRecord {
        at: Moment::from_utc(MORNING + second * 1000, 120).into(),
        song: song.into(),
        time: time.into(),
        heard_ms: heard.map(|seconds| seconds as u32 * 1000),
        ..Default::default()
    }
}

/// Like the current Web API, which does not say what its time means.
fn live(second: i64) -> PlayRecord {
    play("a", second, "unknown", None)
}

/// Like an export file, which names the end and the time that was heard.
fn ended(second: i64) -> PlayRecord {
    play("a", second, "ended", Some(HEARD))
}

fn archive(plays: Vec<PlayRecord>) -> Archive {
    let song = |id: &str| {
        Item::Song(SongRecord {
            id: id.into(),
            title: format!("Song {id}"),
            ..Default::default()
        })
    };
    let mut archive = Archive::new("spotify", "me");
    archive.plays = plays;
    archive.items = vec![song("a"), song("b")];
    archive
}

/// How many were added and how many were already there.
fn import(library: &Library, plays: &[PlayRecord]) -> (usize, usize) {
    let result = wait(library.import(archive(plays.to_vec()))).unwrap();
    (result.plays, result.already)
}

fn saved(library: &Library) -> Vec<PlayRecord> {
    wait(library.export()).unwrap().plays
}

#[test]
fn the_start_and_the_end_of_one_play_count_once_in_both_orders() {
    let started = play("a", 0, "started", None);
    for first in [live(0), live(HEARD), started] {
        for swap in [false, true] {
            let mut pair = [first.clone(), ended(HEARD)];
            if swap {
                pair.reverse();
            }
            let library = library();
            assert_eq!(import(&library, &pair[..1]), (1, 0));
            assert_eq!(import(&library, &pair[1..]), (0, 1), "{pair:?}");
            // Nothing that one of them knew is lost.
            let kept = saved(&library);
            assert_eq!(kept.len(), 1);
            assert_eq!(kept[0].at, pair[0].at);
            assert_eq!(kept[0].twin_ms, Some(pair[1].at.utc_ms));
            assert_eq!(kept[0].heard_ms, Some(HEARD as u32 * 1000));
            for again in &pair {
                assert_eq!(import(&library, std::slice::from_ref(again)), (0, 1));
            }
            assert_eq!(saved(&library), kept);
        }
    }
}

#[test]
fn a_start_with_a_length_meets_its_end() {
    let library = library();
    let started = play("a", 0, "started", Some(HEARD));
    assert_eq!(import(&library, &[started]), (1, 0));
    assert_eq!(import(&library, &[play("a", HEARD, "ended", None)]), (0, 1));
}

#[test]
fn clocks_may_differ_by_two_seconds_and_no_more() {
    for (off, added) in [(-2001, 1), (-2000, 0), (2000, 0), (2001, 1)] {
        let library = library();
        import(&library, &[ended(HEARD)]);
        let mut other = live(0);
        other.at.utc_ms += off;
        assert_eq!(import(&library, &[other]).0, added, "{off}");
    }
}

/// The same delivery repeats a play with exactly the same time.
#[test]
fn close_times_of_one_delivery_are_two_plays() {
    for close in [[live(0), live(1)], [ended(0), ended(1)]] {
        let library = library();
        assert_eq!(import(&library, &close[..1]), (1, 0));
        assert_eq!(import(&library, &close[1..]), (1, 0));
        assert_eq!(import(&library, &close), (0, 2));
    }
}

#[test]
fn nothing_is_guessed_without_a_length_or_a_time() {
    let library = library();
    import(&library, &[play("a", 0, "started", None)]);
    assert_eq!(import(&library, &[play("a", 0, "ended", None)]), (1, 0));
    // Another song at the same time.
    assert_eq!(import(&library, &[play("b", 0, "unknown", None)]), (1, 0));

    // The invented noon of a day says nothing about the clock.
    let noon = |mut play: PlayRecord| {
        play.at = Stamp::of_day(Date::new(2026, 5, 3));
        play
    };
    let library = self::library();
    let mut exact = noon(live(0));
    exact.at.precision = Precision::Exact;
    import(&library, &[exact]);
    let mut day = noon(ended(0));
    day.at.utc_ms += 1;
    assert_eq!(import(&library, &[day]), (1, 0));
}

/// The end of one play is the start of the next, so every time fits to two of them.
#[test]
fn a_song_on_repeat_keeps_its_number_of_plays() {
    let ends: Vec<_> = (1..=5).map(|n| ended(n * HEARD)).collect();
    for first in [0, HEARD] {
        let lives: Vec<_> = (0..5).map(|n| live(first + n * HEARD)).collect();
        for (one, other) in [(&ends, &lives), (&lives, &ends)] {
            let library = library();
            assert_eq!(import(&library, one), (5, 0));
            // Files do not have to be in order.
            let mut mixed = other.clone();
            mixed.reverse();
            assert_eq!(import(&library, &mixed), (0, 5));
            assert_eq!(import(&library, other), (0, 5));
            assert_eq!(saved(&library).len(), 5);
        }
    }
}

/// Recent plays arrive a few at a time. What was matched once is not free for the next one.
#[test]
fn a_play_answers_for_only_one_other() {
    let library = library();
    import(&library, &[ended(HEARD)]);
    assert_eq!(import(&library, &[live(0)]), (0, 1));
    assert_eq!(import(&library, &[live(HEARD)]), (1, 0));
    assert_eq!(import(&library, &[live(0), live(HEARD)]), (0, 2));

    // Nor is one that arrived with its own time in the same delivery.
    let library = self::library();
    import(&library, &[live(0)]);
    assert_eq!(import(&library, &[live(0), ended(HEARD)]), (1, 1));
}

#[test]
fn the_app_says_how_long_a_song_was_heard() {
    let library = library();
    import(&library, &[ended(HEARD)]);
    let log = wait(library.plays(Moment::from_utc(MORNING, 120))).unwrap();
    assert_eq!(log.plays[0].time, PlayTime::Ended);
    assert_eq!(log.plays[0].heard_ms, Some(200_000));

    // The same way back in, now from a source instead of a file.
    let other = self::library();
    wait(other.keep_plays(&log, Origin::Device)).unwrap();
    assert_eq!(saved(&other)[0].time, "ended");
    assert_eq!(saved(&other)[0].heard_ms, Some(200_000));
}

#[test]
fn a_removed_play_does_not_return_with_its_other_time() {
    let now = Moment::from_utc(MORNING, 120);
    for (first, second) in [(live(0), ended(HEARD)), (ended(HEARD), live(0))] {
        // Removed before the other time arrives, and after it.
        for early in [true, false] {
            let library = library();
            import(&library, std::slice::from_ref(&first));
            if !early {
                import(&library, std::slice::from_ref(&second));
            }
            let id = wait(library.plays(now)).unwrap().plays[0].id.clone();
            wait(library.remove_play(&id, now)).unwrap();
            for play in [&second, &first, &second] {
                let result = wait(library.import(archive(vec![play.clone()]))).unwrap();
                assert_eq!((result.plays, result.already, result.skipped), (0, 0, 1));
            }
            assert_eq!(saved(&library), []);
            // The next repeat is another play.
            assert_eq!(import(&library, &[live(9 * HEARD)]), (1, 0));
        }
    }
}

#[test]
fn a_removal_finds_the_play_on_a_device_that_knows_its_other_time() {
    let now = Moment::from_utc(MORNING, 120);
    // The other device may already know that both are one.
    for both in [false, true] {
        let (here, there) = (library(), library());
        import(&here, &[ended(HEARD)]);
        import(
            &there,
            &[live(0), live(5 * HEARD), play("b", 0, "unknown", None)],
        );
        if both {
            import(&there, &[ended(HEARD)]);
        }
        let id = wait(here.plays(now)).unwrap().plays[0].id.clone();
        wait(here.remove_play(&id, now)).unwrap();
        let removal = wait(here.export()).unwrap();
        for _ in 0..2 {
            wait(there.import(removal.clone())).unwrap();
            let left: Vec<_> = saved(&there).into_iter().map(|p| (p.song, p.at)).collect();
            let kept = [play("b", 0, "unknown", None), live(5 * HEARD)];
            assert_eq!(left, kept.map(|p| (p.song, p.at)));
        }
        // Neither time brings it back.
        for play in [live(0), ended(HEARD)] {
            assert_eq!(import(&there, &[play]), (0, 0));
        }
    }
}

#[test]
fn an_unknown_meaning_is_refused() {
    let bad = archive(vec![play("a", 0, "paused", None)]);
    assert!(matches!(bad.check(), Err(StoreError::Damaged(_))));
}

#[test]
fn nothing_is_saved_for_an_account_without_a_permanent_id() {
    let account = Account {
        source: SourceId::Spotify,
        id: String::new(),
        former: Some("old".into()),
    };
    let engine = Rc::new(MemoryEngine::default());
    let opened = wait(Library::open(engine, account, StorageRules::default()));
    assert_eq!(opened.err(), Some(StoreError::OtherAccount));
}

#[test]
fn a_removal_leaves_similar_plays_alone() {
    let now = Moment::from_utc(MORNING, 120);
    let (here, there) = (library(), library());
    import(&here, &[ended(HEARD)]);
    // The same song at another time, and another song at that time.
    let others = [play("b", 0, "unknown", None), live(5 * HEARD)];
    import(&there, &others);
    let id = wait(here.plays(now)).unwrap().plays[0].id.clone();
    wait(here.remove_play(&id, now)).unwrap();
    wait(there.import(wait(here.export()).unwrap())).unwrap();
    assert_eq!(saved(&there), others);
}

#[test]
fn an_archive_of_the_previous_app_needs_the_older_id() {
    let open = |id: &str, former: &str| {
        let account = Account {
            source: SourceId::Spotify,
            id: id.into(),
            former: Some(former.into()),
        };
        let engine = Rc::new(MemoryEngine::default());
        wait(Library::open(engine, account, StorageRules::default())).unwrap()
    };
    let mut old = Archive::of_previous_app("spotify", "old");
    old.plays = vec![live(0), live(1)];
    old.items = archive(vec![]).items;
    let old = Archive::parse(&old.to_text()).unwrap();
    let mine = wait(open("permanent", "old").import(old.clone())).unwrap();
    // This library has no permission, so it only counts.
    assert_eq!((mine.plays, mine.already, mine.skipped), (0, 0, 2));
    for (id, former) in [("old", "other"), ("other", "other")] {
        let refused = wait(open(id, former).import(old.clone()));
        assert_eq!(refused, Err(StoreError::OtherAccount));
    }
}

#[test]
fn songs_without_a_reliable_id_are_counted_as_skipped() {
    let library = library();
    import(&library, &[live(0)]);
    let mut log = wait(library.plays(Moment::from_utc(MORNING, 120))).unwrap();
    let mut unknown = log.plays[0].clone();
    unknown.track = Rc::new(Track {
        id: format!("{UNVERIFIED}1"),
        ..(*unknown.track).clone()
    });
    let mut new = log.plays[0].clone();
    new.at = Moment::from_utc(MORNING + 1, 120);
    log.plays.extend([unknown, new]);
    let kept = wait(library.keep_plays(&log, Origin::Device)).unwrap();
    assert_eq!((kept.added, kept.already, kept.skipped), (1, 1, 1));
}

const DAY: i64 = 86_400;

/// Counts the plays and notes that were read.
#[derive(Default)]
struct Counting(MemoryEngine, Cell<usize>);
impl Engine for Counting {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        self.0.read(keys)
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        self.0.keys(prefix)
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        Box::pin(async move {
            let found = self.0.scan(prefix).await?;
            self.1.set(self.1.get() + found.len());
            Ok(found)
        })
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        self.0.commit(changes)
    }
}

#[test]
fn new_plays_do_not_read_the_whole_history() {
    let engine = Rc::new(Counting::default());
    let library = library_on(engine.clone());
    let years: Vec<_> = (0..1000).map(|n| live(-n * DAY)).collect();
    assert_eq!(import(&library, &years), (1000, 0));
    let mut log = wait(library.plays(Moment::from_utc(MORNING, 120))).unwrap();
    log.plays.truncate(2);
    engine.1.set(0);
    let kept = wait(library.keep_plays(&log, Origin::Device)).unwrap();
    assert_eq!((kept.added, kept.already), (0, 2));
    assert!((2..=10).contains(&engine.1.get()), "{}", engine.1.get());
}

/// The saved play can lie in another part of the history than the new one, but only a day away.
#[test]
fn a_long_play_is_found_up_to_a_day_away() {
    for start in (0..5).map(|n| n * DAY) {
        for (length, added) in [(DAY - 1, 0), (DAY, 0), (DAY + 1, 1)] {
            for swap in [false, true] {
                let mut pair = [
                    live(start),
                    play("a", start + length, "ended", Some(length)),
                ];
                if swap {
                    pair.reverse();
                }
                let library = library();
                import(&library, &pair[..1]);
                assert_eq!(import(&library, &pair[1..]).0, added, "{start} {length}");
            }
        }
    }
}
