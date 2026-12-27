//! Several devices with the same account, and one place in the middle where they meet. Every name
//! and number in here is invented.

use analytify_core::{Account, Moment, Retention, SourceId, StorageRules};
use analytify_storage::*;
use std::rc::Rc;

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("these engines answer at once"),
    }
}

const RULES: StorageRules = StorageRules {
    song_rankings: Retention::Unlimited,
    artist_rankings: Retention::Unlimited,
    plays: Retention::Unlimited,
    playlists: Retention::Denied,
};

/// 3 May 2026, 10:00 UTC
const START: i64 = 1_777_802_400_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn library() -> Library {
    library_on(Rc::default())
}

fn library_on(engine: Rc<MemoryEngine>) -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: "me".into(),
        former: None,
    };
    wait(Library::open(engine, account, RULES)).unwrap()
}

fn stamp(utc_ms: i64) -> Stamp {
    Moment::from_utc(utc_ms, 0).into()
}

fn play(song: &str, utc_ms: i64) -> PlayRecord {
    PlayRecord {
        at: stamp(utc_ms),
        song: song.into(),
        ..Default::default()
    }
}

fn ranking(utc_ms: i64, songs: &[&str]) -> RankingRecord {
    RankingRecord {
        list: "songs".into(),
        period: "4-weeks".into(),
        at: stamp(utc_ms),
        completeness: "complete".into(),
        basis: "reported".into(),
        origin: Origin::Device,
        entries: songs.iter().map(|id| id.to_string()).collect(),
    }
}

/// An archive with a description for every song in it.
fn archive(plays: Vec<PlayRecord>, rankings: Vec<RankingRecord>) -> Archive {
    let mut archive = Archive::new("spotify", "me");
    let mut ids: Vec<_> = plays.iter().map(|play| play.song.clone()).collect();
    ids.extend(rankings.iter().flat_map(|list| list.entries.clone()));
    ids.sort();
    ids.dedup();
    let items = ids.into_iter().flat_map(|id| {
        let album = format!("album-{id}");
        let title = format!("Song {id}");
        let song = SongRecord {
            id,
            title,
            album: Some(album.clone()),
            ..Default::default()
        };
        let album = AlbumRecord {
            id: album,
            title: "Nordwind".into(),
            ..Default::default()
        };
        [Item::Song(song), Item::Album(album)]
    });
    archive.items = items.collect();
    archive.plays = plays;
    archive.rankings = rankings;
    archive
}

fn with(plays: Vec<PlayRecord>, rankings: Vec<RankingRecord>) -> Library {
    let library = library();
    wait(library.import(archive(plays, rankings))).unwrap();
    library
}

/// Brings both to the same state and returns how many parts had to travel.
fn meet(device: &Library, centre: &Library) -> usize {
    let (here, there) = (wait(device.marks()).unwrap(), wait(centre.marks()).unwrap());
    let names = differing(&here, &there);
    for name in &names {
        wait(centre.import(wait(device.part(name)).unwrap())).unwrap();
        wait(device.import(wait(centre.part(name)).unwrap())).unwrap();
    }
    names.len()
}

fn times(library: &Library) -> Vec<i64> {
    let plays = wait(library.export()).unwrap().plays;
    plays.iter().map(|play| play.at.utc_ms).collect()
}

fn lists(library: &Library) -> Vec<i64> {
    let rankings = wait(library.export()).unwrap().rankings;
    rankings.iter().map(|list| list.at.utc_ms).collect()
}

fn recorded(from: i64, to: i64, result: &str) -> CoverageRecord {
    CoverageRecord {
        from: stamp(from),
        to: stamp(to),
        result: result.into(),
    }
}

#[test]
fn a_library_is_marked_month_by_month() {
    let empty = library();
    assert!(wait(empty.marks()).unwrap().is_empty());
    let both = with(
        vec![play("a", START), play("a", START + 40 * DAY)],
        vec![ranking(START, &["a"])],
    );
    let names: Vec<_> = wait(both.marks()).unwrap().into_keys().collect();
    assert_eq!(names, ["2026-05", "2026-06"]);
    let may = wait(both.part("2026-05")).unwrap();
    assert_eq!((may.plays.len(), may.rankings.len()), (1, 1));
    // It stands on its own, with the names of the song and its album and of nothing else.
    assert_eq!(may.check(), Ok(()));
    assert_eq!(may.items.len(), 2);
    let june = wait(both.part("2026-06")).unwrap();
    assert_eq!((june.plays.len(), june.rankings.len()), (1, 0));
    assert!(wait(both.part("2026-07")).unwrap().plays.is_empty());
    for bad in ["", "2026", "2026-13", "play/"] {
        assert!(wait(both.part(bad)).is_err(), "{bad}");
    }
}

