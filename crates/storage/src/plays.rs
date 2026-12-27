//! Decides which plays are new.
//!
//! The same delivery always gives the same time, so there two times are two plays, however close.
//! Another delivery can mean something else by its time. One names the start of a play and one its
//! end. Only then two different times can be one play.

use crate::{Change, DeletionRecord, Library, PlayRecord, Precision, StoreError, key, record};
use analytify_core::{PlayTime, Service};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How far two clocks may differ, in milliseconds. Some deliveries only have whole seconds.
const CLOSE: i64 = 2000;

/// Nothing further apart than a day is compared, so only that part of the history is read.
const REACH: i64 = 86_400_000;

/// What became of a play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fate {
    New,
    Already,
    Removed,
}

/// The first and the last moment of a play as far as they are known. An unknown time can be both.
fn ends(play: &PlayRecord) -> (Option<i64>, Option<i64>) {
    let at = play.at.utc_ms;
    let heard = play.heard_ms.map(i64::from);
    match record::time_from(&play.time) {
        Some(PlayTime::Started) => (Some(at), heard.map(|heard| at + heard)),
        Some(PlayTime::Ended) => (heard.map(|heard| at - heard), Some(at)),
        _ => (Some(at), Some(at)),
    }
}

/// The service of a play that arrived twice. A trace of Spotify is never lost, because such a play
/// must not count in a game.
fn joined_service(play: &PlayRecord, other: &PlayRecord) -> Option<String> {
    let spotify = record::service_name(Service::Spotify);
    let mut both = [play, other].into_iter().filter_map(|p| p.service.as_ref());
    let found = both.clone().find(|service| *service == spotify);
    found.or_else(|| both.next()).cloned()
}

/// Whether one of them was already recognised as the other.
fn paired(a: &PlayRecord, b: &PlayRecord) -> bool {
    a.twin_ms == Some(b.at.utc_ms) || b.twin_ms == Some(a.at.utc_ms)
}

/// Whether two plays of one song can be the same one, although their times mean different things.
fn matches(a: &PlayRecord, b: &PlayRecord) -> bool {
    let exact = |play: &PlayRecord| play.at.precision == Precision::Exact;
    let free = |play: &PlayRecord| play.twin_ms.is_none();
    let far = a.at.utc_ms.abs_diff(b.at.utc_ms) > REACH as u64;
    if far || a.time == b.time || ![a, b].into_iter().all(|play| exact(play) && free(play)) {
        return false;
    }
    let near = |a: Option<i64>, b: Option<i64>| {
        let distance = a.zip(b).map(|(a, b)| a.abs_diff(b));
        distance.is_some_and(|distance| distance <= CLOSE as u64)
    };
    let ((a_start, a_end), (b_start, b_end)) = (ends(a), ends(b));
    near(a_start, b_start) || near(a_end, b_end)
}

/// The plays of a library around some times and the notes about removed ones there, with changes that are not saved yet.
pub(crate) struct Plays {
    saved: BTreeMap<String, PlayRecord>,
    removed: BTreeMap<String, DeletionRecord>,
    changed: BTreeSet<String>,
}

impl Plays {
    /// Everything that `add` and `remove` need for plays at these times.
    pub async fn load(
        library: &Library,
        times: impl Iterator<Item = i64>,
    ) -> Result<Self, StoreError> {
        let mut plays = Self {
            saved: BTreeMap::new(),
            removed: BTreeMap::new(),
            changed: BTreeSet::new(),
        };
        for stretch in key::stretches(times, REACH) {
            plays.saved.extend(library.scan(&stretch).await?);
            let notes = library.scan(&key::deleted(&stretch)).await?;
            let notes = notes.into_iter();
            let notes = notes.map(|(_, note): (_, DeletionRecord)| (note.record.clone(), note));
            plays.removed.extend(notes);
        }
        Ok(plays)
    }

    fn known(&self, key: &str) -> Option<&PlayRecord> {
        let removed = || self.removed.get(key)?.play.as_ref();
        self.saved.get(key).or_else(removed)
    }

    /// Notes that a play also arrived with another time, and takes what that delivery knows better.
    fn pair(&mut self, key: &str, other: &PlayRecord) {
        let removed = self
            .removed
            .get_mut(key)
            .and_then(|note| note.play.as_mut());
        let Some(play) = self.saved.get_mut(key).or(removed) else {
            return;
        };
        let before = play.clone();
        play.twin_ms = Some(other.at.utc_ms);
        play.heard_ms = play.heard_ms.or(other.heard_ms);
        play.service = joined_service(play, other);
        if *play != before {
            self.changed.insert(key.into());
        }
    }

