//! Rankings that Analytify counts from plays. All songs and people are invented.

use analytify_core::*;
use std::rc::Rc;

fn last() -> Date {
    Date::new(2026, 5, 31)
}

fn song(id: &str, artists: &[&str], seconds: u32) -> Rc<Track> {
    let artist = |name: &&str| ArtistRef {
        id: name.to_lowercase(),
        name: name.to_string(),
    };
    Rc::new(Track {
        id: id.into(),
        title: format!("Song {id}"),
        artists: artists.iter().map(artist).collect(),
        album: Rc::new(Album {
            id: "album".into(),
            title: "Nordwind".into(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::default(),
            url: None,
        }),
        seconds,
        explicit: false,
        url: None,
        isrc: None,
    })
}

fn play(track: &Rc<Track>, at: Moment) -> Play {
    Play {
        source: SourceId::Sample,
        id: String::new(),
        track: track.clone(),
        at,
        time: PlayTime::Unknown,
        heard_ms: None,
        service: None,
    }
}

fn heard(track: &Rc<Track>, at: Moment, ms: u32) -> Play {
    Play {
        heard_ms: Some(ms),
        service: None,
        ..play(track, at)
    }
}

/// Noon plus some minutes, days before the last one.
fn ago(days: i32, minute: u16) -> Moment {
    Moment::new(last().plus(-days), 12, minute)
}

fn log(plays: Vec<Play>) -> PlayLog {
    PlayLog::new(plays, vec![], ago(0, 59))
}

fn songs(plays: Vec<Play>, period: Period) -> Vec<String> {
    let ranking = counted_songs(&log(plays), SourceId::Sample, period, last());
    ranking.entries.iter().map(|t| t.id.clone()).collect()
}

#[test]
fn more_plays_win_and_the_latest_one_decides_a_tie() {
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|id| song(id, &["Mira Vale"], 200));
    let plays = vec![
        play(&a, ago(3, 0)),
        play(&b, ago(9, 0)),
        play(&b, ago(8, 0)),
        play(&c, ago(2, 0)),
        // The same moment. Then the ID decides, so the list never changes by itself.
        play(&d, ago(2, 0)),
    ];
    let mut turned = plays.clone();
    turned.reverse();
    for plays in [plays, turned] {
        assert_eq!(songs(plays, Period::FourWeeks), ["b", "c", "d", "a"]);
    }
}

#[test]
fn a_period_ends_with_its_day_and_counts_both_edges() {
    let edges = [
        (Period::FourWeeks, Date::new(2026, 5, 4)),
        // Half a year before 31 May ends on the last day of November.
        (Period::SixMonths, Date::new(2025, 12, 1)),
        (Period::OneYear, Date::new(2025, 6, 1)),
    ];
    for (period, first) in edges {
        let plays = [
            ("before", first.plus(-1), 23, 59),
            ("first", first, 0, 0),
            ("last", last(), 23, 59),
            ("after", last().plus(1), 0, 0),
        ];
        let plays = plays.map(|(id, day, hour, minute)| {
            play(&song(id, &[], 200), Moment::new(day, hour, minute))
        });
        assert_eq!(
            songs(plays.to_vec(), period),
            ["last", "first"],
            "{period:?}"
        );
    }
}

#[test]
fn a_skipped_song_was_not_heard() {
    let (long, short, unknown) = (song("l", &[], 200), song("s", &[], 40), song("u", &[], 0));
    let count = |track, ms| songs(vec![heard(track, ago(1, 0), ms)], Period::FourWeeks).len();
    assert_eq!((count(&long, 29_999), count(&long, 30_000)), (0, 1));
    // Half of a song that is shorter than a minute.
    assert_eq!((count(&short, 19_999), count(&short, 20_000)), (0, 1));
    assert_eq!((count(&unknown, 29_999), count(&unknown, 30_000)), (0, 1));
}

#[test]
fn songs_without_an_id_and_other_sources_are_left_out() {
    let unknown = song("unverified-1", &["Mira Vale"], 200);
    let mut other = play(&song("a", &["Mira Vale"], 200), ago(1, 0));
    other.source = SourceId::Spotify;
    let log = log(vec![play(&unknown, ago(1, 0)), other]);
    let ranking = counted_songs(&log, SourceId::Sample, Period::FourWeeks, last());
    assert!(ranking.entries.is_empty());
    let ranking = counted_songs(&log, SourceId::Spotify, Period::FourWeeks, last());
    assert_eq!(ranking.entries.len(), 1);
    assert_eq!(ranking.source, SourceId::Spotify);
}

