//! What the app can rely on. Every name and number in here is invented.

use analytify_core::*;
use analytify_storage::*;
use std::{rc::Rc, time::Duration};

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("these engines answer at once"),
    }
}

const ALLOWED: StorageRules = StorageRules {
    song_rankings: Retention::Unlimited,
    artist_rankings: Retention::Unlimited,
    plays: Retention::Unlimited,
    playlists: Retention::Denied,
};

fn account(id: &str) -> Account {
    Account {
        source: SourceId::Spotify,
        id: id.into(),
        former: None,
    }
}

fn library_on(engine: &Rc<MemoryEngine>, id: &str, rules: StorageRules) -> Library {
    wait(Library::open(engine.clone(), account(id), rules)).unwrap()
}

fn library() -> Library {
    library_on(&Rc::default(), "me", ALLOWED)
}

fn at(day: u32, hour: u16) -> Moment {
    Moment::new(Date::new(2026, 5, day), hour, 0)
}

fn track(id: &str) -> Rc<Track> {
    Rc::new(Track {
        id: id.into(),
        title: format!("Song {id}"),
        artists: vec![
            ArtistRef {
                id: "mira".into(),
                name: "Mira Vale".into(),
            },
            ArtistRef {
                id: "tom".into(),
                name: "Tom Ufer".into(),
            },
        ],
        album: Rc::new(Album {
            id: format!("album-{id}"),
            title: format!("Album {id}"),
            artist: "Mira Vale".into(),
            released: Some(Date::new(2024, 2, 29)),
            total: Some(9),
            art: Art {
                image: Some("https://example.org/a.jpg".into()),
                seed: Art::from_text(&format!("Album {id}")).seed,
            },
            url: Some("https://example.org/album".into()),
        }),
        seconds: 215,
        explicit: true,
        url: Some("https://example.org/song".into()),
        isrc: None,
    })
}

fn ranking(captured: Moment, ids: &[&str]) -> Ranking<Track> {
    Ranking {
        period: Period::FourWeeks,
        captured,
        source: SourceId::Spotify,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries: ids.iter().map(|id| track(id)).collect(),
    }
}

fn play(id: &str, at: Moment) -> Play {
    Play {
        source: SourceId::Spotify,
        id: "local".into(),
        track: track(id),
        at,
        time: PlayTime::Unknown,
        heard_ms: None,
        service: None,
    }
}

fn range(start: Moment, end: Moment, result: CoverageResult) -> Coverage {
    Coverage {
        source: SourceId::Spotify,
        start,
        end,
        result,
    }
}

fn songs_of(library: &Library, day: u32) -> Vec<String> {
    let found = wait(library.songs(Period::FourWeeks, Date::new(2026, 5, day))).unwrap();
    let entries = found.map(|r| r.entries).unwrap_or_default();
    entries.iter().map(|t| t.id.clone()).collect()
}

fn keep(library: &Library, ranking: &Ranking<Track>) -> Kept {
    wait(library.keep_songs(ranking, Origin::Device)).unwrap()
}

#[test]
fn a_saved_ranking_comes_back_with_every_detail() {
    let library = library();
    let mut now = ranking(at(3, 20), &["a", "b", "c"]);
    now.completeness = Completeness::Partial;
    assert_eq!(keep(&library, &now), Kept::Saved);
    let day = now.captured.date;
    assert_eq!(wait(library.songs(now.period, day)).unwrap(), Some(now));
    assert_eq!(wait(library.songs(Period::OneYear, day)).unwrap(), None);
    assert_eq!(wait(library.artists(Period::FourWeeks, day)).unwrap(), None);
}

#[test]
fn artists_keep_the_difference_between_no_genres_and_no_answer() {
    let library = library();
    let artist = |id: &str, genres| {
        Rc::new(Artist {
            id: id.into(),
            name: format!("Artist {id}"),
            genres,
            art: Art {
                image: None,
                seed: Art::from_text(&format!("Artist {id}")).seed,
            },
            url: None,
        })
    };
    let now = Ranking {
        period: Period::OneYear,
        captured: at(3, 9),
        source: SourceId::Spotify,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries: vec![artist("x", None), artist("y", Some(vec![]))],
    };
    assert_eq!(
        wait(library.keep_artists(&now, Origin::Device)).unwrap(),
        Kept::Saved
    );
    let saved = wait(library.artists(Period::OneYear, now.captured.date)).unwrap();
    assert_eq!(saved, Some(now));
}

