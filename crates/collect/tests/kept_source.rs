//! A source that forgets, and what is left of it afterwards. All names are invented.

use analytify_collect::{KeptSource, NotKept};
use analytify_core::*;
use analytify_storage::{Engine, Library, List, MemoryEngine, Origin};
use std::{cell::RefCell, rc::Rc};

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("nothing in here waits"),
    }
}

/// Like Spotify, it only knows the current lists and a few recent plays.
#[derive(Clone)]
struct Forgetful(Rc<RefCell<State>>);

struct State {
    now: Moment,
    songs: Vec<&'static str>,
    plays: Vec<(&'static str, Moment)>,
    error: Option<SourceError>,
    calls: usize,
    refreshed: bool,
    storage: StorageRules,
    completeness: Completeness,
    artists: bool,
    /// The permanent ID, if the source has one.
    account: Option<&'static str>,
}

impl Forgetful {
    fn answer<T: 'static>(&self, value: impl FnOnce(&State) -> T) -> Pending<T> {
        let mut state = self.0.borrow_mut();
        state.calls += 1;
        ready(state.error.map_or_else(|| Ok(value(&state)), Err))
    }
    fn list<T>(state: &State, period: Period, entries: Vec<Rc<T>>) -> Ranking<T> {
        Ranking {
            period,
            captured: state.now,
            source: SourceId::Spotify,
            completeness: state.completeness,
            basis: Basis::Reported,
            entries,
        }
    }
}

impl MusicSource for Forgetful {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            history: true,
            storage: self.0.borrow().storage,
            ..Default::default()
        }
    }
    fn account(&self) -> Pending<Account> {
        let id = self.0.borrow().account.ok_or(SourceError::Unsupported);
        ready(id.map(|id| Account {
            source: SourceId::Spotify,
            id: id.into(),
            former: None,
        }))
    }
    fn today(&self) -> Date {
        self.0.borrow().now.date
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }
    fn top_songs(&self, period: Period, _: Date) -> Pending<Ranking<Track>> {
        self.answer(|s| Self::list(s, period, s.songs.iter().map(|id| track(id)).collect()))
    }
    fn top_artists(&self, period: Period, _: Date) -> Pending<Ranking<Artist>> {
        if !self.0.borrow().artists {
            return ready(Err(SourceError::Unsupported));
        }
        self.answer(|s| {
            let artist = Artist {
                id: "mira".into(),
                name: "Mira Vale".into(),
                genres: None,
                art: Art::from_text("Mira Vale"),
                url: None,
            };
            Self::list(s, period, vec![Rc::new(artist)])
        })
    }
    fn plays(&self) -> Pending<PlayLog> {
        self.answer(|s| {
            let plays = s.plays.iter().enumerate().map(|(index, (id, at))| Play {
                source: SourceId::Spotify,
                id: format!("batch-{index}"),
                track: track(id),
                at: *at,
                time: PlayTime::Unknown,
                heard_ms: None,
                service: None,
            });
            PlayLog::new(plays.collect(), vec![], s.now)
        })
    }
    fn refresh(&self) {
        self.0.borrow_mut().refreshed = true;
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.answer(|_| vec![])
    }
    fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
        self.answer(|_| vec![])
    }
    fn obstacle(&self, _: &Track) -> Option<Obstacle> {
        Some(Obstacle::Podcast)
    }
    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        let id = name.to_string();
        self.answer(|_| NewPlaylist { id, url: None })
    }
    fn add_to_playlist(&self, _: &str, _: &[Rc<Track>]) -> Pending<()> {
        self.answer(|_| ())
    }
    fn playlist_length(&self, id: &str) -> Pending<usize> {
        let length = id.len();
        self.answer(|_| length)
    }
}