#[test]
fn every_artist_of_a_song_gets_its_play_once() {
    let duet = song("a", &["Mira Vale", "Ufer", "Mira Vale"], 200);
    let solo = song("b", &["Ufer"], 200);
    let nameless = song("c", &[""], 200);
    let log = log(vec![
        play(&duet, ago(1, 0)),
        play(&duet, ago(2, 0)),
        play(&solo, ago(3, 0)),
        play(&nameless, ago(1, 5)),
    ]);
    let ranking = counted_artists(&log, SourceId::Sample, Period::FourWeeks, last());
    let names: Vec<_> = ranking.entries.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["Ufer", "Mira Vale"]);
    // Nobody was asked for the genres.
    assert_eq!(ranking.entries[0].genres, None);
    assert_eq!(ranking.basis, Basis::Calculated);
}

#[test]
fn the_newest_name_of_a_song_is_shown() {
    let old = song("a", &[], 200);
    let mut new = (*old).clone();
    new.title = "New name".into();
    let log = log(vec![
        play(&old, ago(3, 0)),
        play(&Rc::new(new), ago(2, 0)),
        play(&old, ago(4, 0)),
    ]);
    let ranking = counted_songs(&log, SourceId::Sample, Period::FourWeeks, last());
    assert_eq!(ranking.entries[0].title, "New name");
}

#[test]
fn a_list_is_only_complete_if_the_whole_period_was_recorded() {
    let first = last().plus(-27);
    let start = Moment::new(first, 0, 0);
    let middle = Moment::new(last().plus(-9), 7, 0);
    let end = ago(0, 59);
    let later = |at: Moment, ms| Moment::from_utc(at.utc_ms + ms, 0);
    let known = |ranges: &[(Moment, Moment, CoverageResult)]| {
        let coverage = ranges.iter().map(|&(start, end, result)| Coverage {
            source: SourceId::Sample,
            start,
            end,
            result,
        });
        let log = PlayLog::new(vec![], coverage.collect(), end);
        let list = |source| counted_songs(&log, source, Period::FourWeeks, last()).completeness;
        // What is known about one source says nothing about another.
        assert_eq!(list(SourceId::Spotify), Completeness::Unknown);
        list(SourceId::Sample)
    };
    use Completeness::*;
    use CoverageResult::*;
    assert_eq!(known(&[]), Unknown);
    assert_eq!(known(&[(start, end, Recorded)]), Complete);
    assert_eq!(
        known(&[(middle, end, Recorded), (start, middle, Recorded)]),
        Complete
    );
    assert_eq!(known(&[(later(start, 1), end, Recorded)]), Partial);
    assert_eq!(known(&[(start, later(end, -1), Recorded)]), Partial);
    let late = later(middle, 1);
    assert_eq!(
        known(&[(start, middle, Recorded), (late, end, Recorded)]),
        Partial
    );
    assert_eq!(
        known(&[(start, middle, Recorded), (middle, end, Gap)]),
        Partial
    );
    assert_eq!(known(&[(start, end, Gap)]), Partial);
    // Recorded, but long before.
    let year = Moment::new(last().plus(-400), 0, 0);
    assert_eq!(known(&[(year, start, Recorded)]), Unknown);
    assert_eq!(known(&[(end, later(end, 9), Recorded)]), Unknown);
}

#[test]
fn a_list_of_an_earlier_day_ends_with_that_day() {
    let at = |utc_ms| Moment::from_utc(utc_ms, 120);
    let updated = at(Moment::new(last(), 12, 0).utc_ms);
    let log = PlayLog::new(vec![], vec![], updated);
    let captured = |day| counted_songs(&log, SourceId::Sample, Period::FourWeeks, day).captured;
    assert_eq!(captured(last()), updated);
    let earlier = captured(last().plus(-1));
    assert_eq!(
        (earlier.date, earlier.minute),
        (last().plus(-1), 23 * 60 + 59)
    );
    assert_eq!(at(earlier.utc_ms + 1).date, last());
}

#[test]
fn ten_thousand_plays_give_a_hundred_places_in_the_same_order() {
    let tracks: Vec<_> = (0..150)
        .map(|n| song(&format!("s{n:03}"), &["Mira Vale"], 200))
        .collect();
    // Scattered without chance. Lower numbers come up more often.
    let mut plays: Vec<_> = (0..10_000_i64)
        .map(|n| {
            let pick = ((n * 7919 % 150) * (n * 104_729 % 151) / 151) as usize;
            let at = ago(0, 0).utc_ms - n * 200_000;
            play(&tracks[pick], Moment::from_utc(at, 0))
        })
        .collect();
    let first = songs(plays.clone(), Period::FourWeeks);
    assert_eq!(first.len(), 100);
    plays.rotate_left(3_333);
    assert_eq!(songs(plays, Period::FourWeeks), first);
}
