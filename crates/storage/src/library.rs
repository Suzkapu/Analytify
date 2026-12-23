use crate::{
    Change, CoverageRecord, DeletionRecord, Engine, Item, List, Origin, PlayRecord, RankingRecord,
    StoreError,
    coverage::{merged, with_holes},
    key, record,
};
use analytify_core::{
    Artist, Basis, Completeness, Coverage, Date, Moment, Period, Play, PlayLog, Ranked, Ranking,
    Retention, SourceId, StorageRules, Track, is_verified,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    cell::Cell,
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

/// Raised when saved data changes in a way that an older version would misread.
const FORMAT: u32 = 1;
const FORMAT_KEY: &str = "format";

/// Whose data it is. The ID is the verified one at the source.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Account {
    pub source: SourceId,
    pub id: String,
}

/// What became of a list that should be kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kept {
    Saved,
    /// Exactly this record is there.
    Already,
    /// There is no permission to save this category.
    NotAllowed,
    /// An entry appears twice, so the pages of the answer did not fit together.
    Repeated,
    /// It was removed by hand and stays removed.
    Removed,
    /// A list without entries says nothing.
    Empty,
    /// Leaving out a song without a reliable ID would move all places after it.
    Unverified,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PlaysKept {
    pub added: usize,
    pub already: usize,
    /// Without permission, removed by hand or without a reliable song ID.
    pub skipped: usize,
}

/// Everything one account has collected from one source.
///
/// A library only ever sees its own account. Nothing in here takes another one.
#[derive(Clone)]
pub struct Library {
    engine: Rc<dyn Engine>,
    account: Account,
    rules: StorageRules,
    base: String,
    /// The format is noted with the first record, so an unused library leaves no trace.
    noted: Rc<Cell<bool>>,
}

pub(crate) fn to_text(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("records always become JSON")
}

fn from_text<T: DeserializeOwned>(key: &str, text: &str) -> Result<T, StoreError> {
    serde_json::from_str(text).map_err(|_| StoreError::Damaged(key.into()))
}

impl Library {
    pub async fn open(
        engine: Rc<dyn Engine>,
        account: Account,
        rules: StorageRules,
    ) -> Result<Self, StoreError> {
        let format = engine.read(vec![FORMAT_KEY.into()]).await?.remove(0);
        if let Some(format) = &format {
            let format: u32 = from_text(FORMAT_KEY, format)?;
            if format > FORMAT {
                return Err(StoreError::Newer);
            }
        }
        Ok(Self {
            base: key::account(record::source_name(account.source), &account.id),
            engine,
            account,
            rules,
            noted: Rc::new(Cell::new(format.is_some())),
        })
    }

    pub fn account(&self) -> &Account {
        &self.account
    }

    pub fn allows(&self, list: List) -> bool {
        self.rule(Some(list)) != Retention::Denied
    }

    pub fn allows_plays(&self) -> bool {
        self.rule(None) != Retention::Denied
    }

    /// The rule for a ranking, or for plays without a list.
    fn rule(&self, list: Option<List>) -> Retention {
        match list {
            Some(List::Songs) => self.rules.song_rankings,
            Some(List::Artists) => self.rules.artist_rankings,
            None => self.rules.plays,
        }
    }

    // The keys in here belong to the account. Only these functions add the account to them.

    pub(crate) async fn keys(&self, prefix: &str) -> Result<Vec<String>, StoreError> {
        let keys = self.engine.keys(format!("{}{prefix}", self.base)).await?;
        let own = |key: String| key[self.base.len()..].to_string();
        Ok(keys.into_iter().map(own).collect())
    }

    async fn read(&self, keys: &[String]) -> Result<Vec<Option<String>>, StoreError> {
        let full = keys.iter().map(|key| format!("{}{key}", self.base));
        self.engine.read(full.collect()).await
    }

