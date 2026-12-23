//! Where a record is saved. The key is made of what the record is, so saving the same ranking or
//! play again, from another device or a repeated import, always meets the first one.

use crate::{PlayRecord, RankingRecord};

/// Keeps parts apart, whatever a source puts into its IDs.
fn part(text: &str) -> String {
    text.replace('%', "%25").replace('/', "%2F")
}

/// Sixteen digits that sort like the time, also before 1970.
fn time(utc_ms: i64) -> String {
    format!("{:016x}", (utc_ms as u64) ^ (1 << 63))
}

pub fn account(source: &str, id: &str) -> String {
    format!("{}/{}/", part(source), part(id))
}

/// All rankings of one list and period. The day follows, then the time.
pub fn rankings(list: &str, period: &str) -> String {
    format!("ranking/{list}/{period}/")
}

pub fn ranking(record: &RankingRecord) -> String {
    format!(
        "{}{}/{}/{}",
        rankings(&record.list, &record.period),
        record.at.day(),
        time(record.at.utc_ms),
        record.basis
    )
}

/// The day of a key from `rankings`.
pub fn day_of(key: &str) -> Option<&str> {
    key.rsplit('/').nth(2)
}

pub const PLAYS: &str = "play/";
pub const COVERAGE: &str = "coverage/play";
pub const ITEMS: &str = "item/";
pub const DELETED: &str = "deleted/";

pub fn play(record: &PlayRecord) -> String {
    format!("{PLAYS}{}/{}", time(record.at.utc_ms), part(&record.song))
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
    fn an_id_never_reaches_into_another_account() {
        assert_ne!(account("spotify", "a/b"), account("spotify/a", "b"));
        assert_ne!(account("spotify", "a%2Fb"), account("spotify", "a/b"));
        assert_eq!(account("spotify", "a/b").matches('/').count(), 2);
    }
}
