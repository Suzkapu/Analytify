//! Keeps the answers of a source on this device, as far as its rules allow. Without permission
//! nothing is opened or created, not even an empty database.

use crate::place::{self, Place};
use analytify_collect::KeptSource;
use analytify_core::{Moment, Retention, Source, StorageRules};
use analytify_platform::{self as platform, FileSaved, Store};
use analytify_settings::{Added, Export, SavedProblem, SavedState};
use analytify_storage::{Archive, Engine, Gate, Origin, StoreError, Table, wipe};
use analytify_ui::Language;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Written before the first record, so that data can be found and deleted after the rules changed.
const MARKER: &str = "saved";
const PLACE: Place = Place::Music;

/// The place for saved music on this device. Only one window can have it open.
#[derive(Default)]
pub struct Saving {
    engine: RefCell<Option<Rc<dyn Engine>>>,
    kept: RefCell<Option<(KeptSource, Rc<Gate>)>>,
    failed: Cell<bool>,
}

fn allows_something(rules: StorageRules) -> bool {
    [rules.song_rankings, rules.artist_rankings, rules.plays]
        .iter()
        .any(|rule| *rule != Retention::Denied)
}

fn problem(error: StoreError) -> SavedProblem {
    match error {
        StoreError::Blocked => SavedProblem::Blocked,
        StoreError::Damaged(_) => SavedProblem::Damaged,
        StoreError::Newer => SavedProblem::Newer,
        StoreError::OtherAccount => SavedProblem::OtherAccount,
    }
}

impl Saving {
    async fn engine(&self) -> Result<Rc<dyn Engine>, StoreError> {
        platform::write(Store::Device, MARKER, "1").map_err(|_| StoreError::Blocked)?;
        let open = self.engine.borrow().clone();
        if let Some(engine) = open {
            return Ok(engine);
        }
        let engine = place::open(PLACE).await?;
        *self.engine.borrow_mut() = Some(engine.clone());
        Ok(engine)
    }

    /// The source to show. It saves from now on if `rules` allow it, and drops what may not stay.
    /// Without `rules` nobody knows whose music it is. Then nothing is saved and nothing goes.
    pub async fn start(&self, live: Source, rules: Option<StorageRules>, now: Moment) -> Source {
        self.stop();
        let Some(rules) = rules else {
            return live;
        };
        let allowed = allows_something(rules);
        if !allowed && platform::read(Store::Device, MARKER).is_none() {
            return live;
        }
        let Ok(engine) = self.engine().await else {
            self.failed.set(allowed);
            return live;
        };
        let gate = Rc::new(Gate::new(engine));
        match KeptSource::start(
            live.clone().into(),
            gate.clone(),
            Origin::Device,
            rules,
            now,
        )
        .await
        {
            Ok(kept) => {
                *self.kept.borrow_mut() = Some((kept.clone(), gate));
                Source::new(kept)
            }
            // Showing the music matters more than saving it.
            Err(_) => {
                self.failed.set(allowed);
                live
            }
        }
    }

    /// Someone signed out or opened the sample. The records stay, and answers that are still on
    /// their way are not saved any more.
    pub fn stop(&self) {
        self.failed.set(false);
        if let Some((_, gate)) = self.kept.take() {
            gate.set_open(false);
        }
    }

    fn pause(&self, paused: bool) {
        if let Some((_, gate)) = &*self.kept.borrow() {
            gate.set_open(!paused);
        }
    }

    pub fn kept(&self) -> Result<KeptSource, SavedProblem> {
        let kept = self.kept.borrow();
        let kept = kept.as_ref().map(|(kept, _)| kept.clone());
        kept.ok_or(SavedProblem::Blocked)
    }

    pub fn state(&self) -> SavedState {
        match self.kept() {
            Ok(kept) if kept.trouble().is_none() => SavedState::On,
            Ok(_) => SavedState::Failed,
            Err(_) if self.failed.get() => SavedState::Failed,
            Err(_) => SavedState::Off,
        }
    }

    pub async fn export(
        &self,
        what: Export,
        language: Language,
    ) -> Result<FileSaved, SavedProblem> {
        let library = self.kept()?.library().clone();
        let archive = library.export().await.map_err(problem)?;
        let separator = match language {
            Language::De => ';',
            Language::En => ',',
        };
        let day = platform::now().date;
        let start = format!("analytify-{}", archive.source);
        let (name, text) = match what {
            Export::Everything => (format!("{start}-{day}.json"), archive.to_text()),
            Export::Plays => (
                format!("{start}-plays-{day}.csv"),
                archive.table(Table::Plays, separator),
            ),
            Export::Rankings => (
                format!("{start}-rankings-{day}.csv"),
                archive.table(Table::Rankings, separator),
            ),
        };
        Ok(platform::save_file(&name, &text))
    }