#[test]
fn a_day_shows_its_last_list_and_the_earlier_ones_stay_in_the_export() {
    let library = library();
    assert_eq!(keep(&library, &ranking(at(3, 8), &["a", "b"])), Kept::Saved);
    assert_eq!(
        keep(&library, &ranking(at(3, 8), &["a", "b"])),
        Kept::Already
    );
    assert_eq!(
        keep(&library, &ranking(at(3, 20), &["b", "a"])),
        Kept::Saved
    );
    // Collected later, but it is from earlier in the day.
    assert_eq!(keep(&library, &ranking(at(3, 12), &["c"])), Kept::Saved);
    assert_eq!(keep(&library, &ranking(at(5, 12), &["c"])), Kept::Saved);
    assert_eq!(songs_of(&library, 3), ["b", "a"]);
    assert_eq!(
        wait(library.days(List::Songs, Period::FourWeeks)).unwrap(),
        [Date::new(2026, 5, 3), Date::new(2026, 5, 5)]
    );
    assert_eq!(wait(library.export()).unwrap().rankings.len(), 4);
}

#[test]
fn a_calculated_list_never_covers_what_the_source_reported() {
    let library = library();
    let mut own = ranking(at(3, 22), &["b"]);
    own.basis = Basis::Calculated;
    keep(&library, &ranking(at(3, 8), &["a"]));
    assert_eq!(keep(&library, &own), Kept::Saved);
    assert_eq!(songs_of(&library, 3), ["a"]);
}

#[test]
fn an_empty_answer_is_not_a_ranking() {
    let library = library();
    assert_eq!(keep(&library, &ranking(at(3, 8), &[])), Kept::Empty);
    assert!(wait(library.export()).unwrap().rankings.is_empty());
}

#[test]
fn nothing_is_saved_without_permission() {
    let engine = Rc::new(MemoryEngine::default());
    let library = library_on(&engine, "me", StorageRules::default());
    assert_eq!(keep(&library, &ranking(at(3, 8), &["a"])), Kept::NotAllowed);
    let log = PlayLog::new(vec![play("a", at(3, 8))], vec![], at(3, 9));
    let kept = wait(library.keep_plays(&log, Origin::Device)).unwrap();
    assert_eq!((kept.added, kept.skipped), (0, 1));
    assert_eq!(wait(engine.keys(String::new())).unwrap(), [""; 0]);
}

#[test]
fn accounts_never_see_each_other() {
    let engine = Rc::new(MemoryEngine::default());
    let mine = library_on(&engine, "me", ALLOWED);
    // Both IDs share a beginning, which is where prefixes go wrong.
    let other = library_on(&engine, "me2", ALLOWED);
    keep(&mine, &ranking(at(3, 8), &["a"]));
    keep(&other, &ranking(at(3, 8), &["b"]));
    assert_eq!(songs_of(&mine, 3), ["a"]);
    wait(mine.clear()).unwrap();
    assert!(songs_of(&mine, 3).is_empty());
    assert_eq!(songs_of(&other, 3), ["b"]);
    let archive = wait(other.export()).unwrap();
    assert_eq!(wait(mine.import(archive)), Err(StoreError::OtherAccount));
}

#[test]
fn a_play_counts_once_however_often_it_arrives() {
    let library = library();
    let (a, b) = (play("a", at(3, 8)), play("b", at(3, 8)));
    let again = play("a", at(3, 9));
    let log = |plays| PlayLog::new(plays, vec![], at(3, 10));
    let first = wait(library.keep_plays(&log(vec![a.clone(), b]), Origin::Device)).unwrap();
    assert_eq!((first.added, first.already), (2, 0));
    // The device has moved to another time zone. It is still the same instant.
    let mut moved = a;
    moved.at = Moment::from_utc(moved.at.utc_ms, 540);
    let second = wait(library.keep_plays(&log(vec![moved, again]), Origin::Server)).unwrap();
    assert_eq!((second.added, second.already), (1, 1));
    let saved = wait(library.plays(at(4, 0))).unwrap();
    let ids: Vec<_> = saved.plays.iter().map(|p| p.track.id.as_str()).collect();
    assert_eq!(ids[0], "a");
    assert_eq!(ids.len(), 3);
    assert_eq!(saved.plays[0].track, track("a"));
    assert_eq!(saved.updated, at(4, 0));
}