#[test]
fn a_month_ends_with_its_last_moment() {
    // 1 June 2026, 00:00 UTC
    let june = 1_780_272_000_000;
    let library = with(
        vec![play("a", june - 1), play("a", june)],
        vec![ranking(june - 1, &["a"]), ranking(june, &["b"])],
    );
    for (name, at) in [("2026-05", june - 1), ("2026-06", june)] {
        let part = wait(library.part(name)).unwrap();
        assert_eq!((part.plays.len(), part.rankings.len()), (1, 1), "{name}");
        assert_eq!(part.plays[0].at.utc_ms, at);
        assert_eq!(part.rankings[0].at.utc_ms, at);
    }
}

/// The local day of a list can lie in another month than its moment.
#[test]
fn a_list_from_far_away_is_in_the_same_month_everywhere() {
    let june = 1_780_272_000_000;
    for (at, offset, name) in [
        (june - HOUR, 840, "2026-05"),
        (june + HOUR, -720, "2026-06"),
    ] {
        let mut far = ranking(at, &["a"]);
        far.at.offset_minutes = offset;
        let far = with(vec![], vec![far]);
        let names: Vec<_> = wait(far.marks()).unwrap().into_keys().collect();
        assert_eq!(names, [name]);
        assert_eq!(wait(far.part(name)).unwrap().rankings.len(), 1);
        // Another device may have saved the same moment with its own clock.
        let near = with(vec![], vec![ranking(at, &["a"])]);
        assert_eq!(wait(near.marks()), wait(far.marks()));
    }
}

#[test]
fn the_marks_show_every_difference_that_matters() {
    let same = || with(vec![play("a", START)], vec![ranking(START, &["a", "b"])]);
    let marks = |library: &Library| wait(library.marks()).unwrap();
    assert_eq!(marks(&same()), marks(&same()));
    let mut named = play("a", START);
    named.service = Some("spotify".into());
    let mut yearly = ranking(START, &["a", "b"]);
    yearly.period = "1-year".into();
    let others = [
        with(vec![play("b", START)], vec![ranking(START, &["a", "b"])]),
        with(
            vec![play("a", START + 1)],
            vec![ranking(START, &["a", "b"])],
        ),
        with(vec![named], vec![ranking(START, &["a", "b"])]),
        with(vec![play("a", START)], vec![ranking(START, &["b", "a"])]),
        with(
            vec![play("a", START)],
            vec![ranking(START + 1, &["a", "b"])],
        ),
        with(vec![play("a", START)], vec![yearly]),
        with(vec![play("a", START)], vec![]),
    ];
    for (number, other) in others.iter().enumerate() {
        assert_ne!(marks(&same()), marks(other), "{number}");
    }
}

#[test]
fn three_devices_end_up_with_the_same_music() {
    let centre = library();
    let devices = [
        with(vec![play("a", START), play("b", START + HOUR)], vec![]),
        with(
            vec![play("b", START + HOUR), play("a", START + 40 * DAY)],
            vec![ranking(START, &["a", "b"])],
        ),
        library(),
    ];
    // Any order works, and one more round reaches those who came first.
    for round in [[0, 1, 2], [2, 0, 1]] {
        for number in round {
            meet(&devices[number], &centre);
        }
    }
    let expected = wait(centre.export()).unwrap();
    assert_eq!(times(&centre), [START, START + HOUR, START + 40 * DAY]);
    for device in &devices {
        assert_eq!(wait(device.export()).unwrap(), expected);
        assert_eq!(meet(device, &centre), 0);
    }
}

#[test]
fn an_interrupted_exchange_goes_on_without_doubles() {
    let centre = library();
    let device = with(
        vec![
            play("a", START),
            play("a", START + 4 * 60_000),
            play("a", START + 40 * DAY),
        ],
        vec![],
    );
    // The first part arrived, the answer to it did not.
    wait(centre.import(wait(device.part("2026-05")).unwrap())).unwrap();
    assert_eq!(meet(&device, &centre), 1);
    assert_eq!(times(&centre), times(&device));
    assert_eq!(times(&centre).len(), 3);
}