    pub async fn import(&self, text: &str) -> Result<Added, SavedProblem> {
        let kept = self.kept()?;
        let archive = Archive::parse(text).map_err(problem)?;
        let imported = kept.import(archive).await.map_err(problem)?;
        Ok(Added {
            rankings: imported.rankings,
            plays: imported.plays,
        })
    }

    pub async fn clear(&self) -> Result<(), SavedProblem> {
        self.kept()?.clear().await.map_err(problem)
    }

    /// Deletes the records of all accounts, also if none of them is signed in.
    pub async fn wipe(&self) -> Result<(), SavedProblem> {
        if platform::read(Store::Device, MARKER).is_none() {
            return Ok(());
        }
        self.pause(true);
        let wiped = match self.engine().await {
            Ok(engine) => wipe(&*engine, None).await,
            // Nobody can read it any more, but it can still go.
            Err(_) => place::delete(PLACE).await,
        };
        if wiped.is_err() {
            self.pause(false);
        }
        wiped.map_err(problem)?;
        self.stop();
        platform::remove(Store::Device, MARKER);
        Ok(())
    }
}

// An app would use the real folder of whoever runs the tests.
#[cfg(all(test, not(feature = "native")))]
mod tests {
    use super::*;
    use analytify_core::{
        Account, Art, Artist, Basis, Capabilities, Completeness, Date, MusicSource, Pending,
        Period, PlayLog, Playlist, PlaylistSong, Ranking, SourceError, SourceId, Track, ready,
    };
    use analytify_storage::{Change, MemoryEngine, Task};

    fn wait<T>(task: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(task).poll(&mut context) {
            std::task::Poll::Ready(value) => value,
            std::task::Poll::Pending => panic!("nothing in here waits"),
        }
    }

    /// Knows one invented artist.
    struct Live {
        account: &'static str,
    }