#[test]
fn a_song_without_a_reliable_id_is_not_saved() {
    let library = library();
    let log = PlayLog::new(vec![play("unverified-1", at(3, 8))], vec![], at(3, 9));
    let kept = wait(library.keep_plays(&log, Origin::Device)).unwrap();
    assert_eq!((kept.added, kept.skipped), (0, 1));
    // One of them would leave a hole in the list, so the whole list is not kept.
    let kept = keep(&library, &ranking(at(3, 8), &["a", "unverified-1"]));
    assert_eq!(kept, Kept::Unverified);
}

#[test]
fn what_was_recorded_once_is_never_a_gap_again() {
    let library = library();
    let keep = |start, end, result| {
        let log = PlayLog::new(vec![], vec![range(start, end, result)], end);
        wait(library.keep_plays(&log, Origin::Device)).unwrap();
    };
    keep(at(3, 0), at(5, 0), CoverageResult::Recorded);
    keep(at(4, 0), at(9, 0), CoverageResult::Gap);
    assert_eq!(
        wait(library.coverage()).unwrap(),
        [
            range(at(3, 0), at(5, 0), CoverageResult::Recorded),
            range(at(5, 0), at(9, 0), CoverageResult::Gap),
        ]
    );
}

#[test]
fn removed_records_stay_removed() {
    let library = library();
    let list = ranking(at(3, 8), &["a"]);
    let log = PlayLog::new(
        vec![play("a", at(3, 8)), play("b", at(3, 9))],
        vec![],
        at(3, 10),
    );
    keep(&library, &list);
    wait(library.keep_plays(&log, Origin::Device)).unwrap();
    let before = wait(library.export()).unwrap();

    let id = wait(library.plays(at(4, 0))).unwrap().plays[0].id.clone();
    wait(library.remove_play(&id, at(4, 0))).unwrap();
    let left = wait(library.plays(at(4, 0))).unwrap().plays;
    assert_eq!((left.len(), left[0].track.id.as_str()), (1, "a"));
    let day = Date::new(2026, 5, 3);
    wait(library.remove_day(List::Songs, Period::FourWeeks, day, at(4, 0))).unwrap();

    assert_eq!(keep(&library, &list), Kept::Removed);
    let again = wait(library.keep_plays(&log, Origin::Server)).unwrap();
    assert_eq!((again.added, again.already, again.skipped), (0, 1, 1));
    let imported = wait(library.import(before)).unwrap();
    assert_eq!(
        (imported.rankings, imported.plays, imported.skipped),
        (0, 0, 2)
    );
    assert!(songs_of(&library, 3).is_empty());
    assert_eq!(wait(library.plays(at(4, 0))).unwrap().plays.len(), 1);
}

#[test]
fn removals_reach_other_devices_and_touch_nothing_else() {
    let (here, there) = (library(), library());
    let list = ranking(at(3, 8), &["a"]);
    keep(&here, &list);
    keep(&there, &list);
    keep(&there, &ranking(at(4, 8), &["b"]));
    let day = Date::new(2026, 5, 3);
    wait(here.remove_day(List::Songs, Period::FourWeeks, day, at(4, 0))).unwrap();
    let mut archive = wait(here.export()).unwrap();
    for bad in [
        "item/song/b",
        "coverage/play",
        "",
        "ranking/",
        "x/2026-05-04/y/z",
    ] {
        archive.deleted.push(DeletionRecord {
            record: bad.into(),
            ..Default::default()
        });
    }
    wait(there.import(archive)).unwrap();
    assert!(songs_of(&there, 3).is_empty());
    assert_eq!(songs_of(&there, 4), ["b"]);
    assert_eq!(described(&there), ["album-b", "b"]);
    assert_eq!(wait(there.export()).unwrap().deleted.len(), 1);
    let left = wait(there.songs(Period::FourWeeks, Date::new(2026, 5, 4))).unwrap();
    assert_eq!(left.unwrap().entries[0].title, "Song b");
}

