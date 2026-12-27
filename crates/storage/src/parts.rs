//! Cuts a library into months, so that two devices only exchange what differs.
//!
//! Nobody writes down what another device has already seen. Both sides mark what they have, and
//! parts with different marks travel. That works for any number of devices, after any break and in
//! any order, because `import` only ever adds what is missing.

use crate::{
    Archive, CoverageRecord, DeletionRecord, Item, Library, List, PlayRecord, RankingRecord,
    StoreError, key, record,
};
use analytify_core::{Date, Moment, Period};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

/// Recorded times and gaps are few and often longer than a month.
const TIMES: &str = "times";
const DAY: i64 = 86_400_000;

/// A mark for each part that is not empty.
pub type Marks = BTreeMap<String, String>;

/// The parts that one side has and the other does not have in the same way.
pub fn differing(here: &Marks, there: &Marks) -> Vec<String> {
    let names: BTreeSet<_> = here.keys().chain(there.keys()).collect();
    let differs = names.into_iter().filter(|n| here.get(*n) != there.get(*n));
    differs.cloned().collect()
}

fn month(utc_ms: i64) -> String {
    Moment::from_utc(utc_ms, 0).date.to_string()[..7].into()
}

/// When a play happened, whichever of its two times this device saw first.
fn first_time(play: &PlayRecord) -> i64 {
    play.twin_ms
        .map_or(play.at.utc_ms, |twin| twin.min(play.at.utc_ms))
}

/// The same play has the same name on every device.
fn play_name(play: &PlayRecord) -> String {
    let service = play.service.as_deref().unwrap_or_default();
    let last = play.twin_ms.unwrap_or(play.at.utc_ms).max(play.at.utc_ms);
    format!("play/{}/{last}/{}/{service}", first_time(play), play.song)
}

/// Without the day, because that depends on the clock on the wall.
fn ranking_name(key: &str) -> String {
    let parts = key.split('/').enumerate();
    let parts = parts.filter(|(index, _)| *index != 3).map(|(_, part)| part);
    parts.collect::<Vec<_>>().join("/")
}

impl Archive {
    /// Whether this holds nothing but the part with this name.
    pub fn is_only(&self, name: &str) -> bool {
        let is_in = |utc_ms: i64| month(utc_ms) == name;
        let removed = |note: &DeletionRecord| key::time_of(&note.record).is_some_and(is_in);
        self.plays.iter().all(|play| is_in(first_time(play)))
            && self.rankings.iter().all(|list| is_in(list.at.utc_ms))
            && self.deleted.iter().all(removed)
            && (self.coverage.is_empty() || name == TIMES)
    }
}

impl Library {
    /// Equal marks mean equal records.
    pub async fn marks(&self) -> Result<Marks, StoreError> {
        let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut add = |part: String, name: String| {
            names.entry(part).or_default().insert(name);
        };
        let plays: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
        for (_, play) in &plays {
            add(month(first_time(play)), play_name(play));
        }
        for key in self.keys("ranking/").await? {
            if let Some(at) = key::time_of(&key) {
                add(month(at), ranking_name(&key));
            }
        }
        for key in self.keys(key::DELETED).await? {
            if let Some(at) = key.strip_prefix(key::DELETED).and_then(key::time_of) {
                add(month(at), key);
            }
        }
        for range in self.saved_coverage().await? {
            let CoverageRecord { from, to, result } = range;
            let name = format!("{}/{}/{result}", from.utc_ms, to.utc_ms);
            add(TIMES.into(), name);
        }
        let mark = |names: BTreeSet<String>| {
            let mut mark = Sha256::new();
            for name in names {
                mark.update(name);
                mark.update([0]);
            }
            let bytes = mark.finalize();
            bytes[..16].iter().map(|b| format!("{b:02x}")).collect()
        };
        let marks = names.into_iter().map(|(part, names)| (part, mark(names)));
        Ok(marks.collect())
    }