    impl MusicSource for Live {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                genres: true,
                ..Capabilities::default()
            }
        }
        fn account(&self) -> Pending<Account> {
            ready(Ok(Account {
                source: SourceId::Spotify,
                id: self.account.into(),
                former: None,
            }))
        }
        fn today(&self) -> Date {
            platform::now().date
        }
        fn ranking_dates(&self, _: Period) -> Vec<Date> {
            vec![self.today()]
        }
        fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
            ready(Err(SourceError::Unsupported))
        }
        fn top_artists(&self, period: Period, _: Date) -> Pending<Ranking<Artist>> {
            ready(Ok(Ranking {
                period,
                captured: platform::now(),
                source: SourceId::Spotify,
                completeness: Completeness::Complete,
                basis: Basis::Reported,
                entries: vec![Rc::new(Artist {
                    id: "mira".into(),
                    name: "Mira Vale".into(),
                    genres: None,
                    art: Art::from_text("Mira Vale"),
                    url: None,
                })],
            }))
        }
        fn plays(&self) -> Pending<PlayLog> {
            ready(Err(SourceError::Unsupported))
        }
        fn playlists(&self) -> Pending<Vec<Playlist>> {
            ready(Err(SourceError::Unsupported))
        }
        fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
            ready(Err(SourceError::Unsupported))
        }
    }

    fn rules(artist_rankings: Retention) -> StorageRules {
        StorageRules {
            artist_rankings,
            ..Default::default()
        }
    }
    fn start(saving: &Saving, rule: Retention, account: &'static str) -> Source {
        let live = Source::new(Live { account });
        wait(saving.start(live, Some(rules(rule)), platform::now()))
    }
    fn marked() -> bool {
        platform::read(Store::Device, MARKER).is_some()
    }
    /// How many records there are, no matter whose.
    fn records(saving: &Saving) -> usize {
        let engine = saving.engine.borrow().clone();
        engine.map_or(0, |e| wait(e.keys("".into())).unwrap().len())
    }
    fn look(source: &Source) {
        wait(source.top_artists(Period::FourWeeks, source.today())).unwrap();
    }
    fn named(result: Result<FileSaved, SavedProblem>, expected: &str) -> String {
        let Ok(FileSaved::Downloads(name)) = result else {
            panic!("{result:?}");
        };
        assert_eq!(name, expected);
        platform::read(Store::Tab, &name).unwrap()
    }
    fn file(result: Result<FileSaved, SavedProblem>) -> String {
        named(result, "analytify-spotify-2026-05-14.json")
    }

    #[test]
    fn without_permission_nothing_is_opened_or_left_behind() {
        let saving = Saving::default();
        let live = Source::new(Live { account: "me" });
        let source = wait(saving.start(
            live.clone(),
            Some(rules(Retention::Denied)),
            platform::now(),
        ));
        assert!(source == live);
        look(&source);
        assert!(!marked() && saving.engine.borrow().is_none());
        assert_eq!(saving.state(), SavedState::Off);
        assert_eq!(
            wait(saving.export(Export::Everything, Language::En)),
            Err(SavedProblem::Blocked)
        );
        // Deleting everything works and does not create a place first.
        assert_eq!(wait(saving.wipe()), Ok(()));
        assert!(!marked() && saving.engine.borrow().is_none());
    }

    #[test]
    fn saved_music_can_be_exported_deleted_and_brought_back() {
        let saving = Saving::default();
        look(&start(&saving, Retention::Unlimited, "me"));
        assert!(marked());
        assert_eq!(saving.state(), SavedState::On);
        // Saving takes nothing away from what the source can do.
        let source = start(&saving, Retention::Unlimited, "me");
        assert!(source.capabilities().genres);
        let text = file(wait(saving.export(Export::Everything, Language::En)));
        assert!(text.contains("Mira Vale"));
        assert_eq!(wait(saving.clear()), Ok(()));
        assert!(!file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
        let added = |rankings| Ok(Added { rankings, plays: 0 });
        assert_eq!(wait(saving.import(&text)), added(1));
        assert_eq!(wait(saving.import(&text)), added(0));
        assert_eq!(
            file(wait(saving.export(Export::Everything, Language::En))),
            text
        );
        assert_eq!(wait(saving.import("{}")), Err(SavedProblem::Damaged));
        start(&saving, Retention::Unlimited, "other");
        assert_eq!(wait(saving.import(&text)), Err(SavedProblem::OtherAccount));
    }

    #[test]
    fn tables_are_files_of_their_own() {
        let saving = Saving::default();
        look(&start(&saving, Retention::Unlimited, "me"));
        let rankings = named(
            wait(saving.export(Export::Rankings, Language::En)),
            "analytify-spotify-rankings-2026-05-14.csv",
        );
        assert!(rankings.contains(",artists,4-weeks,1,Mira Vale,"));
        let plays = named(
            wait(saving.export(Export::Plays, Language::De)),
            "analytify-spotify-plays-2026-05-14.csv",
        );
        assert!(plays.contains(";heard_ms;") && !plays.contains("Mira Vale"));
    }

    #[test]
    fn deleting_everything_reaches_every_account_and_works_signed_out() {
        let saving = Saving::default();
        for account in ["me", "other"] {
            look(&start(&saving, Retention::Unlimited, account));
        }
        saving.stop();
        assert_eq!(saving.state(), SavedState::Off);
        assert!(records(&saving) > 0);
        assert_eq!(wait(saving.wipe()), Ok(()));
        assert_eq!(records(&saving), 0);
        assert!(!marked());
    }

    /// The rules of a source can change with an update of the app.
    #[test]
    fn data_goes_as_soon_as_the_permission_is_gone() {
        let saving = Saving::default();
        look(&start(&saving, Retention::Unlimited, "me"));
        let before = records(&saving);
        start(&saving, Retention::Denied, "me");
        assert!(records(&saving) < before);
        assert_eq!(saving.state(), SavedState::Off);
        start(&saving, Retention::Unlimited, "me");
        assert!(!file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
    }

    /// Everyone decides for themselves.
    #[test]
    fn a_permission_that_is_gone_leaves_the_other_accounts_alone() {
        let saving = Saving::default();
        for account in ["me", "other"] {
            look(&start(&saving, Retention::Unlimited, account));
        }
        start(&saving, Retention::Denied, "me");
        start(&saving, Retention::Unlimited, "other");
        assert!(file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
        start(&saving, Retention::Unlimited, "me");
        assert!(!file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
    }

    /// Otherwise a short failure looks like someone who does not want to keep anything.
    #[test]
    fn music_stays_untouched_while_nobody_knows_whose_it_is() {
        let saving = Saving::default();
        look(&start(&saving, Retention::Unlimited, "me"));
        let before = records(&saving);
        let live = Source::new(Live { account: "me" });
        let source = wait(saving.start(live.clone(), None, platform::now()));
        assert!(source == live);
        look(&source);
        assert_eq!(records(&saving), before);
        assert_eq!(saving.state(), SavedState::Off);
        start(&saving, Retention::Unlimited, "me");
        assert!(file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
    }

    #[test]
    fn signing_out_ends_saving_for_answers_on_their_way() {
        let saving = Saving::default();
        let source = start(&saving, Retention::Unlimited, "me");
        saving.stop();
        look(&source);
        start(&saving, Retention::Unlimited, "me");
        assert!(!file(wait(saving.export(Export::Everything, Language::En))).contains("Mira Vale"));
    }

    #[test]
    fn deleting_everything_twice_deletes_twice() {
        let saving = Saving::default();
        for _ in 0..2 {
            look(&start(&saving, Retention::Unlimited, "me"));
            assert!(records(&saving) > 0);
            assert_eq!(wait(saving.wipe()), Ok(()));
            assert_eq!(records(&saving), 0);
        }
    }

    #[test]
    fn an_answer_that_arrives_after_the_deletion_is_not_saved() {
        let saving = Saving::default();
        let source = start(&saving, Retention::Unlimited, "me");
        look(&source);
        assert_eq!(wait(saving.wipe()), Ok(()));
        look(&source);
        assert_eq!(records(&saving), 0);
    }

    /// A place that stops saving, or takes its time.
    #[derive(Default)]
    struct Stubborn {
        inside: MemoryEngine,
        full: Cell<bool>,
        slow: Cell<bool>,
    }

    impl Engine for Stubborn {
        fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
            self.inside.read(keys)
        }
        fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
            self.inside.keys(prefix)
        }
        fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
            self.inside.scan(prefix)
        }
        fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
            if self.full.get() {
                return Box::pin(std::future::ready(Err(StoreError::Blocked)));
            }
            let mut changes = Some(changes);
            Box::pin(std::future::poll_fn(move |context| {
                if self.slow.get() {
                    return std::task::Poll::Pending;
                }
                let changes = changes.take().expect("a commit ends once");
                self.inside.commit(changes).as_mut().poll(context)
            }))
        }
    }

    fn on(place: &Rc<Stubborn>) -> Saving {
        let saving = Saving::default();
        *saving.engine.borrow_mut() = Some(place.clone());
        saving
    }

    #[test]
    fn a_full_device_is_reported_while_the_music_still_shows() {
        let place = Rc::new(Stubborn::default());
        let saving = on(&place);
        let source = start(&saving, Retention::Unlimited, "me");
        place.full.set(true);
        look(&source);
        assert_eq!(saving.state(), SavedState::Failed);
    }

    #[test]
    fn saving_goes_on_after_a_deletion_that_failed() {
        let place = Rc::new(Stubborn::default());
        let saving = on(&place);
        look(&start(&saving, Retention::Unlimited, "other"));
        let source = start(&saving, Retention::Unlimited, "me");
        place.full.set(true);
        assert_eq!(wait(saving.wipe()), Err(SavedProblem::Blocked));
        // The mark stays, so that the music can still be found and deleted.
        assert!(marked());
        place.full.set(false);
        let before = records(&saving);
        look(&source);
        assert!(records(&saving) > before);
        assert_eq!(saving.state(), SavedState::On);
    }

    #[test]
    fn nothing_new_is_saved_while_everything_is_deleted() {
        let place = Rc::new(Stubborn::default());
        let saving = on(&place);
        look(&start(&saving, Retention::Unlimited, "other"));
        let source = start(&saving, Retention::Unlimited, "me");
        let before = records(&saving);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let mut wiping = std::pin::pin!(saving.wipe());
        place.slow.set(true);
        assert!(wiping.as_mut().poll(&mut context).is_pending());
        place.slow.set(false);
        look(&source);
        assert_eq!(records(&saving), before);
        assert_eq!(wait(wiping), Ok(()));
        assert_eq!(records(&saving), 0);
    }

    /// Otherwise nobody could ever get rid of it.
    #[test]
    fn a_damaged_place_is_reported_and_can_be_deleted() {
        let saving = Saving::default();
        platform::write(Store::Tab, place::DAMAGED, "line 1").unwrap();
        look(&start(&saving, Retention::Unlimited, "me"));
        assert_eq!(saving.state(), SavedState::Failed);
        assert_eq!(wait(saving.wipe()), Ok(()));
        assert!(!marked());
        look(&start(&saving, Retention::Unlimited, "me"));
        assert_eq!(saving.state(), SavedState::On);
    }
}