fn track(id: &str) -> Rc<Track> {
    Rc::new(Track {
        id: id.into(),
        title: format!("Song {id}"),
        artists: vec![],
        album: Rc::new(Album {
            id: "n".into(),
            title: "Nordwind".into(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::from_text("Nordwind"),
            url: None,
        }),
        seconds: 200,
        explicit: false,
        url: None,
        isrc: None,
    })
}

const ALLOWED: StorageRules = StorageRules {
    song_rankings: Retention::Unlimited,
    artist_rankings: Retention::Unlimited,
    plays: Retention::Unlimited,
    playlists: Retention::Denied,
};

fn at(day: u32, hour: u16) -> Moment {
    Moment::new(Date::new(2026, 5, day), hour, 0)
}

fn day(day: u32) -> Date {
    Date::new(2026, 5, day)
}

fn forgetful(storage: StorageRules) -> Forgetful {
    Forgetful(Rc::new(RefCell::new(State {
        now: at(3, 12),
        songs: vec!["a", "b"],
        plays: vec![("a", at(3, 10)), ("b", at(3, 11))],
        error: None,
        calls: 0,
        refreshed: false,
        storage,
        completeness: Completeness::Complete,
        artists: true,
        account: Some("me"),
    })))
}

/// The source and everything saved on this device, as it is after starting the app.
fn start(live: &Forgetful, engine: &Rc<MemoryEngine>) -> KeptSource {
    try_start(live, engine).unwrap()
}

fn try_start(live: &Forgetful, engine: &Rc<MemoryEngine>) -> Result<KeptSource, NotKept> {
    let (now, rules) = (live.0.borrow().now, live.0.borrow().storage);
    start_with(live, engine, rules, now)
}

fn start_with(
    live: &Forgetful,
    engine: &Rc<MemoryEngine>,
    rules: StorageRules,
    now: Moment,
) -> Result<KeptSource, NotKept> {
    wait(KeptSource::start(
        Rc::new(live.clone()),
        engine.clone(),
        Origin::Device,
        rules,
        now,
    ))
}

/// Every key in the storage, whoever it belongs to.
fn traces(engine: &MemoryEngine) -> usize {
    wait(engine.keys(String::new())).unwrap().len()
}

fn songs(source: &KeptSource, date: Date) -> Result<Vec<String>, SourceError> {
    let ranking = wait(source.top_songs(Period::FourWeeks, date))?;
    Ok(ranking.entries.iter().map(|t| t.id.clone()).collect())
}

fn plays(source: &KeptSource) -> Vec<String> {
    let log = wait(source.plays()).unwrap();
    log.plays.iter().map(|p| p.track.id.clone()).collect()
}

#[test]
fn yesterday_is_still_there_after_the_source_forgot_it() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    assert!(source.capabilities().saved_rankings);
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);

    live.0.borrow_mut().now = at(4, 12);
    live.0.borrow_mut().songs = vec!["b", "c"];
    let source = start(&live, &engine);
    assert_eq!(songs(&source, day(4)).unwrap(), ["b", "c"]);
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
    assert_eq!(source.ranking_dates(Period::FourWeeks), [day(3), day(4)]);
    // Today can always be asked for, other days only if they were saved.
    assert_eq!(source.ranking_dates(Period::OneYear), [day(4)]);
    assert_eq!(songs(&source, day(1)), Err(SourceError::Unsupported));
}

#[test]
fn a_new_day_appears_without_a_restart() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    songs(&source, day(3)).unwrap();
    live.0.borrow_mut().now = at(4, 0);
    songs(&source, day(4)).unwrap();
    live.0.borrow_mut().now = at(5, 0);
    assert_eq!(
        source.ranking_dates(Period::FourWeeks),
        [day(3), day(4), day(5)]
    );
}

#[test]
fn plays_add_up_although_the_source_only_knows_the_last_ones() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    assert_eq!(plays(&start(&live, &engine)), ["b", "a"]);
    live.0.borrow_mut().now = at(3, 14);
    live.0.borrow_mut().plays = vec![("b", at(3, 11)), ("a", at(3, 13))];
    let source = start(&live, &engine);
    assert_eq!(plays(&source), ["a", "b", "a"]);
    let log = wait(source.plays()).unwrap();
    // The second answer begins inside the first, so nothing is missing between them.
    assert_eq!(log.coverage.len(), 1);
    assert_eq!(
        (log.coverage[0].start, log.coverage[0].end),
        (at(3, 10), at(3, 14))
    );
    assert_eq!(log.coverage[0].result, CoverageResult::Recorded);
}

