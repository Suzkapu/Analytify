use crate::window::covered;
use analytify_core::{
    Account, Arrived, Artist, Capabilities, CoverageResult, Date, Moment, MusicSource, NewPlaylist,
    Obstacle, Pending, Period, PlayLog, Playlist, PlaylistSong, Ranking, SourceError, StorageRules,
    Track, is_verified, ready,
};
use analytify_storage::{Archive, Engine, Imported, Kept, Library, List, Origin, StoreError};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

const LISTS: [List; 2] = [List::Songs, List::Artists];

/// Days with a saved list. The screens need them without waiting.
type Days = BTreeMap<(List, Period), BTreeSet<Date>>;

/// What one round of collecting added.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Report {
    pub rankings: usize,
    pub plays: usize,
    /// Why the round ended early.
    pub source: Option<SourceError>,
    pub storage: Option<StoreError>,
}

/// Why answers of a source are not saved. It can still be shown.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotKept {
    /// The rules forbid saving anything.
    NotAllowed,
    /// Nobody can say whose data it is.
    NoAccount(SourceError),
    Storage(StoreError),
}

/// A source whose answers are saved as far as its rules allow. Earlier days come from the library.
///
/// Screens use it like any other source and never learn where an answer comes from.
#[derive(Clone)]
pub struct KeptSource(Rc<Inner>);

struct Inner {
    live: Rc<dyn MusicSource>,
    library: Library,
    origin: Origin,
    days: RefCell<Days>,
    trouble: RefCell<Option<StoreError>>,
    /// How many plays the last answer added.
    added: Cell<usize>,
    /// Whether the last list was new.
    saved: Cell<bool>,
}

/// Whether saved data may stand in for the source. Everything else needs the person to act.
fn passes(error: SourceError) -> bool {
    use SourceError::{Busy, Failed, Offline, Unreadable, UsedUp};
    matches!(error, Offline | Busy | UsedUp | Failed | Unreadable)
}

/// Whether there was an answer. What a source does not offer is no reason to stop.
fn skip_missing<T>(answer: Result<T, SourceError>) -> Result<bool, SourceError> {
    match answer {
        Ok(_) => Ok(true),
        Err(SourceError::Unsupported) => Ok(false),
        Err(error) => Err(error),
    }
}

async fn saved_days(library: &Library) -> Result<Days, StoreError> {
    let mut days = Days::new();
    for list in LISTS {
        for period in Period::ALL {
            let saved = library.days(list, period).await?;
            days.insert((list, period), saved.into_iter().collect());
        }
    }
    Ok(days)
}

impl KeptSource {
    /// Finds out whose data it is, drops what may not stay any longer and saves from then on. `rules`
    /// say what may stay.
    pub async fn start(
        live: Rc<dyn MusicSource>,
        engine: Rc<dyn Engine>,
        origin: Origin,
        rules: StorageRules,
        now: Moment,
    ) -> Result<Self, NotKept> {
        let account = live.account().await.map_err(NotKept::NoAccount)?;
        let library = Library::open(engine, account, rules).await;
        let library = library.map_err(NotKept::Storage)?;
        let forgotten = library.forget_expired(now).await;
        forgotten.map_err(NotKept::Storage)?;
        if !library.allows_plays() && !LISTS.into_iter().any(|list| library.allows(list)) {
            return Err(NotKept::NotAllowed);
        }
        let source = Self::open(live, library, origin).await;
        source.map_err(NotKept::Storage)
    }

    pub async fn open(
        live: Rc<dyn MusicSource>,
        library: Library,
        origin: Origin,
    ) -> Result<Self, StoreError> {
        let days = saved_days(&library).await?;
        Ok(Self(Rc::new(Inner {
            live,
            library,
            origin,
            days: RefCell::new(days),
            trouble: RefCell::new(None),
            added: Cell::new(0),
            saved: Cell::new(false),
        })))
    }

