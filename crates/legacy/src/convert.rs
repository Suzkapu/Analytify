use crate::row::Row;
use analytify_core::{Date, isrc};
use analytify_storage::{Archive, Item, Origin, PlayRecord, Precision, RankingRecord, Stamp};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Problem {
    /// This line cannot be read or does not fit to the ones before.
    Line(usize),
    /// The end is missing. Export it again.
    Incomplete,
}

/// Only counts, so that it can be shown to anyone.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Report {
    pub rankings: usize,
    pub plays: usize,
    /// Empty days that another table could fill.
    pub filled: usize,
    /// Empty days that stay empty.
    pub empty: usize,
    /// Days where both tables have a list and the lists differ. Both are kept.
    pub differing: usize,
    /// Lists with missing or repeated places. They are left out.
    pub broken: usize,
    /// Lists of a day that can still change. The next run takes them.
    pub unfinished: usize,
    /// Plays that follow the same song within two seconds. They are kept.
    pub close: usize,
}

/// Two plays of one song this close together, in milliseconds, are worth a look.
const CLOSE: i64 = 2000;

/// A list and the day it belonged to.
type Place = (String, String, Date);

#[derive(Default)]
struct Person {
    today: Option<Date>,
    snapshots: BTreeMap<Place, Vec<Vec<String>>>,
    history: BTreeMap<Place, Vec<(Stamp, Vec<String>)>>,
    plays: BTreeSet<(i64, String, i16)>,
    report: Report,
}

/// The IDs in order, or `None` if a place is missing or an ID appears twice.
fn in_order(entries: Vec<(u32, String)>) -> Option<Vec<String>> {
    let mut seen = HashSet::new();
    let fits = |(index, (rank, id)): (usize, &(u32, String))| {
        *rank as usize == index + 1 && seen.insert(id.clone())
    };
    entries
        .iter()
        .enumerate()
        .all(fits)
        .then(|| entries.into_iter().map(|(_, id)| id).collect())
}

fn period(range: &str) -> Option<String> {
    let name = match range {
        "short_term" => "4-weeks",
        "medium_term" => "6-months",
        "long_term" => "1-year",
        _ => return None,
    };
    Some(name.into())
}

/// When a list was really saved. The old app wrote 01:00 if it only knew the day.
fn stamp(utc_ms: i64, offset_minutes: i16) -> (Date, Stamp) {
    const HOUR: i64 = 3_600_000;
    let exact = Stamp {
        utc_ms,
        offset_minutes,
        precision: Precision::Exact,
    };
    // The old day began at 01:00.
    let day = Stamp {
        utc_ms: utc_ms - HOUR,
        ..exact
    }
    .day();
    let at = exact.moment();
    let invented = at.minute == 60 && utc_ms.rem_euclid(60_000) == 0;
    // A time after midnight would move the list to the next day.
    if invented || at.date != day {
        (day, Stamp::of_day(day))
    } else {
        (day, exact)
    }
}

impl Person {
    fn is_open(&mut self, day: Date) -> bool {
        let open = self.today.is_none_or(|today| day >= today);
        self.report.unfinished += usize::from(open);
        open
    }