#[test]
fn a_time_nobody_recorded_is_shown_as_a_gap() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    plays(&start(&live, &engine));
    live.0.borrow_mut().now = at(9, 14);
    live.0.borrow_mut().plays = vec![("c", at(8, 9))];
    let source = start(&live, &engine);
    let log = wait(source.plays()).unwrap();
    let gap = &log.coverage[1];
    assert_eq!(gap.result, CoverageResult::Gap);
    assert_eq!((gap.start, gap.end), (at(3, 12), at(8, 9)));
    assert_eq!(log.gap_days().count(), 4);
    // Asking again must not move or grow it.
    assert_eq!(wait(source.plays()).unwrap().coverage, log.coverage);
}

#[test]
fn an_empty_answer_says_nothing_about_time() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().plays.clear();
    let source = start(&live, &engine);
    assert!(wait(source.plays()).unwrap().coverage.is_empty());
}

#[test]
fn songs_without_an_id_are_shown_but_not_saved() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().plays = vec![("a", at(3, 10)), ("unverified-1", at(3, 11))];
    assert_eq!(plays(&start(&live, &engine)), ["unverified-1", "a"]);
    live.0.borrow_mut().error = Some(SourceError::Offline);
    assert_eq!(plays(&start(&live, &engine)), ["a"]);
}

#[test]
fn saved_data_stays_readable_offline() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    songs(&source, day(3)).unwrap();
    plays(&source);
    for error in [
        SourceError::Offline,
        SourceError::Busy,
        SourceError::Unreadable,
        SourceError::UsedUp,
        SourceError::Failed,
    ] {
        live.0.borrow_mut().error = Some(error);
        assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
        assert_eq!(plays(&source), ["b", "a"]);
        // The screen shows when the source answered last, not when someone looked.
        live.0.borrow_mut().now = at(3, 20);
        assert_eq!(wait(source.plays()).unwrap().updated, at(3, 12));
        // Nothing is saved for this list, so the reason is shown.
        assert_eq!(
            wait(source.top_songs(Period::OneYear, day(3))).err(),
            Some(error)
        );
    }
    let artists = || wait(source.top_artists(Period::SixMonths, day(3)));
    live.0.borrow_mut().error = None;
    live.0.borrow_mut().now = at(3, 21);
    artists().unwrap();
    live.0.borrow_mut().error = Some(SourceError::Offline);
    assert_eq!(artists().unwrap().entries[0].name, "Mira Vale");

    // Signing in again is something only the person can do, so this is never hidden.
    live.0.borrow_mut().error = Some(SourceError::Reconnect);
    assert_eq!(songs(&source, day(3)), Err(SourceError::Reconnect));
    assert_eq!(artists().err(), Some(SourceError::Reconnect));
    assert_eq!(wait(source.plays()).err(), Some(SourceError::Reconnect));
}

#[test]
fn imported_plays_are_visible_before_the_source_ever_answered() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().error = Some(SourceError::Offline);
    let source = start(&live, &engine);
    assert_eq!(wait(source.plays()).err(), Some(SourceError::Offline));
    let play = Play {
        source: SourceId::Spotify,
        id: String::new(),
        track: track("a"),
        at: at(1, 8),
        time: PlayTime::Unknown,
        heard_ms: None,
        service: None,
    };
    let old = PlayLog::new(vec![play], vec![], at(1, 9));
    wait(source.library().keep_plays(&old, Origin::PreviousApp)).unwrap();
    assert_eq!(plays(&source), ["a"]);
    assert_eq!(wait(source.plays()).unwrap().updated, at(1, 8));
}

#[test]
fn without_permission_it_is_the_source_and_nothing_else() {
    let live = forgetful(StorageRules::default());
    let engine = Rc::new(MemoryEngine::default());
    // Someone can still wrap it, for example to look at data that is saved elsewhere.
    let open = || {
        let account = wait(live.account()).unwrap();
        let library = wait(Library::open(engine.clone(), account, Default::default()));
        let live = Rc::new(live.clone());
        wait(KeptSource::open(live, library.unwrap(), Origin::Device)).unwrap()
    };
    let source = open();
    assert!(!source.capabilities().saved_rankings);
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
    assert_eq!(plays(&source), ["b", "a"]);
    let report = wait(source.collect());
    assert_eq!((report.rankings, report.plays), (0, 0));
    let later = open();
    assert_eq!(traces(&engine), 0);
    assert_eq!(later.ranking_dates(Period::FourWeeks), [day(3)]);
    live.0.borrow_mut().error = Some(SourceError::Offline);
    assert_eq!(songs(&later, day(3)), Err(SourceError::Offline));
}