#[test]
fn records_go_when_their_time_is_over() {
    let engine = Rc::new(MemoryEngine::default());
    let free = library_on(&engine, "me", ALLOWED);
    for day in [1, 9] {
        keep(&free, &ranking(at(day, 0), &["a"]));
        let log = PlayLog::new(vec![play("a", at(day, 0))], vec![], at(day, 0));
        wait(free.keep_plays(&log, Origin::Device)).unwrap();
    }
    assert_eq!(wait(free.forget_expired(at(30, 0))).unwrap(), 0);
    let week = Retention::Limited(Duration::from_secs(7 * 86_400));
    let limited = StorageRules {
        song_rankings: week,
        ..ALLOWED
    };
    let limited = library_on(&engine, "me", limited);
    // Exactly seven days is still allowed.
    assert_eq!(wait(limited.forget_expired(at(8, 0))).unwrap(), 0);
    assert_eq!(wait(limited.forget_expired(at(10, 0))).unwrap(), 1);
    assert_eq!(songs_of(&limited, 9), ["a"]);
    assert_eq!(wait(limited.plays(at(10, 0))).unwrap().plays.len(), 2);
    let none = library_on(&engine, "me", StorageRules::default());
    assert_eq!(wait(none.forget_expired(at(10, 0))).unwrap(), 3);
}

#[test]
fn an_export_moves_everything_and_can_be_imported_twice() {
    let here = library();
    keep(&here, &ranking(at(3, 8), &["a", "b"]));
    let covered = range(at(3, 0), at(3, 10), CoverageResult::Recorded);
    let log = PlayLog::new(vec![play("c", at(3, 8))], vec![covered], at(3, 10));
    wait(here.keep_plays(&log, Origin::Server)).unwrap();
    let exported = wait(here.export()).unwrap();
    assert_eq!(exported.coverage.len(), 1);
    let text = exported.to_text();

    let there = library();
    let first = wait(there.import(Archive::parse(&text).unwrap())).unwrap();
    assert_eq!((first.rankings, first.plays, first.already), (1, 1, 0));
    assert_eq!(wait(there.export()).unwrap().to_text(), text);
    let second = wait(there.import(Archive::parse(&text).unwrap())).unwrap();
    assert_eq!((second.rankings, second.plays, second.already), (0, 0, 2));
    assert_eq!(wait(there.export()).unwrap().to_text(), text);
}

#[test]
fn an_import_completes_descriptions_but_never_brings_old_names_back() {
    let (old, here) = (library(), library());
    keep(&old, &ranking(at(1, 8), &["a"]));
    let mut archive = wait(old.export()).unwrap();
    for item in &mut archive.items {
        if let Item::Song(song) = item {
            song.title = "Old name".into();
            song.isrc = Some("XX1".into());
        }
    }
    archive.items.push(Item::Album(AlbumRecord {
        id: "nobody-needs-this".into(),
        ..Default::default()
    }));
    keep(&here, &ranking(at(3, 8), &["a"]));
    let before = wait(here.export()).unwrap().items.len();
    wait(here.import(archive)).unwrap();
    let songs = wait(here.export()).unwrap().items;
    assert_eq!(songs.len(), before);
    let song = songs.iter().find_map(|item| match item {
        Item::Song(song) => Some((song.title.as_str(), song.isrc.as_deref())),
        _ => None,
    });
    assert_eq!(song, Some(("Song a", Some("XX1"))));
}

#[test]
fn a_new_name_replaces_the_old_one_everywhere() {
    let library = library();
    let mut old = ranking(at(1, 8), &["a"]);
    Rc::make_mut(&mut old.entries[0]).title = "Old name".into();
    keep(&library, &old);
    keep(&library, &ranking(at(3, 8), &["a"]));
    let first = wait(library.songs(Period::FourWeeks, Date::new(2026, 5, 1))).unwrap();
    assert_eq!(first.unwrap().entries[0].title, "Song a");
}

#[test]
fn the_first_record_notes_the_format() {
    let engine = Rc::new(MemoryEngine::default());
    let library = library_on(&engine, "me", ALLOWED);
    let format = || wait(engine.read(vec!["format".into()])).unwrap();
    assert_eq!(format(), [None]);
    keep(&library, &ranking(at(3, 8), &["a"]));
    assert_eq!(format(), [Some("1".into())]);
}