    fn archive(mut self, account: &str, items: &HashMap<(&str, &str), &Item>) -> (Archive, Report) {
        let mut archive = Archive::of_previous_app("spotify", account);
        let mut add = |place: &Place, at: Stamp, entries: Vec<String>| {
            archive.rankings.push(RankingRecord {
                list: place.0.clone(),
                period: place.1.clone(),
                at,
                completeness: "unknown".into(),
                basis: "reported".into(),
                origin: Origin::PreviousApp,
                entries,
            });
        };
        for (place, lists) in self.snapshots {
            let mut history = self.history.remove(&place).unwrap_or_default();
            for entries in lists {
                if entries.is_empty() {
                    let filled = !history.is_empty();
                    self.report.filled += usize::from(filled);
                    self.report.empty += usize::from(!filled);
                    continue;
                }
                let same = history.iter().position(|(_, other)| *other == entries);
                let at = match same {
                    Some(index) => history.remove(index).0,
                    None => {
                        self.report.differing += usize::from(!history.is_empty());
                        Stamp::of_day(place.2)
                    }
                };
                add(&place, at, entries);
            }
            history
                .into_iter()
                .for_each(|(at, entries)| add(&place, at, entries));
        }
        for (place, lists) in self.history {
            lists
                .into_iter()
                .for_each(|(at, entries)| add(&place, at, entries));
        }
        // Two profiles of one person often have the same list.
        let mut seen = HashSet::new();
        archive.rankings.retain(|r| {
            let at = (r.at.utc_ms, r.at.day());
            seen.insert((r.list.clone(), r.period.clone(), at, r.entries.clone()))
        });
        archive
            .rankings
            .sort_by_key(|r| (r.at.utc_ms, r.list.clone(), r.period.clone()));

        let mut last: HashMap<&str, i64> = HashMap::new();
        for (utc_ms, song, offset_minutes) in &self.plays {
            let before = last.insert(song, *utc_ms);
            self.report.close += usize::from(before.is_some_and(|b| utc_ms - b < CLOSE));
            archive.plays.push(PlayRecord {
                at: Stamp {
                    utc_ms: *utc_ms,
                    offset_minutes: *offset_minutes,
                    precision: Precision::Exact,
                },
                song: song.clone(),
                origin: Origin::PreviousApp,
                // Spotify never said what this time means.
                ..PlayRecord::default()
            });
        }

        let mut used = BTreeSet::new();
        for ranking in &archive.rankings {
            let kind = if ranking.list == "songs" {
                "song"
            } else {
                "artist"
            };
            used.extend(ranking.entries.iter().map(|id| (kind, id.as_str())));
        }
        used.extend(archive.plays.iter().map(|p| ("song", p.song.as_str())));
        let albums: Vec<_> = used
            .iter()
            .filter_map(|key| match items.get(key) {
                Some(Item::Song(song)) => Some(("album", song.album.as_deref()?)),
                _ => None,
            })
            .collect();
        used.extend(albums);
        let found = used.iter().filter_map(|key| items.get(key));
        archive.items = found.map(|item| (*item).clone()).collect();

        self.report.rankings = archive.rankings.len();
        self.report.plays = archive.plays.len();
        (archive, self.report)
    }
}

/// Reads the result of `export.sql`. Each verified account becomes one archive, in the order of
/// their IDs.
pub fn convert(text: &str) -> Result<Vec<(Archive, Report)>, Problem> {
    let mut people: BTreeMap<String, Person> = BTreeMap::new();
    let mut items = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let bad = || Problem::Line(index + 1);
        match serde_json::from_str(line).map_err(|_| bad())? {
            Row::Account { account, today } => {
                let today = Date::parse(&today).ok_or_else(bad)?;
                let person = people.entry(account).or_default();
                person.today = Some(person.today.map_or(today, |other| other.min(today)));
            }
            Row::Snapshot {
                account,
                list,
                range,
                day,
                entries,
            } => {
                let person = people.get_mut(&account).ok_or_else(bad)?;
                let day = Date::parse(&day).ok_or_else(bad)?;
                let place = (list, period(&range).ok_or_else(bad)?, day);
                if person.is_open(day) {
                    continue;
                }
                match in_order(entries) {
                    Some(ids) => person.snapshots.entry(place).or_default().push(ids),
                    None => person.report.broken += 1,
                }
            }
            Row::History {
                account,
                list,
                range,
                utc_ms,
                offset,
                entries,
            } => {
                let person = people.get_mut(&account).ok_or_else(bad)?;
                let (day, at) = stamp(utc_ms, offset);
                let place = (list, period(&range).ok_or_else(bad)?, day);
                if person.is_open(day) {
                    continue;
                }
                match in_order(entries) {
                    Some(ids) => person.history.entry(place).or_default().push((at, ids)),
                    None => person.report.broken += 1,
                }
            }
            Row::Play {
                account,
                song,
                utc_ms,
                offset,
            } => {
                let person = people.get_mut(&account).ok_or_else(bad)?;
                person.plays.insert((utc_ms, song, offset));
            }
            Row::Item { mut item } => {
                if let Item::Song(song) = &mut item {
                    song.isrc = song.isrc.as_deref().and_then(isrc);
                }
                items.push(item);
            }
        }
    }
    let items: HashMap<_, _> = items.iter().map(|i| ((i.kind(), i.id()), i)).collect();
    if items.is_empty() {
        return Err(Problem::Incomplete);
    }
    let all: Vec<_> = people
        .into_iter()
        .map(|(account, person)| person.archive(&account, &items))
        .collect();
    // An archive that the app would refuse means that something is missing at the end.
    if all.iter().any(|(archive, _)| archive.check().is_err()) {
        return Err(Problem::Incomplete);
    }
    Ok(all)
}