    /// Everything of one part, ready to be imported on its own.
    pub async fn part(&self, name: &str) -> Result<Archive, StoreError> {
        let account = self.account();
        let mut part = Archive::new(record::source_name(account.source), &account.id);
        if name == TIMES {
            part.coverage = self.saved_coverage().await?;
            return Ok(part);
        }
        let start = Date::parse(&format!("{name}-01")).filter(|day| day.to_string()[..7] == *name);
        let start = start.ok_or_else(|| StoreError::Damaged(format!("part {name}")))?;
        let days = start.days_in_month() as i32;
        let is_in = |utc_ms: i64| month(utc_ms) == name;

        let times = (0..days).map(|day| Moment::new(start.plus(day), 12, 0).utc_ms);
        for stretch in key::stretches(times, DAY) {
            let plays: Vec<(String, PlayRecord)> = self.scan(&stretch).await?;
            let plays = plays.into_iter().map(|(_, play)| play);
            part.plays.extend(plays.filter(|p| is_in(first_time(p))));
        }
        // The local day can be the one before the month or the one after it.
        let (before, after) = (start.plus(-1), start.plus(days));
        for list in [List::Songs, List::Artists] {
            for period in Period::ALL {
                let of = key::rankings(record::list_name(list), record::period_name(period));
                for days in [before.to_string(), format!("{name}-"), after.to_string()] {
                    let saved: Vec<(String, RankingRecord)> =
                        self.scan(&format!("{of}{days}")).await?;
                    let saved = saved.into_iter().map(|(_, ranking)| ranking);
                    part.rankings.extend(saved.filter(|r| is_in(r.at.utc_ms)));
                }
            }
        }
        let removed: Vec<(String, DeletionRecord)> = self.scan(key::DELETED).await?;
        let removed = removed.into_iter().map(|(_, note)| note);
        let removed = removed.filter(|n| key::time_of(&n.record).is_some_and(is_in));
        part.deleted = removed.collect();
        part.items = self.items_for(&part).await?;
        Ok(part)
    }

    /// What the songs, albums and artists in these records are called.
    async fn items_for(&self, part: &Archive) -> Result<Vec<Item>, StoreError> {
        let songs = record::list_name(List::Songs);
        let mut wanted = BTreeSet::new();
        for ranking in &part.rankings {
            let kind = if ranking.list == songs {
                "song"
            } else {
                "artist"
            };
            wanted.extend(ranking.entries.iter().map(|id| (kind, id.clone())));
        }
        wanted.extend(part.plays.iter().map(|play| ("song", play.song.clone())));
        let mut items = self.described(wanted).await?;
        let albums = items.iter().filter_map(|item| match item {
            Item::Song(song) => Some(("album", song.album.clone()?)),
            _ => None,
        });
        let albums = self.described(albums.collect()).await?;
        items.extend(albums);
        Ok(items)
    }

    /// A lost description names the ID, as it does on the screen. Otherwise the whole month could
    /// not travel. An album can be missing.
    async fn described(&self, wanted: BTreeSet<(&str, String)>) -> Result<Vec<Item>, StoreError> {
        let mut found = Vec::new();
        for kind in ["song", "album", "artist"] {
            let ids = wanted.iter().filter(|(k, _)| *k == kind);
            let ids: Vec<_> = ids.map(|(_, id)| id.clone()).collect();
            let items = self.items(kind, ids.clone()).await?;
            for (item, id) in items.into_iter().zip(&ids) {
                let lost = || (kind != "album").then(|| record::nameless(kind, id));
                found.extend(item.or_else(lost));
            }
        }
        Ok(found)
    }

    /// Leaves out lists between two equal ones of the same day, as `keep` does. `new` are the ones
    /// that are about to be saved. Returns the keys that are not needed.
    pub(crate) async fn needless(
        &self,
        new: &BTreeMap<String, RankingRecord>,
        removed: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, StoreError> {
        let mut days: BTreeMap<String, BTreeMap<String, RankingRecord>> = BTreeMap::new();
        for (key, ranking) in new {
            let of = key::rankings(&ranking.list, &ranking.period);
            let day = format!("{of}{}/", ranking.at.day());
            days.entry(day)
                .or_default()
                .insert(key.clone(), ranking.clone());
        }
        let mut needless = BTreeSet::new();
        for (day, mut lists) in days {
            let saved: Vec<(String, RankingRecord)> = self.scan(&day).await?;
            let saved = saved.into_iter().filter(|(key, _)| !removed.contains(key));
            lists.extend(saved);
            let mut of_basis: BTreeMap<&str, Vec<(&String, &RankingRecord)>> = BTreeMap::new();
            for (key, list) in &lists {
                of_basis.entry(&list.basis).or_default().push((key, list));
            }
            for lists in of_basis.values() {
                for three in lists.windows(3) {
                    let content = |i: usize| (&three[i].1.entries, &three[i].1.completeness);
                    if content(0) == content(1) && content(1) == content(2) {
                        needless.insert(three[1].0.clone());
                    }
                }
            }
        }
        Ok(needless)
    }
}