#[test]
fn collecting_takes_everything_once_a_day_and_plays_every_time() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    let report = wait(source.collect());
    assert_eq!((report.rankings, report.plays), (6, 2));
    assert_eq!((report.source, report.storage), (None, None));
    assert_eq!(live.0.borrow().calls, 7);
    live.0.borrow_mut().plays.push(("c", at(3, 12)));
    let report = wait(source.collect());
    assert_eq!((report.rankings, report.plays), (0, 1));
    assert_eq!(live.0.borrow().calls, 8);
    live.0.borrow_mut().now = at(4, 1);
    assert_eq!(wait(source.collect()).rankings, 6);
}

#[test]
fn an_incomplete_list_is_fetched_again_the_same_day() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().completeness = Completeness::Partial;
    live.0.borrow_mut().songs = vec!["a"];
    wait(start(&live, &engine).collect());
    live.0.borrow_mut().now = at(3, 16);
    live.0.borrow_mut().songs = vec!["a", "b"];
    live.0.borrow_mut().completeness = Completeness::Complete;
    let source = start(&live, &engine);
    assert_eq!(wait(source.collect()).rankings, 6);
    assert_eq!(wait(source.collect()).rankings, 0);
    live.0.borrow_mut().error = Some(SourceError::Offline);
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
}

#[test]
fn a_source_without_artists_still_gives_all_songs() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().artists = false;
    let source = start(&live, &engine);
    let report = wait(source.collect());
    assert_eq!((report.rankings, report.source), (3, None));
    for period in Period::ALL {
        let days = wait(source.library().days(List::Songs, period)).unwrap();
        assert_eq!(days, [day(3)]);
    }
}

#[test]
fn collecting_stops_when_the_source_refuses() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    live.0.borrow_mut().error = Some(SourceError::Busy);
    let report = wait(source.collect());
    assert_eq!(report.source, Some(SourceError::Busy));
    // Six more requests would only make it worse.
    assert_eq!(live.0.borrow().calls, 1);
}

#[test]
fn a_full_disk_never_hides_what_the_source_answered() {
    use analytify_storage::{Change, Engine, StoreError, Task};
    struct Full(MemoryEngine);
    impl Engine for Full {
        fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
            self.0.read(keys)
        }
        fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
            self.0.keys(prefix)
        }
        fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
            self.0.scan(prefix)
        }
        fn commit(&self, _: Vec<Change>) -> Task<'_, ()> {
            Box::pin(async { Err(StoreError::Blocked) })
        }
    }
    let live = forgetful(ALLOWED);
    let account = Account {
        source: SourceId::Spotify,
        id: "me".into(),
        former: None,
    };
    let engine = Rc::new(Full(MemoryEngine::default()));
    let library = wait(Library::open(engine, account, ALLOWED)).unwrap();
    let source = wait(KeptSource::open(Rc::new(live), library, Origin::Device)).unwrap();
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
    assert_eq!(plays(&source), ["b", "a"]);
    assert_eq!(wait(source.collect()).storage, Some(StoreError::Blocked));
    assert_eq!(source.trouble(), Some(StoreError::Blocked));
}

#[test]
fn the_library_can_be_read_without_the_source() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    wait(source.collect());
    let days = wait(source.library().days(List::Artists, Period::OneYear)).unwrap();
    assert_eq!(days, [day(3)]);
}

#[test]
fn new_playlists_go_straight_to_the_source() {
    let live = forgetful(ALLOWED);
    let source = start(&live, &Rc::default());
    assert_eq!(wait(source.create_playlist("mix")).unwrap().id, "mix");
    assert_eq!(wait(source.add_to_playlist("mix", &[])), Ok(()));
    assert_eq!(wait(source.playlist_length("mix")), Ok(3));
    assert_eq!(source.obstacle(&track("a")), Some(Obstacle::Podcast));
}

#[test]
fn nothing_is_saved_if_nobody_knows_whose_it_is() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    live.0.borrow_mut().account = None;
    let reason = NotKept::NoAccount(SourceError::Unsupported);
    assert_eq!(try_start(&live, &engine).err(), Some(reason));
    assert_eq!((traces(&engine), live.0.borrow().calls), (0, 0));
}

