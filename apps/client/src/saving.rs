//! Keeps the answers of a source on this device, as far as its rules allow. Without permission
//! nothing is opened or created, not even an empty database.

use analytify_collect::{KeptSource, NotKept};
use analytify_core::{Capabilities, Moment, Retention, Source};
use analytify_platform::{self as platform, FileSaved, Store};
use analytify_settings::{Added, SavedProblem, SavedState};
use analytify_storage::{Archive, Engine, Origin, StoreError, wipe};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Written before the first record, so that data can be found and deleted after the rules changed.
const MARKER: &str = "saved";

/// The place for saved music on this device. Only one window can have it open.
#[derive(Default)]
pub struct Saving {
    engine: RefCell<Option<Rc<dyn Engine>>>,
    kept: RefCell<Option<KeptSource>>,
    failed: Cell<bool>,
}

fn allows_something(can: Capabilities) -> bool {
    let rules = can.storage;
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

#[cfg(target_arch = "wasm32")]
async fn open_place() -> Result<Rc<dyn Engine>, StoreError> {
    let engine = analytify_storage::BrowserEngine::open("analytify").await?;
    Ok(Rc::new(engine))
}
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
async fn open_place() -> Result<Rc<dyn Engine>, StoreError> {
    let folder = platform::folder().ok_or(StoreError::Blocked)?;
    let engine = analytify_storage::FileEngine::open(folder.join("music.log"))?;
    Ok(Rc::new(engine))
}
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
async fn open_place() -> Result<Rc<dyn Engine>, StoreError> {
    Ok(Rc::<analytify_storage::MemoryEngine>::default())
}

impl Saving {
    async fn engine(&self) -> Result<Rc<dyn Engine>, StoreError> {
        let open = self.engine.borrow().clone();
        if let Some(engine) = open {
            return Ok(engine);
        }
        platform::write(Store::Device, MARKER, "1").map_err(|_| StoreError::Blocked)?;
        let engine = open_place().await?;
        *self.engine.borrow_mut() = Some(engine.clone());
        Ok(engine)
    }

    /// The source to show. It saves from now on if it may, and drops what may not stay.
    pub async fn start(&self, live: Source, now: Moment) -> Source {
        self.stop();
        let allowed = allows_something(live.capabilities());
        if !allowed && platform::read(Store::Device, MARKER).is_none() {
            return live;
        }
        let started = match self.engine().await {
            Ok(engine) => KeptSource::start(live.clone().into(), engine, Origin::Device, now).await,
            Err(error) => Err(NotKept::Storage(error)),
        };
        match started {
            Ok(kept) => {
                *self.kept.borrow_mut() = Some(kept.clone());
                Source::new(kept)
            }
            // Showing the music matters more than saving it.
            Err(_) => {
                self.failed.set(allowed);
                live
            }
        }
    }

    /// Someone signed out or opened the sample. The records stay.
    pub fn stop(&self) {
        self.failed.set(false);
        self.kept.take();
    }

    fn kept(&self) -> Result<KeptSource, SavedProblem> {
        self.kept.borrow().clone().ok_or(SavedProblem::Blocked)
    }

    pub fn state(&self) -> SavedState {
        match self.kept() {
            Ok(kept) if kept.trouble().is_none() => SavedState::On,
            Ok(_) => SavedState::Failed,
            Err(_) if self.failed.get() => SavedState::Failed,
            Err(_) => SavedState::Off,
        }
    }

    pub async fn export(&self) -> Result<FileSaved, SavedProblem> {
        let library = self.kept()?.library().clone();
        let archive = library.export().await.map_err(problem)?;
        let day = platform::now().date;
        let name = format!("analytify-{}-{}.json", archive.source, day);
        Ok(platform::save_file(&name, &archive.to_text()))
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
        let engine = self.engine().await.map_err(problem)?;
        wipe(&*engine).await.map_err(problem)?;
        self.stop();
        platform::remove(Store::Device, MARKER);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{
        Account, Art, Artist, Basis, Completeness, Date, MusicSource, Pending, Period, PlayLog,
        Playlist, PlaylistSong, Ranking, SourceError, SourceId, StorageRules, Track, ready,
    };

    fn wait<T>(task: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(task).poll(&mut context) {
            std::task::Poll::Ready(value) => value,
            std::task::Poll::Pending => panic!("nothing in here waits"),
        }
    }

    /// Knows one invented artist.
    struct Live {
        rule: Retention,
        account: &'static str,
    }

    impl MusicSource for Live {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                storage: StorageRules {
                    artist_rankings: self.rule,
                    ..Default::default()
                },
                ..Default::default()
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

    fn start(saving: &Saving, rule: Retention, account: &'static str) -> Source {
        let live = Source::new(Live { rule, account });
        wait(saving.start(live, platform::now()))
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
    fn file(result: Result<FileSaved, SavedProblem>) -> String {
        let Ok(FileSaved::Downloads(name)) = result else {
            panic!("{result:?}");
        };
        assert_eq!(name, "analytify-spotify-2026-05-14.json");
        platform::read(Store::Tab, &name).unwrap()
    }

    #[test]
    fn without_permission_nothing_is_opened_or_left_behind() {
        let saving = Saving::default();
        let live = Source::new(Live {
            rule: Retention::Denied,
            account: "me",
        });
        let source = wait(saving.start(live.clone(), platform::now()));
        assert!(source == live);
        look(&source);
        assert!(!marked() && saving.engine.borrow().is_none());
        assert_eq!(saving.state(), SavedState::Off);
        assert_eq!(wait(saving.export()), Err(SavedProblem::Blocked));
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
        let text = file(wait(saving.export()));
        assert!(text.contains("Mira Vale"));
        assert_eq!(wait(saving.clear()), Ok(()));
        assert!(!file(wait(saving.export())).contains("Mira Vale"));
        let added = |rankings| Ok(Added { rankings, plays: 0 });
        assert_eq!(wait(saving.import(&text)), added(1));
        assert_eq!(wait(saving.import(&text)), added(0));
        assert_eq!(file(wait(saving.export())), text);
        assert_eq!(wait(saving.import("{}")), Err(SavedProblem::Damaged));
        start(&saving, Retention::Unlimited, "other");
        assert_eq!(wait(saving.import(&text)), Err(SavedProblem::OtherAccount));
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
        assert!(!file(wait(saving.export())).contains("Mira Vale"));
    }
}
