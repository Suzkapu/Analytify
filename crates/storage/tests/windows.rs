//! Two open windows save at the same moment. Each one has read before the other has written.

use analytify_core::*;
use analytify_storage::*;
use std::{cell::RefCell, rc::Rc};

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("these engines answer at once"),
    }
}

/// Holds changes back until all windows have made up their minds.
#[derive(Default)]
struct Late {
    engine: MemoryEngine,
    waiting: RefCell<Vec<Vec<Change>>>,
}

impl Engine for Late {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        self.engine.read(keys)
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        self.engine.keys(prefix)
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        self.engine.scan(prefix)
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        self.waiting.borrow_mut().push(changes);
        Box::pin(std::future::ready(Ok(())))
    }
}

impl Late {
    fn arrive(&self) {
        for changes in self.waiting.take() {
            wait(self.engine.commit(changes)).unwrap();
        }
    }
}

fn window(engine: &Rc<Late>) -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: "me".into(),
        former: None,
    };
    let rules = StorageRules {
        plays: Retention::Unlimited,
        ..Default::default()
    };
    wait(Library::open(engine.clone(), account, rules)).unwrap()
}

fn at(hour: u16) -> Moment {
    Moment::new(Date::new(2026, 5, 3), hour, 0)
}

fn range(from: u16, to: u16, result: CoverageResult) -> Coverage {
    Coverage {
        source: SourceId::Spotify,
        start: at(from),
        end: at(to),
        result,
    }
}

fn save(window: &Library, coverage: Coverage) {
    let log = PlayLog::new(vec![], vec![coverage], coverage.end);
    wait(window.keep_plays(&log, Origin::Device)).unwrap();
}

#[test]
fn both_windows_keep_what_they_know_about_recorded_times() {
    use CoverageResult::*;
    let engine = Rc::<Late>::default();
    let (one, two) = (window(&engine), window(&engine));
    save(&one, range(8, 10, Recorded));
    engine.arrive();
    save(&one, range(10, 12, Recorded));
    save(&two, range(7, 8, Recorded));
    engine.arrive();
    save(&one, range(13, 14, Recorded));
    save(&two, range(12, 13, Gap));
    engine.arrive();
    let all = [
        range(7, 12, Recorded),
        range(12, 13, Gap),
        range(13, 14, Recorded),
    ];
    for window in [&one, &two] {
        assert_eq!(wait(window.coverage()).unwrap(), all);
    }
    assert_eq!(wait(one.export()).unwrap().coverage.len(), 3);
    // The next change also tidies up. Ranges that touch become one record.
    save(&one, range(12, 13, Recorded));
    engine.arrive();
    assert_eq!(wait(two.coverage()).unwrap(), [range(7, 14, Recorded)]);
    let records = wait(engine.keys(String::new())).unwrap();
    let records = records.iter().filter(|key| key.contains("coverage"));
    assert_eq!(records.count(), 1);
}

#[test]
fn a_play_that_both_windows_save_counts_once() {
    let engine = Rc::<Late>::default();
    let (one, two) = (window(&engine), window(&engine));
    let play = |song: &str, hour| PlayRecord {
        at: at(hour).into(),
        song: song.into(),
        ..Default::default()
    };
    for (window, own) in [(&one, "a"), (&two, "b")] {
        let mut archive = Archive::new("spotify", "me");
        archive.plays = vec![play("both", 8), play(own, 9)];
        archive.items = ["both", own].map(song).to_vec();
        wait(window.import(archive)).unwrap();
    }
    engine.arrive();
    let log = wait(one.plays(at(10))).unwrap();
    let mut titles: Vec<_> = log.plays.iter().map(|p| p.track.title.as_str()).collect();
    titles.sort_unstable();
    assert_eq!(titles, ["Song a", "Song b", "Song both"]);
}

fn song(id: &str) -> Item {
    Item::Song(SongRecord {
        id: id.into(),
        title: format!("Song {id}"),
        ..Default::default()
    })
}
