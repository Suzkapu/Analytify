use crate::catalogue::{Catalogue, noise, pick};
use analytify_core::{
    Account, Art, Artist, Basis, Capabilities, Completeness, Coverage, CoverageResult, Date,
    Moment, MusicSource, NewPlaylist, Owner, Pending, Period, Play, PlayLog, PlayTime, Playlist,
    PlaylistSong, Ranked, Ranking, SourceError, SourceId, Track, ready,
};
use std::{cell::RefCell, rc::Rc};

/// The sample never moves on, so its “today” is a fixed day.
pub const TODAY: (i32, u32, u32) = (2026, 5, 14);

pub struct SampleSource {
    /// Playlists saved while trying the sample. They are gone with it.
    copies: RefCell<Vec<(Playlist, Vec<PlaylistSong>)>>,
    pub(crate) catalogue: Catalogue,
    pub(crate) today: Date,
}

impl Default for SampleSource {
    fn default() -> Self {
        Self {
            copies: RefCell::default(),
            catalogue: Catalogue::new(),
            today: Date::new(TODAY.0, TODAY.1, TODAY.2),
        }
    }
}

/// Orders items by a base popularity that drifts slowly from day to day.
pub fn ranked<T>(items: &[Rc<T>], period: Period, day: i32, salt: u32) -> Vec<Rc<T>> {
    // The longer the period, the less a single day changes.
    let (drift, speed) = match period {
        Period::FourWeeks => (0.32, 0.11),
        Period::SixMonths => (0.16, 0.03),
        Period::OneYear => (0.08, 0.012),
    };
    let score = |i: usize| {
        let n = i as u32;
        let base = noise(n, salt + period as u32);
        let phase = noise(n, salt + 50) * std::f64::consts::TAU;
        let pace = 0.4 + noise(n, salt + 51) * 1.6;
        base + drift * (phase + f64::from(day) * speed * pace).sin()
    };
    let mut order: Vec<_> = (0..items.len()).map(|i| (score(i), i)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    order.into_iter().map(|(_, i)| items[i].clone()).collect()
}

/// Puts one entry at a fixed rank.
fn place<T: Ranked>(entries: &mut Vec<Rc<T>>, key: &str, rank: usize) {
    if let Some(at) = entries.iter().position(|e| e.key() == key) {
        let entry = entries.remove(at);
        entries.insert(rank - 1, entry);
    }
}

impl SampleSource {
    pub(crate) fn songs(&self, period: Period, date: Date) -> Vec<Rc<Track>> {
        let mut entries = ranked(
            &self.catalogue.tracks,
            period,
            date.days_since(self.today),
            10,
        );
        // The example from the getting started guide: 18 on 7 May, 6 on 14 May.
        if period == Period::FourWeeks {
            let song = self.catalogue.track("Uferlicht");
            match self.today.days_since(date) {
                0 => place(&mut entries, &song.id, 6),
                1..=3 => place(&mut entries, &song.id, 9),
                4..=6 => place(&mut entries, &song.id, 13),
                7 => place(&mut entries, &song.id, 18),
                _ => place(&mut entries, &song.id, 31),
            }
        }
        entries.truncate(100);
        entries
    }

    fn log(&self) -> PlayLog {
        let now = Moment::new(self.today, 12, 24);
        let since = self.today.plus(-34);
        let gap_start = Moment::new(self.today.plus(-11), 0, 0);
        let gap_end = Moment::new(self.today.plus(-9), 0, 0);
        let mut plays = Vec::new();
        for back in 0..=34 {
            let date = self.today.plus(-back);
            if (gap_start.date..gap_end.date).contains(&date) {
                continue;
            }
            let songs = self.songs(Period::FourWeeks, date);
            let day = back as u32;
            let count = 7 + pick(day, 20, 20);
            let mut minute = 6 * 60 + 40 + pick(day, 21, 90);
            for n in 0..count as u32 {
                // Favourites come up more often. Now and then a song runs twice in a row.
                let repeat = n > 0 && noise(day * 100 + n, 22) > 0.93;
                let track: Rc<Track> = match plays.last() {
                    Some(Play { track, .. }) if repeat => track.clone(),
                    _ => {
                        let position = noise(day * 100 + n, 23).powf(1.8) * songs.len() as f64;
                        songs[(position as usize).min(songs.len() - 1)].clone()
                    }
                };
                let length = track.seconds as usize / 60 + 1;
                let at = Moment::new(date, (minute / 60) as u16, (minute % 60) as u16);
                if minute >= 24 * 60 || at > now {
                    break;
                }
                plays.push(Play {
                    source: SourceId::Sample,
                    id: format!("play-{back}-{n}"),
                    track,
                    at,
                    time: PlayTime::Unknown,
                    heard_ms: None,
                    service: None,
                });
                let pause = if noise(day * 100 + n, 24) > 0.8 {
                    40 + pick(day * 100 + n, 25, 170)
                } else {
                    0
                };
                minute += length + pause;
            }
        }
        let range = |start, end, result| Coverage {
            source: SourceId::Sample,
            start,
            end,
            result,
        };
        PlayLog::new(
            plays,
            vec![
                range(
                    Moment::new(since, 0, 0),
                    gap_start,
                    CoverageResult::Recorded,
                ),
                range(gap_start, gap_end, CoverageResult::Gap),
                range(gap_end, now, CoverageResult::Recorded),
            ],
            now,
        )
    }

    fn list(&self) -> Vec<Playlist> {
        let entry = |id: &str, name: &str, owner: Owner, count: Option<u32>| Playlist {
            id: id.into(),
            name: name.into(),
            owner,
            count,
            favourites: id == "favourites",
            mark: None,
            art: Art::from_text(name),
            url: None,
        };
        vec![
            entry("favourites", "Lieblingssongs", Owner::Me, Some(96)),
            entry("morning", "Morgens am Fenster", Owner::Me, Some(34)),
            entry("night", "Night Drive", Owner::Me, Some(42)),
            entry("kitchen", "Küchenparty", Owner::Me, Some(58)),
            entry("focus", "Konzentriert, ohne Worte", Owner::Me, Some(27)),
            entry("archive", "Alles seit 2009", Owner::Me, Some(5200)),
            entry("empty", "Ideen für den Sommer", Owner::Me, Some(0)),
            entry(
                "austria",
                "Neues aus Österreich",
                Owner::Other("Radio Alpenglühen".into()),
                Some(40),
            ),
            entry(
                "commute",
                "Songs for Long Trains",
                Owner::Other("Marlowe Pike".into()),
                None,
            ),
            entry(
                "shared-lena",
                "Lenas Roadtrip",
                Owner::SharedBy("Lena".into()),
                Some(31),
            ),
        ]
    }

    fn songs_in(&self, id: &str) -> Option<Vec<PlaylistSong>> {
        let copies = self.copies.borrow();
        let copy = copies.iter().find(|(list, _)| list.id == id);
        copy.map(|(_, songs)| songs.clone())
            .or_else(|| self.content(id))
    }

    fn content(&self, id: &str) -> Option<Vec<PlaylistSong>> {
        let salt = Art::from_text(id).seed % 1000;
        let count = match id {
            "archive" => 5200,
            "commute" => 23,
            _ => self.list().iter().find(|p| p.id == id)?.count? as usize,
        };
        let tracks = if id == "archive" {
            self.catalogue.archive(count)
        } else {
            let mut order: Vec<_> = (0..self.catalogue.tracks.len()).collect();
            order.sort_by(|a, b| noise(*a as u32, salt).total_cmp(&noise(*b as u32, salt)));
            let songs = order.into_iter().take(count);
            songs.map(|i| self.catalogue.tracks[i].clone()).collect()
        };
        let songs = tracks.into_iter().enumerate().map(|(i, track)| {
            let n = i as u32;
            // One in forty songs has no date, as with very old playlists.
            let known = noise(n, salt + 1) > 0.025;
            let back = (i as i32 * 900 / count.max(1) as i32) + pick(n, salt + 2, 3) as i32;
            PlaylistSong {
                track,
                added: known.then(|| self.today.plus(-back)),
            }
        });
        Some(songs.collect())
    }
}

impl MusicSource for SampleSource {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            history: true,
            playlists: true,
            copies: true,
            saved_rankings: true,
            genres: true,
            analysis: true,
            online: true,
            games: true,
            storage: Default::default(),
        }
    }

    fn account(&self) -> Pending<Account> {
        ready(Ok(Account {
            source: SourceId::Sample,
            id: "sample".into(),
            former: None,
        }))
    }

    fn today(&self) -> Date {
        self.today
    }

    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        let mut back: Vec<i32> = match period {
            Period::FourWeeks => (0..=14).chain((3..=20).map(|week| week * 7)).collect(),
            Period::SixMonths => (0..=26).map(|week| week * 7 + 4).collect(),
            Period::OneYear => (0..=9).map(|month| month * 28 + 9).collect(),
        };
        // Nothing was saved on these two days.
        back.retain(|days| ![10, 11].contains(days));
        back.sort_unstable_by(|a, b| b.cmp(a));
        back.into_iter()
            .map(|days| self.today.plus(-days))
            .collect()
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        ready(Ok(Ranking {
            period,
            captured: Moment::new(date, 12, 0),
            source: SourceId::Sample,
            completeness: Completeness::Complete,
            basis: Basis::Reported,
            entries: self.songs(period, date),
        }))
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        let day = date.days_since(self.today);
        let mut entries = ranked(&self.catalogue.artists, period, day, 30);
        entries.truncate(30);
        ready(Ok(Ranking {
            period,
            captured: Moment::new(date, 12, 0),
            source: SourceId::Sample,
            completeness: Completeness::Complete,
            basis: Basis::Reported,
            entries,
        }))
    }

    fn plays(&self) -> Pending<PlayLog> {
        ready(Ok(self.log()))
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        let copies = self.copies.borrow();
        let mut lists = self.list();
        lists.extend(copies.iter().map(|(playlist, songs)| Playlist {
            count: Some(songs.len() as u32),
            ..playlist.clone()
        }));
        ready(Ok(lists))
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        ready(self.songs_in(id).ok_or(SourceError::Denied))
    }

    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        let mut copies = self.copies.borrow_mut();
        let id = format!("copy-{}", copies.len() + 1);
        let playlist = Playlist {
            id: id.clone(),
            name: name.into(),
            owner: Owner::Me,
            count: None,
            favourites: false,
            mark: None,
            art: Art::from_text(name),
            url: None,
        };
        copies.push((playlist, Vec::new()));
        ready(Ok(NewPlaylist { id, url: None }))
    }

    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        let mut copies = self.copies.borrow_mut();
        let Some((_, content)) = copies.iter_mut().find(|(list, _)| list.id == id) else {
            return ready(Err(SourceError::Denied));
        };
        content.extend(songs.iter().map(|track| PlaylistSong {
            track: track.clone(),
            added: Some(self.today),
        }));
        ready(Ok(()))
    }

    fn playlist_length(&self, id: &str) -> Pending<usize> {
        let length = self.songs_in(id).map(|songs| songs.len());
        ready(length.ok_or(SourceError::Denied))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn matches_the_example_from_the_guide() {
        let sample = SampleSource::default();
        let id = sample.catalogue.track("Uferlicht").id.clone();
        let rank = |back: i32| {
            let entries = sample.songs(Period::FourWeeks, sample.today.plus(-back));
            assert_eq!(entries.len(), 100);
            entries.iter().position(|t| t.id == id).map(|i| i + 1)
        };
        assert_eq!((rank(7), rank(0)), (Some(18), Some(6)));
        let dates = sample.ranking_dates(Period::FourWeeks);
        assert!(dates.is_sorted());
        assert!(dates.contains(&sample.today) && dates.contains(&sample.today.plus(-7)));
    }

    #[test]
    fn a_copy_appears_among_the_playlists_with_its_songs() {
        fn now<T>(mut answer: Pending<T>) -> Result<T, SourceError> {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            match answer.as_mut().poll(&mut context) {
                std::task::Poll::Ready(answer) => answer,
                std::task::Poll::Pending => panic!("nothing waits here"),
            }
        }
        let sample = SampleSource::default();
        let before = now(sample.playlists()).unwrap().len();
        let songs: Vec<_> = sample.catalogue.tracks[..3].to_vec();
        let made = now(sample.create_playlist("Mix")).unwrap();
        now(sample.create_playlist("Other")).unwrap();
        now(sample.add_to_playlist(&made.id, &songs[..2])).unwrap();
        assert_eq!(now(sample.playlist_length(&made.id)), Ok(2));
        now(sample.add_to_playlist(&made.id, &songs[2..])).unwrap();
        let lists = now(sample.playlists()).unwrap();
        assert_eq!(lists.len(), before + 2);
        let copy = &lists[before];
        assert_eq!((copy.name.as_str(), copy.count), ("Mix", Some(3)));
        let content = now(sample.playlist_songs(&made.id)).unwrap();
        assert!(content.iter().map(|song| &song.track).eq(&songs));
        // The sample itself cannot be changed.
        let denied = Err(SourceError::Denied);
        assert_eq!(now(sample.add_to_playlist("night", &songs)), denied);
        assert_eq!(now(sample.playlist_length("night")), Ok(42));
    }

    #[test]
    fn plays_are_unique_sorted_and_respect_the_gap() {
        let log = SampleSource::default().log();
        let ids: HashSet<_> = log.plays.iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), log.plays.len());
        assert!(log.plays.is_sorted_by(|a, b| a.at >= b.at));
        let gaps: Vec<_> = log.gap_days().collect();
        assert_eq!(
            gaps,
            [log.updated.date.plus(-11), log.updated.date.plus(-10)]
        );
        assert!(log.plays.iter().all(|p| !gaps.contains(&p.at.date)));
        assert!(log.plays.iter().all(|p| p.at <= log.updated));
        let first_day = log.updated.date.plus(-34);
        assert_eq!(log.since(), Some(first_day));
        assert_eq!(log.coverage[0].start.date, first_day);
        assert_eq!(log.plays.last().map(|p| p.at.date), Some(first_day));
    }

    #[test]
    fn the_sample_shows_every_page() {
        let can = SampleSource::default().capabilities();
        assert!(can.history && can.playlists && can.saved_rankings);
        assert!(can.analysis && can.genres && can.online && can.games);
    }

    #[test]
    fn playlists_hold_as_many_songs_as_they_say() {
        let sample = SampleSource::default();
        for playlist in sample.list() {
            let songs = sample.content(&playlist.id).expect("content");
            if let Some(count) = playlist.count {
                assert_eq!(songs.len(), count as usize, "{}", playlist.name);
            }
            let ids: HashSet<_> = songs.iter().map(|s| &s.track.id).collect();
            assert_eq!(ids.len(), songs.len());
        }
        let titles: HashSet<_> = sample
            .content("archive")
            .unwrap()
            .into_iter()
            .map(|s| s.track.title.clone())
            .collect();
        assert_eq!(titles.len(), 5200);
    }
}