    /// Takes over what a delivery with the same time knows better, such as another device.
    fn complete(&mut self, key: &str, other: &PlayRecord) {
        let Some(play) = self.saved.get_mut(key) else {
            return;
        };
        let before = play.clone();
        play.service = joined_service(play, other);
        play.twin_ms = play.twin_ms.or(other.twin_ms);
        play.heard_ms = play.heard_ms.or(other.heard_ms);
        if *play != before {
            self.changed.insert(key.into());
        }
    }

    /// Adds what is new and says for each play what became of it.
    pub fn add(&mut self, plays: &[PlayRecord]) -> Vec<Fate> {
        let mut fates = vec![Fate::New; plays.len()];
        // Each known play answers for one of the new ones.
        let mut taken = HashSet::new();
        let mut open = Vec::new();
        for (index, play) in plays.iter().enumerate() {
            let key = key::play(play);
            fates[index] = self.fate(&key);
            if fates[index] == Fate::New {
                open.push(index);
            } else {
                self.complete(&key, play);
                taken.insert(key);
            }
        }
        // In the order of time, the first of two repeats finds the first and not the second.
        open.sort_by_key(|index| plays[*index].at.utc_ms);
        let mut of_song: HashMap<String, Vec<String>> = HashMap::new();
        let removed = self
            .removed
            .iter()
            .filter_map(|(key, n)| Some((key, n.play.as_ref()?)));
        let mut all: Vec<_> = self.saved.iter().chain(removed).collect();
        all.sort_by_key(|(_, play)| play.at.utc_ms);
        for (key, play) in all {
            of_song
                .entry(play.song.clone())
                .or_default()
                .push(key.clone());
        }
        for rule in [paired, matches] {
            open.retain(|index| {
                let play = &plays[*index];
                let known = of_song.get(&play.song).into_iter().flatten();
                let same = |key: &&String| {
                    !taken.contains(*key) && self.known(key).is_some_and(|other| rule(play, other))
                };
                let Some(key) = known.into_iter().find(same) else {
                    return true;
                };
                fates[*index] = self.fate(key);
                self.pair(key, play);
                taken.insert(key.clone());
                false
            });
        }
        for index in open {
            let key = key::play(&plays[index]);
            // The same play can be in there twice.
            fates[index] = self.fate(&key);
            if fates[index] == Fate::New {
                self.saved.insert(key.clone(), plays[index].clone());
                self.changed.insert(key);
            } else {
                self.complete(&key, &plays[index]);
            }
        }
        fates
    }

    fn fate(&self, key: &str) -> Fate {
        if self.removed.contains_key(key) {
            Fate::Removed
        } else if self.saved.contains_key(key) {
            Fate::Already
        } else {
            Fate::New
        }
    }

    /// Takes over that a play was removed, here or on another device.
    pub fn remove(&mut self, mut note: DeletionRecord) {
        if self.removed.contains_key(&note.record) {
            return;
        }
        let mut gone = self
            .saved
            .contains_key(&note.record)
            .then(|| note.record.clone());
        if let (None, Some(play)) = (&gone, &mut note.play) {
            let find = |rule: fn(&PlayRecord, &PlayRecord) -> bool| {
                let mut saved = self.saved.iter();
                saved.find(|(_, other)| other.song == play.song && rule(play, other))
            };
            if let Some((key, other)) = find(paired).or_else(|| find(matches)) {
                gone = Some(key.clone());
                play.twin_ms = Some(other.at.utc_ms);
            }
        }
        if let Some(key) = gone {
            self.saved.remove(&key);
            self.changed.insert(key);
        }
        self.changed.insert(note.record.clone());
        self.removed.insert(note.record.clone(), note);
    }

    pub fn changes(&self) -> Vec<Change> {
        let changes = self.changed.iter().flat_map(|key| {
            let play = match self.saved.get(key) {
                Some(play) => Change::Put(key.clone(), crate::library::to_text(play)),
                None => Change::Remove(key.clone()),
            };
            let note = self.removed.get(key);
            let note = note.map(|n| Change::Put(key::deleted(key), crate::library::to_text(n)));
            [Some(play), note]
        });
        changes.flatten().collect()
    }
}