    pub(crate) async fn scan<T: DeserializeOwned>(
        &self,
        prefix: &str,
    ) -> Result<Vec<(String, T)>, StoreError> {
        let pairs = self.engine.scan(format!("{}{prefix}", self.base)).await?;
        pairs
            .into_iter()
            .map(|(key, text)| {
                let key = key[self.base.len()..].to_string();
                let value = from_text(&key, &text)?;
                Ok((key, value))
            })
            .collect()
    }

    pub(crate) async fn commit(&self, changes: Vec<Change>) -> Result<(), StoreError> {
        if changes.is_empty() {
            return Ok(());
        }
        let own = |change| match change {
            Change::Put(key, value) => Change::Put(format!("{}{key}", self.base), value),
            Change::Remove(key) => Change::Remove(format!("{}{key}", self.base)),
        };
        let mut all: Vec<_> = changes.into_iter().map(own).collect();
        if !self.noted.get() {
            all.push(Change::Put(FORMAT_KEY.into(), to_text(&FORMAT)));
        }
        self.engine.commit(all).await?;
        self.noted.set(true);
        Ok(())
    }

    /// Adds new descriptions and completes the ones that are already there.
    /// `current` says whether these are newer than the saved ones.
    pub(crate) async fn describe(
        &self,
        items: Vec<Item>,
        current: bool,
    ) -> Result<Vec<Change>, StoreError> {
        let mut wanted: BTreeMap<String, Item> = BTreeMap::new();
        for item in items {
            let key = key::item(item.kind(), item.id());
            let item = match wanted.remove(&key) {
                Some(earlier) => item.over(earlier),
                None => item,
            };
            wanted.insert(key, item);
        }
        let keys: Vec<_> = wanted.keys().cloned().collect();
        let saved = self.read(&keys).await?;
        let mut changes = Vec::new();
        for ((key, item), saved) in wanted.into_iter().zip(saved) {
            let item = match &saved {
                Some(text) if current => item.over(from_text(&key, text)?),
                Some(text) => from_text::<Item>(&key, text)?.over(item),
                None => item,
            };
            let text = to_text(&item);
            if saved.as_ref() != Some(&text) {
                changes.push(Change::Put(key, text));
            }
        }
        Ok(changes)
    }

    async fn items(&self, kind: &str, ids: Vec<String>) -> Result<Vec<Option<Item>>, StoreError> {
        let keys: Vec<_> = ids.iter().map(|id| key::item(kind, id)).collect();
        let texts = self.read(&keys).await?;
        keys.iter()
            .zip(texts)
            .map(|(key, text)| text.map(|text| from_text(key, &text)).transpose())
            .collect()
    }

    pub async fn keep_songs(
        &self,
        ranking: &Ranking<Track>,
        origin: Origin,
    ) -> Result<Kept, StoreError> {
        let songs = ranking.entries.iter();
        let items = songs.flat_map(|t| record::describe_song(t)).collect();
        self.keep(List::Songs, ranking, items, origin).await
    }

    pub async fn keep_artists(
        &self,
        ranking: &Ranking<Artist>,
        origin: Origin,
    ) -> Result<Kept, StoreError> {
        let artists = ranking.entries.iter();
        let items = artists.map(|a| record::describe_artist(a)).collect();
        self.keep(List::Artists, ranking, items, origin).await
    }

