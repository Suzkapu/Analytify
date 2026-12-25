//! Rankings for sources that only know plays.

use crate::{
    Art, Artist, Basis, Completeness, CoverageResult, Date, Moment, Period, Play, PlayLog, Ranking,
    SourceId, Track, is_verified,
};
use std::{cmp::Reverse, collections::HashMap, rc::Rc};

/// As many places as the rankings that a source reports.
const PLACES: usize = 100;

/// A song counts after half a minute, or after half of it if it is shorter than a minute.
const HEARD_MS: u32 = 30_000;

fn was_heard(play: &Play) -> bool {
    let enough = match play.track.seconds {
        0 => HEARD_MS,
        seconds => HEARD_MS.min(seconds.saturating_mul(500)),
    };
    play.heard_ms.is_none_or(|heard| heard >= enough)
}

/// The most played songs of a period that ends with this day. Every play counts the same. After
/// that the latest play decides, then the ID, so the same plays always give the same list.
pub fn counted_songs(log: &PlayLog, source: SourceId, period: Period, day: Date) -> Ranking<Track> {
    counted(log, source, period, day, |play| {
        vec![(play.track.id.clone(), play.track.clone())]
    })
}

/// The same for artists. Everyone who takes part in a song gets its play.
pub fn counted_artists(
    log: &PlayLog,
    source: SourceId,
    period: Period,
    day: Date,
) -> Ranking<Artist> {
    counted(log, source, period, day, |play| {
        let artist = |artist: &crate::ArtistRef| Artist {
            id: artist.id.clone(),
            name: artist.name.clone(),
            genres: None,
            art: Art::from_text(&artist.name),
            url: None,
        };
        let mut found = HashMap::new();
        for one in play.track.artists.iter().filter(|a| is_verified(&a.id)) {
            found.insert(one.id.clone(), Rc::new(artist(one)));
        }
        found.into_iter().collect()
    })
}

struct Count<T> {
    plays: usize,
    latest: i64,
    item: Rc<T>,
}

fn counted<T>(
    log: &PlayLog,
    source: SourceId,
    period: Period,
    day: Date,
    items: impl Fn(&Play) -> Vec<(String, Rc<T>)>,
) -> Ranking<T> {
    let first = period.first_day(day);
    let mut counts: HashMap<String, Count<T>> = HashMap::new();
    let plays = log.plays.iter().filter(|play| {
        play.source == source
            && (first..=day).contains(&play.at.date)
            && is_verified(&play.track.id)
            && was_heard(play)
    });
    for play in plays {
        for (id, item) in items(play) {
            // The log starts with the newest play, so the newest name and picture stay.
            let count = counts.entry(id).or_insert(Count {
                plays: 0,
                latest: play.at.utc_ms,
                item,
            });
            count.plays += 1;
        }
    }
    let mut order: Vec<_> = counts.into_iter().collect();
    order.sort_by(|(a, one), (b, two)| {
        let key = |count: &Count<T>| Reverse((count.plays, count.latest));
        key(one).cmp(&key(two)).then_with(|| a.cmp(b))
    });
    order.truncate(PLACES);
    let captured = end_of(day, log.updated);
    Ranking {
        period,
        captured,
        source,
        completeness: completeness(log, source, first, captured),
        basis: Basis::Calculated,
        entries: order.into_iter().map(|(_, count)| count.item).collect(),
    }
}

/// Midnight of a day on the clock of the device.
fn midnight(day: Date, offset_minutes: i16) -> i64 {
    Moment::new(day, 0, 0).utc_ms - i64::from(offset_minutes) * 60_000
}

/// The last moment of the day, or the last answer of the source if that came before.
fn end_of(day: Date, updated: Moment) -> Moment {
    let offset = updated.offset_minutes;
    let end = Moment::from_utc(midnight(day.plus(1), offset) - 1, offset);
    [updated, end]
        .into_iter()
        .min_by_key(|at| at.utc_ms)
        .unwrap_or(updated)
}

fn completeness(log: &PlayLog, source: SourceId, first: Date, end: Moment) -> Completeness {
    let start = midnight(first, end.offset_minutes);
    let known = log.coverage.iter().filter(|range| {
        range.source == source && range.start.utc_ms < end.utc_ms && range.end.utc_ms > start
    });
    let mut known: Vec<_> = known.collect();
    if known.is_empty() {
        return Completeness::Unknown;
    }
    known.retain(|range| range.result == CoverageResult::Recorded);
    known.sort_by_key(|range| range.start.utc_ms);
    let mut reached = start;
    for range in known {
        if range.start.utc_ms > reached {
            break;
        }
        reached = reached.max(range.end.utc_ms);
    }
    if reached >= end.utc_ms {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}
