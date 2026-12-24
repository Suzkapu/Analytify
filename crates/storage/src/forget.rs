//! Everything that takes records away. Names of songs, albums and artists go with the last record
//! that needs them.

use crate::{
    Change, CoverageRecord, DeletionRecord, Item, Library, List, PlayRecord, RankingRecord,
    StoreError, key, library::to_text, record,
};
use analytify_core::{Date, Moment, Period, Retention};
use std::collections::{HashMap, HashSet};

impl Library {
    /// Removes all lists of one day. They do not come back from another device or an old export.
    pub async fn remove_day(
        &self,
        list: List,
        period: Period,
        day: Date,
        now: Moment,
    ) -> Result<(), StoreError> {
        let prefix = key::rankings(record::list_name(list), record::period_name(period));
        let keys = self.keys(&format!("{prefix}{day}/")).await?;
        self.remove(keys, now).await
    }

    /// Removes one play by the ID it has in `plays`.
    pub async fn remove_play(&self, id: &str, now: Moment) -> Result<(), StoreError> {
        let keys = self.keys(key::PLAYS).await?;
        self.remove(keys.into_iter().filter(|key| key == id).collect(), now)
            .await
    }

    async fn remove(&self, keys: Vec<String>, now: Moment) -> Result<(), StoreError> {
        let mut changes = self.without(&keys).await?;
        let plays: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
        let mut plays: HashMap<_, _> = plays.into_iter().collect();
        changes.extend(keys.into_iter().map(|record| {
            let note = DeletionRecord {
                at_ms: now.utc_ms,
                play: plays.remove(&record),
                record,
            };
            Change::Put(key::deleted(&note.record), to_text(&note))
        }));
        self.commit_removal(changes).await
    }

    /// Drops what may not be kept any longer and returns how many rankings and plays that were.
    /// Call it when the app starts.
    pub async fn forget_expired(&self, now: Moment) -> Result<usize, StoreError> {
        // Without permission nothing may stay, not even for a moment.
        let expired = |rule: Retention, at: i64| match rule {
            Retention::Unlimited => false,
            Retention::Denied => true,
            Retention::Limited(time) => {
                now.utc_ms.saturating_sub(at) > i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
            }
        };
        let mut keys = Vec::new();
        for list in [List::Songs, List::Artists] {
            let rule = self.rule(Some(list));
            let prefix = format!("ranking/{}/", record::list_name(list));
            let saved: Vec<(String, RankingRecord)> = self.scan(&prefix).await?;
            let old = saved
                .into_iter()
                .filter(|(_, r)| expired(rule, r.at.utc_ms));
            keys.extend(old.map(|(key, _)| key));
        }
        let rule = self.rule(None);
        let saved: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
        let old = saved
            .into_iter()
            .filter(|(_, p)| expired(rule, p.at.utc_ms));
        keys.extend(old.map(|(key, _)| key));

        let mut changes = self.without(&keys).await?;
        // When someone listened is as personal as what they listened to.
        let known = self.saved_coverage().await?;
        let left: Vec<CoverageRecord> = known
            .iter()
            .filter(|range| !expired(rule, range.to.utc_ms))
            .cloned()
            .collect();
        if left.is_empty() && !known.is_empty() {
            changes.push(Change::Remove(key::COVERAGE.into()));
        } else if left != known {
            changes.push(Change::Put(key::COVERAGE.into(), to_text(&left)));
        }
        self.commit_removal(changes).await?;
        Ok(keys.len())
    }

    /// Removes these records together with every description that nothing else uses.
    pub(crate) async fn without(&self, keys: &[String]) -> Result<Vec<Change>, StoreError> {
        let gone: HashSet<_> = keys.iter().collect();
        let mut used = HashSet::new();
        let rankings: Vec<(String, RankingRecord)> = self.scan("ranking/").await?;
        for (_, ranking) in rankings.into_iter().filter(|(key, _)| !gone.contains(key)) {
            let songs = record::list_from(&ranking.list) == Some(List::Songs);
            let kind = if songs { "song" } else { "artist" };
            used.extend(ranking.entries.iter().map(|id| key::item(kind, id)));
        }
        let plays: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
        let plays = plays.into_iter().filter(|(key, _)| !gone.contains(key));
        used.extend(plays.map(|(_, play)| key::item("song", &play.song)));

        let items: Vec<(String, Item)> = self.scan(key::ITEMS).await?;
        let albums: Vec<_> = items
            .iter()
            .filter(|(key, _)| used.contains(key))
            .filter_map(|(_, item)| match item {
                Item::Song(song) => Some(key::item("album", song.album.as_deref()?)),
                _ => None,
            })
            .collect();
        used.extend(albums);
        let unused = items.into_iter().map(|(key, _)| key);
        let unused = unused.filter(|key| !used.contains(key));
        Ok(keys
            .iter()
            .cloned()
            .chain(unused)
            .map(Change::Remove)
            .collect())
    }

    /// Deletes everything of this account, including the notes about removed records.
    pub async fn clear(&self) -> Result<(), StoreError> {
        let keys = self.keys("").await?;
        self.commit_removal(keys.into_iter().map(Change::Remove).collect())
            .await
    }

    /// Without something to remove, the place is not touched.
    pub(crate) async fn commit_removal(&self, changes: Vec<Change>) -> Result<(), StoreError> {
        let removes = changes.iter().any(|c| matches!(c, Change::Remove(_)));
        self.commit(changes).await?;
        if removes { self.erase().await } else { Ok(()) }
    }
}