    async fn keep<T: Ranked>(
        &self,
        list: List,
        ranking: &Ranking<T>,
        items: Vec<Item>,
        origin: Origin,
    ) -> Result<Kept, StoreError> {
        if ranking.source != self.account.source {
            return Err(StoreError::OtherAccount);
        }
        if !self.allows(list) {
            return Ok(Kept::NotAllowed);
        }
        if ranking.entries.is_empty() {
            return Ok(Kept::Empty);
        }
        let mut seen = HashSet::new();
        if !ranking.entries.iter().all(|e| seen.insert(e.key())) {
            return Ok(Kept::Repeated);
        }
        if !ranking.entries.iter().all(|e| is_verified(e.key())) {
            return Ok(Kept::Unverified);
        }
        let new = RankingRecord {
            list: record::list_name(list).into(),
            period: record::period_name(ranking.period).into(),
            at: ranking.captured.into(),
            completeness: record::completeness_name(ranking.completeness).into(),
            basis: record::basis_name(ranking.basis).into(),
            origin,
            entries: ranking.entries.iter().map(|e| e.key().into()).collect(),
        };
        let key = key::ranking(&new);
        let twins = key::twins(&key);
        let notes: Vec<_> = twins.iter().map(|key| key::deleted(key)).collect();
        if self.read(&notes).await?.iter().any(Option::is_some) {
            return Ok(Kept::Removed);
        }
        if self.read(&twins).await?.iter().any(Option::is_some) {
            return Ok(Kept::Already);
        }
        let mut changes = self.describe(items, true).await?;
        // Refreshing twenty times a day needs the first and the last time of a list, not twenty
        // copies of it.
        let day = self.of_day(list, ranking.period, new.at.day()).await?;
        let mut latest = day.iter().rev().filter(|(_, r)| r.basis == new.basis);
        let same = |found: Option<&(String, RankingRecord)>| {
            found
                .filter(|(_, r)| r.entries == new.entries && r.completeness == new.completeness)
                .filter(|(_, r)| r.at.utc_ms.cmp(&new.at.utc_ms).is_lt())
                .map(|(key, _)| key.clone())
        };
        if let (Some(middle), Some(_)) = (same(latest.next()), same(latest.next())) {
            changes.push(Change::Remove(middle));
        }
        changes.push(Change::Put(key, to_text(&new)));
        self.commit(changes).await?;
        Ok(Kept::Saved)
    }

    /// Every list of a day, oldest first.
    async fn of_day(
        &self,
        list: List,
        period: Period,
        day: Date,
    ) -> Result<Vec<(String, RankingRecord)>, StoreError> {
        let of_period = key::rankings(record::list_name(list), record::period_name(period));
        self.scan(&format!("{of_period}{day}/")).await
    }

    /// Days with a saved list, oldest first.
    pub async fn days(&self, list: List, period: Period) -> Result<Vec<Date>, StoreError> {
        let prefix = key::rankings(record::list_name(list), record::period_name(period));
        let keys = self.keys(&prefix).await?;
        let mut days: Vec<_> = keys
            .iter()
            .filter_map(|key| Date::parse(key::day_of(key)?))
            .collect();
        days.dedup();
        Ok(days)
    }

    /// The list that stands for a day. One the source reported goes before one we calculated, and
    /// an incomplete one only counts if there is nothing better. After that the last one wins.
    async fn best_of_day(
        &self,
        list: List,
        period: Period,
        day: Date,
    ) -> Result<Option<RankingRecord>, StoreError> {
        let partial = record::completeness_name(Completeness::Partial);
        let reported = record::basis_name(Basis::Reported);
        let all = self.of_day(list, period, day).await?;
        let best = all
            .into_iter()
            .map(|(_, ranking)| ranking)
            .max_by_key(|r| (r.basis == reported, r.completeness != partial));
        Ok(best)
    }

    /// Whether a day has a list that asking again could not complete.
    pub async fn is_settled(
        &self,
        list: List,
        period: Period,
        day: Date,
    ) -> Result<bool, StoreError> {
        let partial = record::completeness_name(Completeness::Partial);
        let best = self.best_of_day(list, period, day).await?;
        Ok(best.is_some_and(|ranking| ranking.completeness != partial))
    }

    pub async fn songs(
        &self,
        period: Period,
        day: Date,
    ) -> Result<Option<Ranking<Track>>, StoreError> {
        let Some(saved) = self.best_of_day(List::Songs, period, day).await? else {
            return Ok(None);
        };
        let tracks = self.tracks(&saved.entries).await?;
        let entries = saved.entries.iter().map(|id| tracks[id].clone()).collect();
        Ok(Some(self.ranking(period, &saved, entries)?))
    }

