use crate::{
    Change, CoverageRecord, DeletionRecord, Item, Library, List, PlayRecord, RankingRecord,
    StoreError, key,
    library::to_text,
    plays::{Fate, Plays},
    record,
};
use analytify_core::{Account, Date};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

const NAME: &str = "analytify-archive";
const VERSION: u32 = 1;

/// Everything of one account in one file. It is the export, the way data moves to another device
/// and the only door for data from anywhere else.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Archive {
    format: String,
    version: u32,
    pub source: String,
    /// The verified ID at the source.
    pub account: String,
    /// Whether that is the older ID, which only the previous Analytify used.
    #[serde(default)]
    former: bool,
    #[serde(default)]
    pub rankings: Vec<RankingRecord>,
    #[serde(default)]
    pub plays: Vec<PlayRecord>,
    #[serde(default)]
    pub coverage: Vec<CoverageRecord>,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub deleted: Vec<DeletionRecord>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Imported {
    pub rankings: usize,
    pub plays: usize,
    pub already: usize,
    /// Removed here earlier, or without permission to save.
    pub skipped: usize,
}

fn damaged(what: impl Into<String>) -> StoreError {
    StoreError::Damaged(what.into())
}

impl Archive {
    pub fn new(source: &str, account: &str) -> Self {
        Self {
            format: NAME.into(),
            version: VERSION,
            source: source.into(),
            account: account.into(),
            former: false,
            rankings: Vec::new(),
            plays: Vec::new(),
            coverage: Vec::new(),
            items: Vec::new(),
            deleted: Vec::new(),
        }
    }

    /// Data of the previous Analytify, which only knows the older ID of an account.
    pub fn of_previous_app(source: &str, account: &str) -> Self {
        Self {
            former: true,
            ..Self::new(source, account)
        }
    }

    fn belongs_to(&self, account: &Account) -> bool {
        let id = if self.former {
            account.former.as_ref()
        } else {
            Some(&account.id)
        };
        self.source == record::source_name(account.source) && id == Some(&self.account)
    }

    pub fn to_text(&self) -> String {
        to_text(self)
    }

    /// Reads an archive and checks it completely, so that a bad file changes nothing.
    pub fn parse(text: &str) -> Result<Self, StoreError> {
        #[derive(Deserialize)]
        struct Head {
            format: String,
            version: u32,
        }
        let head: Head = serde_json::from_str(text).map_err(|_| damaged("not an archive"))?;
        if head.format != NAME {
            return Err(damaged("not an archive"));
        }
        if head.version > VERSION {
            return Err(StoreError::Newer);
        }
        let archive: Self = serde_json::from_str(text)
            .map_err(|error| damaged(format!("line {}", error.line())))?;
        archive.check()?;
        Ok(archive)
    }

    /// The first rule that is broken.
    pub fn check(&self) -> Result<(), StoreError> {
        if record::source_from(&self.source).is_none() {
            return Err(damaged("unknown source"));
        }
        let known: HashSet<_> = self.items.iter().map(|i| (i.kind(), i.id())).collect();
        for (index, ranking) in self.rankings.iter().enumerate() {
            let fail = |why: &str| Err(damaged(format!("ranking {}: {why}", index + 1)));
            let kind = match record::list_from(&ranking.list) {
                Some(List::Songs) => "song",
                Some(List::Artists) => "artist",
                None => return fail("unknown list"),
            };
            if record::period_from(&ranking.period).is_none() {
                return fail("unknown period");
            }
            if record::basis_from(&ranking.basis).is_none() {
                return fail("unknown basis");
            }
            if record::completeness_from(&ranking.completeness).is_none() {
                return fail("unknown completeness");
            }
            if ranking.entries.is_empty() {
                return fail("no entries");
            }
            let mut seen = HashSet::new();
            if !ranking.entries.iter().all(|id| seen.insert(id)) {
                return fail("an entry appears twice");
            }
            if !ranking
                .entries
                .iter()
                .all(|id| known.contains(&(kind, id.as_str())))
            {
                return fail("an entry has no description");
            }
        }
        for (index, play) in self.plays.iter().enumerate() {
            if !known.contains(&("song", play.song.as_str())) {
                return Err(damaged(format!("play {}: no description", index + 1)));
            }
            if record::time_from(&play.time).is_none() {
                return Err(damaged(format!("play {}: unknown time", index + 1)));
            }
        }
        Ok(())
    }
}

/// The key of a record that may be removed by an archive, which excludes everything else.
fn removable(record: &str) -> bool {
    let day = || key::day_of(record).and_then(Date::parse);
    record.starts_with(key::PLAYS) || (record.starts_with("ranking/") && day().is_some())
}