    pub fn library(&self) -> &Library {
        &self.0.library
    }

    /// Adds what is missing here, see `Library::import`.
    pub async fn import(&self, archive: Archive) -> Result<Imported, StoreError> {
        let result = self.0.library.import(archive).await;
        self.reread().await?;
        result
    }

    /// Deletes everything saved of this account. New answers are saved again.
    pub async fn clear(&self) -> Result<(), StoreError> {
        let result = self.0.library.clear().await;
        self.reread().await?;
        result
    }

    /// Finds the days that something else added to the library, such as sync.
    pub async fn reread(&self) -> Result<(), StoreError> {
        let days = saved_days(&self.0.library).await?;
        *self.0.days.borrow_mut() = days;
        Ok(())
    }

    /// Why the last answer could not be saved. Showing it still worked.
    pub fn trouble(&self) -> Option<StoreError> {
        self.0.trouble.borrow().clone()
    }

    /// Takes the plays and every ranking that is missing today. Plays come first, because the
    /// source forgets them within hours.
    pub async fn collect(&self) -> Report {
        let mut report = Report::default();
        report.source = self.collect_all(&mut report).await.err();
        report
    }

    async fn collect_all(&self, report: &mut Report) -> Result<(), SourceError> {
        let inner = &self.0;
        if inner.library.allows_plays() && skip_missing(inner.live_plays().await)? {
            report.plays = inner.added.get();
            report.storage = self.trouble();
        }
        let today = inner.live.today();
        for period in Period::ALL {
            for list in LISTS {
                if !inner.library.allows(list) {
                    continue;
                }
                let settled = inner.library.is_settled(list, period, today).await;
                if settled == Ok(true) {
                    continue;
                }
                inner.saved.set(false);
                let answered = match list {
                    List::Songs => skip_missing(inner.live_songs(period, today).await)?,
                    List::Artists => skip_missing(inner.live_artists(period, today).await)?,
                };
                if answered {
                    report.rankings += usize::from(inner.saved.get());
                    report.storage = report.storage.take().or(self.trouble());
                }
            }
        }
        Ok(())
    }
}

impl Inner {
    fn note(&self, list: List, period: Period, date: Date, kept: Result<Kept, StoreError>) {
        if matches!(kept, Ok(Kept::Saved | Kept::Already)) {
            let mut days = self.days.borrow_mut();
            days.entry((list, period)).or_default().insert(date);
        }
        self.saved.set(matches!(kept, Ok(Kept::Saved)));
        *self.trouble.borrow_mut() = kept.err();
    }

    async fn live_songs(&self, period: Period, date: Date) -> Result<Ranking<Track>, SourceError> {
        let ranking = self.live.top_songs(period, date).await?;
        let kept = self.library.keep_songs(&ranking, self.origin).await;
        self.note(List::Songs, period, ranking.captured.date, kept);
        Ok(ranking)
    }

    async fn live_artists(
        &self,
        period: Period,
        date: Date,
    ) -> Result<Ranking<Artist>, SourceError> {
        let ranking = self.live.top_artists(period, date).await?;
        let kept = self.library.keep_artists(&ranking, self.origin).await;
        self.note(List::Artists, period, ranking.captured.date, kept);
        Ok(ranking)
    }

    /// The answer of the source together with everything saved before.
    async fn live_plays(&self) -> Result<PlayLog, SourceError> {
        self.added.set(0);
        let log = self.live.plays().await?;
        if !self.library.allows_plays() {
            return Ok(log);
        }
        match self.keep_and_join(&log).await {
            Ok(joined) => Ok(joined),
            Err(error) => {
                *self.trouble.borrow_mut() = Some(error);
                Ok(log)
            }
        }
    }