#[test]
fn a_lost_description_does_not_hide_the_list() {
    let engine = Rc::new(MemoryEngine::default());
    let library = library_on(&engine, "me", ALLOWED);
    keep(&library, &ranking(at(3, 8), &["a", "b"]));
    let artist = Artist {
        id: "mira".into(),
        name: "Mira Vale".into(),
        genres: None,
        art: Art::default(),
        url: None,
    };
    let artists = Ranking {
        period: Period::FourWeeks,
        captured: at(3, 8),
        source: SourceId::Spotify,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries: vec![Rc::new(artist)],
    };
    wait(library.keep_artists(&artists, Origin::Device)).unwrap();
    let keys = wait(engine.keys(String::new())).unwrap();
    let lost = keys.into_iter().filter(|key| key.contains("/item/"));
    wait(engine.commit(lost.map(Change::Remove).collect())).unwrap();

    let day = Date::new(2026, 5, 3);
    let songs = wait(library.songs(Period::FourWeeks, day))
        .unwrap()
        .unwrap();
    let shown: Vec<_> = songs.entries.iter().map(|t| (&*t.id, &*t.title)).collect();
    assert_eq!(shown, [("a", "a"), ("b", "b")]);
    let artists = wait(library.artists(Period::FourWeeks, day))
        .unwrap()
        .unwrap();
    let artist = &artists.entries[0];
    assert_eq!((&*artist.id, &*artist.name), ("mira", "mira"));
}

#[test]
fn a_bad_archive_changes_nothing() {
    let here = library();
    keep(&here, &ranking(at(3, 8), &["a", "b"]));
    let good = wait(here.export()).unwrap();
    type Edit = fn(&mut Archive);
    let edits: [Edit; 6] = [
        |a| a.rankings[0].list = "albums".into(),
        |a| a.rankings[0].period = "forever".into(),
        |a| a.rankings[0].entries.clear(),
        |a| a.rankings[0].entries[1] = "a".into(),
        |a| a.items.clear(),
        |a| a.source = "radio".into(),
    ];
    for (index, edit) in edits.into_iter().enumerate() {
        let mut bad = good.clone();
        edit(&mut bad);
        assert!(Archive::parse(&bad.to_text()).is_err(), "edit {index}");
        let there = library();
        assert!(wait(there.import(bad)).is_err(), "edit {index}");
        assert!(wait(there.export()).unwrap().items.is_empty());
    }
    assert!(Archive::parse("{}").is_err());
    assert!(Archive::parse(&good.to_text()[..90]).is_err());
    let newer = good.to_text().replace("\"version\":1", "\"version\":2");
    assert_eq!(Archive::parse(&newer), Err(StoreError::Newer));
}

#[test]
fn data_from_a_newer_app_is_left_alone() {
    let engine = Rc::new(MemoryEngine::default());
    wait(engine.commit(vec![Change::Put("format".into(), "2".into())])).unwrap();
    let opened = wait(Library::open(engine, account("me"), ALLOWED));
    assert_eq!(opened.err(), Some(StoreError::Newer));
}

/// This file was written by the first version and is never regenerated. If this test fails,
/// people can no longer read what they saved.
#[test]
fn the_first_archive_stays_readable() {
    let text = include_str!("fixtures/archive-1.json");
    let library = library();
    let imported = wait(library.import(Archive::parse(text).unwrap())).unwrap();
    assert_eq!((imported.rankings, imported.plays), (2, 2));
    assert_eq!(songs_of(&library, 3), ["a", "b"]);
    let log = wait(library.plays(at(4, 0))).unwrap();
    assert_eq!(log.plays[0].track.title, "Uferlicht");
    assert_eq!(log.plays[0].track.album.title, "Nordwind");
    assert_eq!(log.coverage.len(), 2);
    let artists = wait(library.artists(Period::OneYear, Date::new(2026, 5, 3))).unwrap();
    assert_eq!(artists.unwrap().entries[0].name, "Mira Vale");
}