#[test]
fn what_one_device_removed_does_not_come_back_from_another() {
    let centre = library();
    let all = || {
        with(
            vec![play("a", START), play("b", START + HOUR)],
            vec![ranking(START, &["a"]), ranking(START + DAY, &["b"])],
        )
    };
    let (here, old) = (all(), all());
    meet(&here, &centre);
    let now = Moment::from_utc(START + 2 * DAY, 0);
    let id = wait(here.plays(now)).unwrap().plays[1].id.clone();
    wait(here.remove_play(&id, now)).unwrap();
    let day = Moment::from_utc(START, 0).date;
    wait(here.remove_day(List::Songs, analytify_core::Period::FourWeeks, day, now)).unwrap();
    // The other device was away the whole time and still has both.
    for device in [&here, &old, &here] {
        meet(device, &centre);
    }
    for library in [&here, &old, &centre] {
        assert_eq!(times(library), [START + HOUR]);
        assert_eq!(lists(library), [START + DAY]);
        assert_eq!(meet(library, &centre), 0);
    }
}

#[test]
fn two_different_lists_of_one_day_both_stay() {
    let centre = library();
    let one = with(vec![], vec![ranking(START, &["a", "b"])]);
    let two = with(
        vec![],
        vec![ranking(START, &["b", "a"]), ranking(START + HOUR, &["a"])],
    );
    for device in [&one, &two, &one] {
        meet(device, &centre);
    }
    for library in [&one, &two, &centre] {
        assert_eq!(lists(library), [START, START, START + HOUR]);
    }
}

/// Every device keeps the first and the last of many equal lists. Together they must not keep more.
#[test]
fn equal_lists_of_a_day_do_not_pile_up() {
    let centre = library();
    let devices = [library(), library()];
    for round in 0..6 {
        let device = &devices[round as usize % 2];
        let list = ranking(START + round * HOUR, &["a", "b"]);
        wait(device.import(archive(vec![], vec![list]))).unwrap();
        meet(device, &centre);
    }
    for device in &devices {
        meet(device, &centre);
        assert_eq!(meet(device, &centre), 0);
        assert_eq!(lists(device), [START, START + 5 * HOUR]);
    }
    assert_eq!(lists(&centre), [START, START + 5 * HOUR]);
}

#[test]
fn only_equal_lists_between_equal_ones_are_left_out() {
    let mut partial = ranking(START + HOUR, &["a"]);
    partial.completeness = "partial".into();
    let mut counted = ranking(START + 2 * HOUR, &["a"]);
    counted.basis = "calculated".into();
    let other = ranking(START + 3 * HOUR, &["b"]);
    let tomorrow = ranking(START + DAY, &["a"]);
    let first = ranking(START, &["a"]);
    let last = ranking(START + 4 * HOUR, &["a"]);
    let all = vec![
        first.clone(),
        partial,
        counted,
        other,
        last.clone(),
        tomorrow,
    ];
    assert_eq!(lists(&with(vec![], all.clone())).len(), 6);

    // What is counted apart does not stand in between.
    let between = ranking(START + 2 * HOUR + 1, &["a"]);
    let library = with(vec![], vec![first, all[2].clone(), last]);
    let added = wait(library.import(archive(vec![], vec![between.clone()]))).unwrap();
    assert_eq!((added.rankings, added.already), (0, 1));
    assert_eq!(lists(&library).len(), 3);
    assert!(!lists(&library).contains(&between.at.utc_ms));
}

#[test]
fn a_list_that_changed_only_once_is_kept_from_both_sides() {
    let lists_of = |entries: [&str; 3]| {
        let hours = entries.iter().zip(0..);
        let all = hours.map(|(id, hour)| ranking(START + hour * HOUR, &[id]));
        lists(&with(vec![], all.collect())).len()
    };
    assert_eq!(lists_of(["a", "a", "b"]), 3);
    assert_eq!(lists_of(["b", "a", "a"]), 3);
    assert_eq!(lists_of(["a", "a", "a"]), 2);
}

#[test]
fn a_month_travels_although_a_name_got_lost() {
    let engine: Rc<MemoryEngine> = Rc::default();
    let device = library_on(engine.clone());
    let mut mixed = archive(vec![play("a", START)], vec![ranking(START, &["b"])]);
    let mut artists = ranking(START, &["mira"]);
    artists.list = "artists".into();
    mixed.rankings.push(artists);
    mixed.items.push(Item::Artist(ArtistRecord {
        id: "mira".into(),
        name: "Mira Vale".into(),
        ..Default::default()
    }));
    wait(device.import(mixed)).unwrap();
    let keys = wait(engine.keys(String::new())).unwrap().into_iter();
    let lost = keys.filter(|key| key.contains("item/") && !key.ends_with("/b"));
    wait(engine.commit(lost.map(Change::Remove).collect())).unwrap();

    let part = wait(device.part("2026-05")).unwrap();
    assert_eq!(part.check(), Ok(()));
    let names = part.items.iter().map(|item| match item {
        Item::Song(song) => (song.id.as_str(), song.title.as_str()),
        Item::Artist(artist) => (artist.id.as_str(), artist.name.as_str()),
        Item::Album(album) => panic!("{album:?} is not known any more"),
    });
    let names: Vec<_> = names.collect();
    assert_eq!(names, [("a", "a"), ("b", "Song b"), ("mira", "mira")]);
}

