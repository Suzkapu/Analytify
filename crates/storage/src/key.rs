//! Where a record is saved. The key is made of what the record is, so saving the same ranking or
//! play again, from another device or a repeated import, always meets the first one.

use crate::{CoverageRecord, PlayRecord, RankingRecord, record};
use analytify_core::{Date, PlayTime, SourceId};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Keeps parts apart, whatever a source puts into its IDs.
pub fn part(text: &str) -> String {
    text.replace('%', "%25").replace('/', "%2F")
}

/// Sixteen digits that sort like the time, also before 1970.
fn time(utc_ms: i64) -> String {
    format!("{:016x}", (utc_ms as u64) ^ (1 << 63))
}

/// Everything of all accounts of this source.
pub fn source(source: SourceId) -> String {
    format!("{}/", part(record::source_name(source)))
}

pub fn account(source: &str, id: &str) -> String {
    format!("{}/{}/", part(source), part(id))
}

/// All rankings of one list and period. The day follows, then the time, the basis and a mark of
/// the entries. Two lists can carry the same time if only their day is known.
pub fn rankings(list: &str, period: &str) -> String {
    format!("ranking/{list}/{period}/")
}

pub fn ranking(record: &RankingRecord) -> String {
    let mut mark = Sha256::new();
    for id in &record.entries {
        mark.update(id);
        mark.update([0]);
    }
    let mark: String = mark.finalize()[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!(
        "{}{}/{}/{}/{mark}",
        rankings(&record.list, &record.period),
        record.at.day(),
        time(record.at.utc_ms),
        record.basis
    )
}

/// The day of a key from `rankings`.
pub fn day_of(key: &str) -> Option<&str> {
    key.split('/').nth(3)
}

/// Every key that the same record can have. The local day of one moment differs by up to two days
/// around the world, so a ranking saved elsewhere can stand under another day.
pub fn twins(key: &str) -> Vec<String> {
    let parts: Vec<_> = key.split('/').collect();
    let ["ranking", list, period, day, rest @ ..] = parts.as_slice() else {
        return vec![key.into()];
    };
    let Some(day) = Date::parse(day) else {
        return vec![key.into()];
    };
    let rest = rest.join("/");
    let days = (-2..=2).map(|distance| day.plus(distance));
    days.map(|day| format!("{}{day}/{rest}", rankings(list, period)))
        .collect()
}

/// From here on it is faster to read everything once.
const MANY: usize = 64;

pub const PLAYS: &str = "play/";
pub const COVERAGE: &str = "coverage/play/";
pub const ITEMS: &str = "item/";
pub const DELETED: &str = "deleted/";

/// The end of one play and the start of the next can be the same moment, so what the time means is
/// part of the key.
pub fn play(record: &PlayRecord) -> String {
    let mut key = format!("{PLAYS}{}/{}", time(record.at.utc_ms), part(&record.song));
    if record::time_from(&record.time).unwrap_or_default() != PlayTime::Unknown {
        key.extend(["/", &record.time]);
    }
    key
}

/// The time in a key from `play` or `ranking`.
pub fn time_of(key: &str) -> Option<i64> {
    let digits = match key.strip_prefix(PLAYS) {
        Some(rest) => rest.split('/').next()?,
        None => key.strip_prefix("ranking/")?.split('/').nth(3)?,
    };
    let shifted = u64::from_str_radix(digits, 16).ok()?;
    Some((shifted ^ (1 << 63)) as i64)
}

/// The beginnings of all keys from `play` that lie at most `reach` away from one of the times. Each
/// one covers about three days.
pub fn stretches(times: impl Iterator<Item = i64>, reach: i64) -> Vec<String> {
    const REST: usize = 7;
    let part = |at: i64| ((at as u64) ^ (1 << 63)) >> (4 * REST);
    let mut parts = BTreeSet::new();
    for at in times {
        let near = part(at.saturating_sub(reach))..=part(at.saturating_add(reach));
        // One more than allowed is enough to notice, however far it reaches.
        parts.extend(near.take(MANY + 1));
    }
    if parts.len() > MANY {
        return vec![PLAYS.into()];
    }
    let digits = 16 - REST;
    let beginning = |part| format!("{PLAYS}{part:0digits$x}");
    parts.into_iter().map(beginning).collect()
}

/// Every range is a record of its own. Two windows that save at once then never overwrite each
/// other, and what overlaps is joined when it is read.
pub fn coverage(range: &CoverageRecord) -> String {
    let (from, to) = (time(range.from.utc_ms), time(range.to.utc_ms));
    format!("{COVERAGE}{from}/{to}/{}", part(&range.result))
}

pub fn item(kind: &str, id: &str) -> String {
    format!("{ITEMS}{kind}/{}", part(id))
}

pub fn deleted(record: &str) -> String {
    format!("{DELETED}{record}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_sort_across_1970() {
        let times = [i64::MIN, -1, 0, 1, 1_778_747_400_123, i64::MAX].map(time);
        assert!(times.is_sorted());
        assert!(times.iter().all(|t| t.len() == 16));
    }

    #[test]
    fn a_stretch_covers_every_key_within_reach_and_not_the_whole_history() {
        let key = |at| format!("{PLAYS}{}/a", time(at));
        let reach = 1000;
        for at in [
            i64::MIN,
            i64::MIN + (1 << 30),
            -5,
            0,
            1_778_747_400_123,
            i64::MAX,
        ] {
            assert_eq!(time_of(&key(at)), Some(at));
            let found = stretches([at].into_iter(), reach);
            assert!((1..=2).contains(&found.len()));
            for near in [at.saturating_sub(reach), at, at.saturating_add(reach)] {
                assert!(found.iter().any(|start| key(near).starts_with(start)));
            }
        }
        let years = |n: i64| stretches((0..n).map(|n| n << 28), 0);
        assert_eq!(years(64).len(), 64);
        assert_eq!(years(65), [PLAYS]);
        assert_eq!(stretches([0].into_iter(), i64::MAX), [PLAYS]);
        for bad in ["play/x/a", "ranking/0", ""] {
            assert_eq!(time_of(bad), None);
        }
    }

    #[test]
    fn an_id_never_reaches_into_another_account() {
        assert_ne!(account("spotify", "a/b"), account("spotify/a", "b"));
        assert_ne!(account("spotify", "a%2Fb"), account("spotify", "a/b"));
        assert_eq!(account("spotify", "a/b").matches('/').count(), 2);
    }
}