#[test]
fn a_late_arrival_does_not_change_the_end_of_the_day() {
    let engine = Rc::new(MemoryEngine::default());
    let library = library_on(&engine, "me", ALLOWED);
    for hour in [8, 14, 20] {
        keep(&library, &ranking(at(3, hour), &["a"]));
    }
    // The same list all day needs its first and its last time, and nothing in between.
    assert_eq!(wait(library.export()).unwrap().rankings.len(), 2);
    keep(&library, &ranking(at(3, 12), &["b"]));
    assert_eq!(songs_of(&library_on(&engine, "me", ALLOWED), 3), ["a"]);
}

#[test]
fn an_incomplete_list_never_hides_a_better_one() {
    let library = library();
    let mut partial = ranking(at(3, 8), &["b"]);
    partial.completeness = Completeness::Partial;
    keep(&library, &partial);
    assert_eq!(songs_of(&library, 3), ["b"]);
    keep(&library, &ranking(at(3, 12), &["a", "b"]));
    partial.captured = at(3, 20);
    keep(&library, &partial);
    assert_eq!(songs_of(&library, 3), ["a", "b"]);
}

#[test]
fn a_list_with_a_repeated_song_cannot_spoil_the_backup() {
    let library = library();
    let kept = keep(&library, &ranking(at(3, 8), &["a", "b", "b"]));
    assert_eq!(kept, Kept::Repeated);
    let log = PlayLog::new(vec![play("a", at(3, 8))], vec![], at(3, 9));
    wait(library.keep_plays(&log, Origin::Device)).unwrap();
    let archive = Archive::parse(&wait(library.export()).unwrap().to_text()).unwrap();
    assert_eq!((archive.rankings.len(), archive.plays.len()), (0, 1));
}

#[test]
fn data_of_another_source_is_refused() {
    let library = library();
    let mut list = ranking(at(3, 8), &["a"]);
    list.source = SourceId::Sample;
    let kept = wait(library.keep_songs(&list, Origin::Device));
    assert_eq!(kept, Err(StoreError::OtherAccount));
    let mut foreign = play("a", at(3, 8));
    foreign.source = SourceId::Sample;
    let mut covered = range(at(3, 0), at(3, 9), CoverageResult::Recorded);
    covered.source = SourceId::Sample;
    for log in [
        PlayLog::new(vec![play("b", at(3, 7)), foreign], vec![], at(3, 9)),
        PlayLog::new(vec![], vec![covered], at(3, 9)),
    ] {
        let kept = wait(library.keep_plays(&log, Origin::Device));
        assert_eq!(kept, Err(StoreError::OtherAccount));
    }
    let archive = wait(library.export()).unwrap();
    assert!(archive.rankings.is_empty() && archive.plays.is_empty());
    assert!(archive.coverage.is_empty() && archive.items.is_empty());
}

#[test]
fn one_capture_belongs_to_one_day_in_every_time_zone() {
    let instant = at(3, 23).utc_ms + 1_800_000;
    let list = |offset| ranking(Moment::from_utc(instant, offset), &["a"]);
    for (first, second, shown) in [(0, 120, 3), (120, 0, 4)] {
        let (here, there) = (library(), library());
        assert_eq!(keep(&here, &list(first)), Kept::Saved);
        assert_eq!(keep(&here, &list(second)), Kept::Already);
        keep(&there, &list(second));
        let result = wait(here.import(wait(there.export()).unwrap())).unwrap();
        assert_eq!((result.rankings, result.already), (0, 1));
        let days = wait(here.days(List::Songs, Period::FourWeeks)).unwrap();
        assert_eq!(days, [Date::new(2026, 5, shown)]);

        // Removing it counts everywhere too.
        wait(here.remove_day(List::Songs, Period::FourWeeks, days[0], at(5, 0))).unwrap();
        assert_eq!(keep(&here, &list(second)), Kept::Removed);
        wait(there.import(wait(here.export()).unwrap())).unwrap();
        assert!(wait(there.export()).unwrap().rankings.is_empty());
    }
}

#[test]
fn a_play_that_could_not_be_saved_is_not_called_recorded() {
    let library = library();
    let plays = vec![play("a", at(3, 10)), play("unverified-1", at(3, 11))];
    let covered = range(at(3, 10), at(3, 12), CoverageResult::Recorded);
    let log = PlayLog::new(plays, vec![covered], at(3, 12));
    wait(library.keep_plays(&log, Origin::Device)).unwrap();
    let after = Moment::from_utc(at(3, 11).utc_ms + 1, 0);
    assert_eq!(
        wait(library.coverage()).unwrap(),
        [
            range(at(3, 10), at(3, 11), CoverageResult::Recorded),
            range(at(3, 11), after, CoverageResult::Gap),
            range(after, at(3, 12), CoverageResult::Recorded),
        ]
    );
}