#[test]
fn a_play_with_two_times_stays_one_play() {
    let centre = library();
    let play = |at, time: &str| PlayRecord {
        time: time.into(),
        heard_ms: Some(180_000),
        ..play("a", at)
    };
    // It begins in May and ends in June.
    let june = 1_780_272_000_000;
    let one = with(vec![play(june - 60_000, "started")], vec![]);
    let two = with(vec![play(june + 120_000, "ended")], vec![]);
    // That it is the same one shows only after both have travelled, so this takes one more round.
    for device in [&one, &two, &two, &one] {
        meet(device, &centre);
    }
    for library in [&one, &two, &centre] {
        assert_eq!(times(library).len(), 1);
        assert_eq!(meet(library, &centre), 0);
    }
}

#[test]
fn recorded_times_and_gaps_are_shared() {
    let centre = library();
    let ranges = |ranges: Vec<CoverageRecord>| {
        let library = library();
        let mut archive = Archive::new("spotify", "me");
        archive.coverage = ranges;
        wait(library.import(archive)).unwrap();
        library
    };
    let one = ranges(vec![recorded(START, START + 9 * HOUR, "gap")]);
    let two = ranges(vec![recorded(START + HOUR, START + 2 * HOUR, "recorded")]);
    assert_eq!(wait(one.marks()).unwrap().len(), 1);
    assert_ne!(wait(one.marks()), wait(two.marks()));
    for device in [&one, &two, &one] {
        meet(device, &centre);
    }
    let expected = wait(centre.export()).unwrap().coverage;
    assert_eq!(expected.len(), 3);
    for device in [&one, &two] {
        assert_eq!(wait(device.export()).unwrap().coverage, expected);
        assert_eq!(meet(device, &centre), 0);
    }
}

#[test]
fn only_parts_that_differ_have_to_travel() {
    let marks = |pairs: &[(&str, &str)]| {
        let pairs = pairs.iter().map(|(a, b)| (a.to_string(), b.to_string()));
        pairs.collect::<std::collections::BTreeMap<_, _>>()
    };
    let here = marks(&[("a", "1"), ("b", "1"), ("c", "1")]);
    let there = marks(&[("b", "1"), ("c", "2"), ("d", "1")]);
    assert_eq!(differing(&here, &there), ["a", "c", "d"]);
    assert!(differing(&here, &here).is_empty());
}

/// Whoever sends one month under the name of another should not get away with it.
#[test]
fn a_part_can_be_told_from_everything_else() {
    let next = START + 40 * DAY;
    let removal = DeletionRecord {
        record: format!("play/{:016x}/a", (START as u64) ^ (1 << 63)),
        ..Default::default()
    };
    let mut kinds = [
        archive(vec![play("a", START)], vec![]),
        archive(vec![], vec![ranking(START, &["a"])]),
        archive(vec![], vec![]),
    ];
    kinds[2].deleted.push(removal);
    for kind in &kinds {
        assert!(kind.is_only("2026-05"));
        for other in ["2026-04", "2026-06", "times", ""] {
            assert!(!kind.is_only(other), "{other}");
        }
    }
    let mut times = archive(vec![], vec![]);
    assert!(times.is_only("times") && times.is_only("2026-05"));
    times.coverage.push(recorded(START, next, "recorded"));
    assert!(times.is_only("times") && !times.is_only("2026-05"));
    // Its first time decides, as it does when a part is cut out.
    let june = 1_780_272_000_000;
    let twin = PlayRecord {
        twin_ms: Some(june - 1),
        ..play("a", june)
    };
    assert!(archive(vec![twin], vec![]).is_only("2026-05"));
    // What a library cuts out always fits.
    let library = with(
        vec![play("a", START), play("a", next)],
        vec![ranking(START, &["a"])],
    );
    for name in wait(library.marks()).unwrap().keys() {
        assert!(wait(library.part(name)).unwrap().is_only(name));
    }
}