impl Library {
    pub async fn export(&self) -> Result<Archive, StoreError> {
        fn values<T>(pairs: Vec<(String, T)>) -> Vec<T> {
            pairs.into_iter().map(|(_, value)| value).collect()
        }
        let account = self.account();
        Ok(Archive {
            rankings: values(self.scan("ranking/").await?),
            plays: values(self.scan(key::PLAYS).await?),
            coverage: self.saved_coverage().await?,
            items: values(self.scan(key::ITEMS).await?),
            deleted: values(self.scan(key::DELETED).await?),
            ..Archive::new(record::source_name(account.source), &account.id)
        })
    }

    /// Adds everything that is missing here. Doing it twice changes nothing the second time.
    pub async fn import(&self, archive: Archive) -> Result<Imported, StoreError> {
        if !archive.belongs_to(self.account()) {
            return Err(StoreError::OtherAccount);
        }
        archive.check()?;
        let _turn = self.turn().await?;
        let mut here: HashSet<_> = self.keys("").await?.into_iter().collect();
        let mut result = Imported::default();
        let mut changes = Vec::new();

        let mut plays = {
            let removed = archive.deleted.iter();
            let removed = removed.filter_map(|note| key::time_of(&note.record));
            let new = archive.plays.iter().map(|play| play.at.utc_ms);
            Plays::load(self, removed.chain(new)).await?
        };

        for note in archive.deleted {
            let key = key::deleted(&note.record);
            if !removable(&note.record) || here.contains(&key) {
                continue;
            }
            if note.record.starts_with(key::PLAYS) {
                plays.remove(note);
                continue;
            }
            for twin in key::twins(&note.record) {
                if here.remove(&twin) {
                    changes.push(Change::Remove(twin));
                }
            }
            changes.push(Change::Put(key.clone(), to_text(&note)));
            here.insert(key);
        }

        let mut used = HashSet::new();
        let mut lists = BTreeMap::new();
        for ranking in &archive.rankings {
            let list = record::list_from(&ranking.list);
            let key = key::ranking(ranking);
            let twins = key::twins(&key);
            let removed = twins.iter().any(|twin| here.contains(&key::deleted(twin)));
            if !list.is_some_and(|list| self.allows(list)) || removed {
                result.skipped += 1;
            } else if twins.iter().any(|twin| here.contains(twin)) {
                result.already += 1;
            } else {
                result.rankings += 1;
                let kind = if list == Some(List::Songs) {
                    "song"
                } else {
                    "artist"
                };
                used.extend(ranking.entries.iter().map(|id| (kind, id.as_str())));
                lists.insert(key.clone(), ranking.clone());
                here.insert(key);
            }
        }
        let gone = changes.iter().filter_map(|change| match change {
            Change::Remove(key) => Some(key.clone()),
            Change::Put(..) => None,
        });
        for key in self.needless(&lists, &gone.collect()).await? {
            if lists.remove(&key).is_some() {
                result.rankings -= 1;
                result.already += 1;
            } else {
                changes.push(Change::Remove(key));
            }
        }
        let lists = lists.iter();
        changes.extend(lists.map(|(key, list)| Change::Put(key.clone(), to_text(list))));
        if self.allows_plays() {
            let fates = plays.add(&archive.plays);
            for (play, fate) in archive.plays.iter().zip(fates) {
                match fate {
                    Fate::New => {
                        result.plays += 1;
                        used.insert(("song", play.song.as_str()));
                    }
                    Fate::Already => result.already += 1,
                    Fate::Removed => result.skipped += 1,
                }
            }
        } else {
            result.skipped += archive.plays.len();
        }
        changes.extend(plays.changes());

        // An archive can be old, so it completes names but does not replace them.
        // Only descriptions that something refers to, and the albums behind the songs.
        let albums: Vec<_> = archive
            .items
            .iter()
            .filter(|item| used.contains(&(item.kind(), item.id())))
            .filter_map(|item| match item {
                Item::Song(song) => Some(("album", song.album.as_deref()?)),
                _ => None,
            })
            .collect();
        used.extend(albums);
        let wanted = archive.items.iter();
        let wanted = wanted.filter(|item| used.contains(&(item.kind(), item.id())));
        changes.extend(self.describe(wanted.cloned().collect(), false).await?);

        if self.allows_plays() {
            changes.extend(self.cover(archive.coverage).await?);
        }
        self.commit_removal(changes).await?;
        // Removals from another device can leave names that nothing needs any more.
        self.commit_removal(self.without(&[]).await?).await?;
        Ok(result)
    }
}