    async fn keep_and_join(&self, log: &PlayLog) -> Result<PlayLog, StoreError> {
        let known = self.library.coverage().await?;
        let log = PlayLog {
            coverage: covered(log, &known),
            ..log.clone()
        };
        let kept = self.library.keep_plays(&log, self.origin).await?;
        self.added.set(kept.added);
        *self.trouble.borrow_mut() = None;
        let saved = self.library.plays(log.updated).await?;
        let shown_only = log.plays.into_iter().filter(|p| !is_verified(&p.track.id));
        let plays = saved.plays.into_iter().chain(shown_only).collect();
        Ok(PlayLog::new(plays, saved.coverage, log.updated))
    }

    async fn saved_plays(&self, reason: SourceError) -> Result<PlayLog, SourceError> {
        let read = async {
            let coverage = self.library.coverage().await?;
            let ranges = coverage.iter().rev();
            let answered = ranges.filter(|r| r.result == CoverageResult::Recorded);
            let mut log = self
                .library
                .plays(Moment::new(self.live.today(), 0, 0))
                .await?;
            // Imported plays can come without any word about coverage.
            let last = answered
                .map(|r| r.end)
                .chain(log.plays.first().map(|p| p.at));
            let Some(last) = last.max_by_key(|at| at.utc_ms) else {
                return Ok(None);
            };
            log.updated = last;
            Ok::<_, StoreError>(Some(log))
        };
        read.await.ok().flatten().ok_or(reason)
    }
}

impl MusicSource for KeptSource {
    fn capabilities(&self) -> Capabilities {
        let can = self.0.live.capabilities();
        let saves = LISTS.into_iter().any(|list| self.0.library.allows(list));
        Capabilities {
            saved_rankings: can.saved_rankings || saves,
            ..can
        }
    }

    fn account(&self) -> Pending<Account> {
        self.0.live.account()
    }

    fn today(&self) -> Date {
        self.0.live.today()
    }

    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        let mut dates: BTreeSet<_> = self.0.live.ranking_dates(period).into_iter().collect();
        for list in LISTS {
            dates.extend(
                self.0
                    .days
                    .borrow()
                    .get(&(list, period))
                    .into_iter()
                    .flatten(),
            );
        }
        dates.into_iter().collect()
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        let inner = self.0.clone();
        Box::pin(async move {
            let mut reason = SourceError::Unsupported;
            if inner.live.ranking_dates(period).contains(&date) {
                match inner.live_songs(period, date).await {
                    Err(error) if passes(error) => reason = error,
                    answer => return answer,
                }
            }
            let saved = inner.library.songs(period, date).await;
            saved.ok().flatten().ok_or(reason)
        })
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        let inner = self.0.clone();
        Box::pin(async move {
            let mut reason = SourceError::Unsupported;
            if inner.live.ranking_dates(period).contains(&date) {
                match inner.live_artists(period, date).await {
                    Err(error) if passes(error) => reason = error,
                    answer => return answer,
                }
            }
            let saved = inner.library.artists(period, date).await;
            saved.ok().flatten().ok_or(reason)
        })
    }

    fn plays(&self) -> Pending<PlayLog> {
        if !self.0.live.capabilities().history {
            return ready(Err(SourceError::Unsupported));
        }
        let inner = self.0.clone();
        Box::pin(async move {
            match inner.live_plays().await {
                Err(error) if passes(error) => inner.saved_plays(error).await,
                answer => answer,
            }
        })
    }

    fn refresh(&self) {
        self.0.live.refresh();
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.0.live.playlists()
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.0.live.playlist_songs(id)
    }

    fn playlist_songs_arriving(&self, id: &str, arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        self.0.live.playlist_songs_arriving(id, arrived)
    }

    fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
        self.0.live.artists(ids)
    }

    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        self.0.live.obstacle(song)
    }

    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        self.0.live.create_playlist(name)
    }

    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        self.0.live.add_to_playlist(id, songs)
    }

    fn playlist_length(&self, id: &str) -> Pending<usize> {
        self.0.live.playlist_length(id)
    }
}