#[test]
fn a_different_list_leaves_the_earlier_ones_alone() {
    let library = library();
    keep(&library, &ranking(at(3, 8), &["a"]));
    keep(&library, &ranking(at(3, 14), &["a"]));
    keep(&library, &ranking(at(3, 20), &["b"]));
    assert_eq!(wait(library.export()).unwrap().rankings.len(), 3);
}

#[test]
fn only_a_day_with_more_than_an_incomplete_list_is_settled() {
    let library = library();
    let day = Date::new(2026, 5, 3);
    let settled = || wait(library.is_settled(List::Songs, Period::FourWeeks, day)).unwrap();
    assert!(!settled());
    let mut list = ranking(at(3, 8), &["a"]);
    list.completeness = Completeness::Partial;
    keep(&library, &list);
    assert!(!settled());
    // Asking again would not make this one any clearer.
    list.captured = at(3, 9);
    list.completeness = Completeness::Unknown;
    keep(&library, &list);
    assert!(settled());
}

fn described(library: &Library) -> Vec<String> {
    let items = wait(library.export()).unwrap().items;
    let mut ids: Vec<_> = items.iter().map(|item| item.id().to_string()).collect();
    ids.sort();
    ids
}

/// One ranking of the third with song a, one play of the ninth with song b.
fn mixed(engine: &Rc<MemoryEngine>) -> Library {
    let library = library_on(engine, "me", ALLOWED);
    keep(&library, &ranking(at(3, 8), &["a", "both"]));
    let covered = vec![
        range(at(1, 0), at(2, 0), CoverageResult::Recorded),
        range(at(8, 0), at(9, 9), CoverageResult::Recorded),
    ];
    let plays = vec![play("b", at(9, 8)), play("both", at(9, 7))];
    let log = PlayLog::new(plays, covered, at(9, 9));
    wait(library.keep_plays(&log, Origin::Device)).unwrap();
    library
}

#[test]
fn what_expires_leaves_no_names_behind() {
    let engine = Rc::default();
    let all = ["a", "album-a", "album-b", "album-both", "b", "both"];
    assert_eq!(described(&mixed(&engine)), all);
    let rules = StorageRules {
        song_rankings: Retention::Denied,
        ..ALLOWED
    };
    let library = library_on(&engine, "me", rules);
    assert_eq!(wait(library.forget_expired(at(10, 0))).unwrap(), 1);
    assert_eq!(described(&library), ["album-b", "album-both", "b", "both"]);
    assert_eq!(wait(library.coverage()).unwrap().len(), 2);

    let library = library_on(&engine, "me", StorageRules::default());
    wait(library.forget_expired(at(10, 0))).unwrap();
    assert!(described(&library).is_empty());
    let left = wait(engine.keys(String::new())).unwrap();
    assert_eq!(left, ["format"]);
}

#[test]
fn old_time_ranges_expire_with_their_plays() {
    let engine = Rc::default();
    mixed(&engine);
    let rules = StorageRules {
        plays: Retention::Limited(Duration::from_secs(7 * 86_400)),
        ..ALLOWED
    };
    let library = library_on(&engine, "me", rules);
    wait(library.forget_expired(at(12, 0))).unwrap();
    let left = wait(library.coverage()).unwrap();
    assert_eq!(left, [range(at(8, 0), at(9, 9), CoverageResult::Recorded)]);
}

#[test]
fn what_someone_removes_leaves_no_names_behind() {
    let library = mixed(&Rc::default());
    let day = Date::new(2026, 5, 3);
    wait(library.remove_day(List::Songs, Period::FourWeeks, day, at(10, 0))).unwrap();
    assert_eq!(described(&library), ["album-b", "album-both", "b", "both"]);
    let id = wait(library.plays(at(10, 0))).unwrap().plays[0].id.clone();
    wait(library.remove_play(&id, at(10, 0))).unwrap();
    assert_eq!(described(&library), ["album-both", "both"]);
}