#[test]
fn each_account_starts_with_its_own_data() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let mine = start(&live, &engine);
    wait(mine.collect());
    assert_eq!(wait(mine.account()).unwrap().id, "me");
    live.0.borrow_mut().account = Some("you");
    let yours = start(&live, &engine);
    assert_eq!(yours.library().account().id, "you");
    assert_eq!(wait(yours.library().export()).unwrap().plays, []);
}

#[test]
fn a_start_drops_what_may_no_longer_stay() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    wait(start(&live, &engine).collect());
    // One hour is allowed from now on, and the first play is two hours old.
    let hour = Retention::Limited(std::time::Duration::from_secs(3600));
    live.0.borrow_mut().storage.plays = hour;
    let source = start(&live, &engine);
    let left = wait(source.library().export()).unwrap();
    assert_eq!((left.plays.len(), left.rankings.len()), (1, 6));

    // Without any permission everything goes and the source is used as it is.
    live.0.borrow_mut().storage = StorageRules::default();
    assert_eq!(try_start(&live, &engine).err(), Some(NotKept::NotAllowed));
    // Only the number of the format is left.
    assert_eq!(traces(&engine), 1);
}

#[test]
fn one_allowed_category_is_enough_to_start() {
    let only = [
        StorageRules {
            plays: Retention::Unlimited,
            ..Default::default()
        },
        StorageRules {
            artist_rankings: Retention::Unlimited,
            ..Default::default()
        },
    ];
    for rules in only {
        assert!(try_start(&forgetful(rules), &Rc::default()).is_ok());
    }
}

#[test]
fn an_imported_or_deleted_day_changes_what_can_be_chosen_at_once() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    songs(&source, day(3)).unwrap();
    let archive = wait(source.library().export()).unwrap();
    live.0.borrow_mut().now = at(5, 12);
    let dates = || source.ranking_dates(Period::FourWeeks);
    assert_eq!(dates(), [day(3), day(5)]);
    wait(source.clear()).unwrap();
    assert_eq!(dates(), [day(5)]);
    let left = wait(source.library().export()).unwrap();
    assert!(left.rankings.is_empty() && left.items.is_empty());
    assert_eq!(wait(source.import(archive.clone())).unwrap().rankings, 1);
    assert_eq!(dates(), [day(3), day(5)]);
    assert_eq!(songs(&source, day(3)).unwrap(), ["a", "b"]);
    assert_eq!(wait(source.import(archive)).unwrap().already, 1);
}

#[test]
fn asking_for_the_latest_data_reaches_the_source() {
    let (live, engine) = (forgetful(ALLOWED), Rc::default());
    let source = start(&live, &engine);
    assert!(!live.0.borrow().refreshed);
    source.refresh();
    assert!(live.0.borrow().refreshed);
}

/// Someone who switches on sync allows more than a source does on its own.
#[test]
fn the_given_rules_count_and_not_those_of_the_source() {
    let live = forgetful(StorageRules::default());
    let engine = Rc::new(MemoryEngine::default());
    let now = live.0.borrow().now;
    assert!(try_start(&live, &engine).is_err());
    let source = start_with(&live, &engine, ALLOWED, now).unwrap();
    assert!(source.capabilities().saved_rankings);
    assert!(wait(source.collect()).rankings > 0);
}

/// Sync adds to the library behind the back of the source.
#[test]
fn days_that_arrive_from_elsewhere_show_up_after_reading_again() {
    let live = forgetful(ALLOWED);
    let (here, there) = (Rc::new(MemoryEngine::default()), Rc::default());
    let source = start(&live, &here);
    let other = start(&live, &there);
    wait(other.collect());
    let archive = wait(other.library().export()).unwrap();
    live.0.borrow_mut().now.date = Date::new(2026, 5, 20);
    let day = other.library().days(List::Songs, Period::FourWeeks);
    let day = wait(day).unwrap()[0];
    wait(source.library().import(archive)).unwrap();
    assert!(!source.ranking_dates(Period::FourWeeks).contains(&day));
    wait(source.reread()).unwrap();
    assert!(source.ranking_dates(Period::FourWeeks).contains(&day));
}