    pub async fn artists(
        &self,
        period: Period,
        day: Date,
    ) -> Result<Option<Ranking<Artist>>, StoreError> {
        let Some(saved) = self.best_of_day(List::Artists, period, day).await? else {
            return Ok(None);
        };
        let items = self.items("artist", saved.entries.clone()).await?;
        let entries = saved.entries.iter().zip(items).map(|(id, item)| {
            let known = match item {
                Some(Item::Artist(artist)) => artist,
                _ => crate::ArtistRecord {
                    id: id.clone(),
                    name: id.clone(),
                    ..Default::default()
                },
            };
            Rc::new(record::artist(known))
        });
        Ok(Some(self.ranking(period, &saved, entries.collect())?))
    }

    fn ranking<T>(
        &self,
        period: Period,
        saved: &RankingRecord,
        entries: Vec<Rc<T>>,
    ) -> Result<Ranking<T>, StoreError> {
        Ok(Ranking {
            period,
            captured: saved.at.moment(),
            source: self.account.source,
            completeness: record::completeness_from(&saved.completeness)
                .unwrap_or(Completeness::Unknown),
            basis: record::basis_from(&saved.basis)
                .ok_or_else(|| StoreError::Damaged(key::ranking(saved)))?,
            entries,
        })
    }

    /// Songs with their albums. A lost description shows the ID instead of hiding the whole list.
    async fn tracks(&self, ids: &[String]) -> Result<HashMap<String, Rc<Track>>, StoreError> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        let songs: Vec<_> = self
            .items("song", ids.clone())
            .await?
            .into_iter()
            .zip(&ids)
            .map(|(item, id)| match item {
                Some(Item::Song(song)) => song,
                _ => crate::SongRecord {
                    id: id.clone(),
                    title: id.clone(),
                    ..Default::default()
                },
            })
            .collect();
        let wanted = songs.iter().map(|s| s.album.clone().unwrap_or_default());
        let albums = self.items("album", wanted.collect()).await?;
        let pairs = songs.into_iter().zip(albums).map(|(song, album)| {
            let album = match album {
                Some(Item::Album(album)) => Some(album),
                _ => None,
            };
            (song.id.clone(), Rc::new(record::track(song, album)))
        });
        Ok(pairs.collect())
    }

    /// Adds new plays and what the log knows about its own gaps, all at once.
    pub async fn keep_plays(&self, log: &PlayLog, origin: Origin) -> Result<PlaysKept, StoreError> {
        let source = self.account.source;
        if log.plays.iter().any(|play| play.source != source)
            || log.coverage.iter().any(|range| range.source != source)
        {
            return Err(StoreError::OtherAccount);
        }
        let mut result = PlaysKept::default();
        if !self.allows_plays() {
            result.skipped = log.plays.len();
            return Ok(result);
        }
        let new: Vec<_> = log
            .plays
            .iter()
            .filter(|play| is_verified(&play.track.id))
            .map(|play| {
                let record = PlayRecord {
                    at: play.at.into(),
                    song: play.track.id.clone(),
                    origin,
                };
                (key::play(&record), record, &play.track)
            })
            .collect();
        result.skipped = log.plays.len() - new.len();
        let saved = self
            .read(&new.iter().map(|n| n.0.clone()).collect::<Vec<_>>())
            .await?;
        let removed = self
            .read(&new.iter().map(|n| key::deleted(&n.0)).collect::<Vec<_>>())
            .await?;
        let mut items = Vec::new();
        let mut changes = Vec::new();
        for (((key, record, track), saved), removed) in new.into_iter().zip(saved).zip(removed) {
            if removed.is_some() {
                result.skipped += 1;
            } else if saved.is_some() {
                result.already += 1;
            } else {
                result.added += 1;
                items.extend(record::describe_song(track));
                changes.push(Change::Put(key, to_text(&record)));
            }
        }
        changes.extend(self.describe(items, true).await?);
        let known = self.saved_coverage().await?;
        let covered = log.coverage.iter().map(|range| CoverageRecord {
            from: range.start.into(),
            to: range.end.into(),
            result: record::coverage_name(range.result).into(),
        });
        let unsaved = log.plays.iter().filter(|p| !is_verified(&p.track.id));
        let unsaved: Vec<_> = unsaved.map(|play| play.at.into()).collect();
        let mut all = known.clone();
        all.extend(with_holes(covered.collect(), &unsaved));
        let all = merged(all);
        if all != known {
            changes.push(Change::Put(key::COVERAGE.into(), to_text(&all)));
        }
        self.commit(changes).await?;
        Ok(result)
    }

    pub(crate) async fn saved_coverage(&self) -> Result<Vec<CoverageRecord>, StoreError> {
        let text = self.read(&[key::COVERAGE.into()]).await?.remove(0);
        text.map_or(Ok(Vec::new()), |text| from_text(key::COVERAGE, &text))
    }

    /// What is known about recorded times and gaps, oldest first.
    pub async fn coverage(&self) -> Result<Vec<Coverage>, StoreError> {
        let saved = self.saved_coverage().await?;
        let ranges = saved.into_iter().filter_map(|range| {
            Some(Coverage {
                source: self.account.source,
                start: range.from.moment(),
                end: range.to.moment(),
                result: record::coverage_from(&range.result)?,
            })
        });
        Ok(ranges.collect())
    }

    /// Every saved play. `updated` is when the source was last asked.
    pub async fn plays(&self, updated: Moment) -> Result<PlayLog, StoreError> {
        let saved: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
        let ids: Vec<_> = saved.iter().map(|(_, play)| play.song.clone()).collect();
        let tracks = self.tracks(&ids).await?;
        let plays = saved.into_iter().map(|(id, play)| Play {
            source: self.account.source,
            id,
            track: tracks[&play.song].clone(),
            at: play.at.moment(),
        });
        Ok(PlayLog::new(
            plays.collect(),
            self.coverage().await?,
            updated,
        ))
    }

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
        let mut changes = Vec::new();
        for record in keys {
            changes.push(Change::Remove(record.clone()));
            let note = DeletionRecord {
                at_ms: now.utc_ms,
                record,
            };
            changes.push(Change::Put(key::deleted(&note.record), to_text(&note)));
        }
        self.commit(changes).await
    }

    /// Drops what may not be kept any longer. Call it when the app starts.
    pub async fn forget_expired(&self, now: Moment) -> Result<usize, StoreError> {
        // Without permission nothing may stay, not even for a moment.
        let expired = |rule: Retention, at: i64| match rule {
            Retention::Unlimited => false,
            Retention::Denied => true,
            Retention::Limited(time) => {
                now.utc_ms.saturating_sub(at) > i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
            }
        };
        let mut changes = Vec::new();
        for list in [List::Songs, List::Artists] {
            let rule = self.rule(Some(list));
            if rule == Retention::Unlimited {
                continue;
            }
            let prefix = format!("ranking/{}/", record::list_name(list));
            let saved: Vec<(String, RankingRecord)> = self.scan(&prefix).await?;
            let old = saved
                .into_iter()
                .filter(|(_, r)| expired(rule, r.at.utc_ms));
            changes.extend(old.map(|(key, _)| Change::Remove(key)));
        }
        let rule = self.rule(None);
        if rule != Retention::Unlimited {
            let saved: Vec<(String, PlayRecord)> = self.scan(key::PLAYS).await?;
            let old = saved
                .into_iter()
                .filter(|(_, p)| expired(rule, p.at.utc_ms));
            changes.extend(old.map(|(key, _)| Change::Remove(key)));
        }
        let count = changes.len();
        self.commit(changes).await?;
        Ok(count)
    }

    /// Deletes everything of this account, including the notes about removed records.
    pub async fn clear(&self) -> Result<(), StoreError> {
        let keys = self.keys("").await?;
        self.commit(keys.into_iter().map(Change::Remove).collect())
            .await
    }
}
