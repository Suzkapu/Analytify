//! Whoever saves something first waits for a turn, so nobody else saves between reading and saving.

use analytify_core::*;
use analytify_storage::{contract::now, *};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Notes everything that happens without a turn.
#[derive(Default)]
struct Watched {
    engine: MemoryEngine,
    taken: Rc<Cell<bool>>,
    turns: Cell<usize>,
    outside: RefCell<Vec<&'static str>>,
}

impl Watched {
    fn note(&self, what: &'static str) {
        if !self.taken.get() {
            self.outside.borrow_mut().push(what);
        }
    }
}

impl Engine for Watched {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        self.note("read");
        self.engine.read(keys)
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        self.note("keys");
        self.engine.keys(prefix)
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        self.note("scan");
        self.engine.scan(prefix)
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        self.note("commit");
        self.engine.commit(changes)
    }
    fn turn(&self) -> Task<'_, Turn> {
        assert!(!self.taken.replace(true), "a turn inside a turn");
        self.turns.set(self.turns.get() + 1);
        let taken = self.taken.clone();
        Box::pin(std::future::ready(Ok(Turn::new(move || taken.set(false)))))
    }
}

fn artists(at: Moment) -> Ranking<Artist> {
    let artist = Artist {
        id: "mira".into(),
        name: "Mira Vale".into(),
        genres: None,
        art: Art::default(),
        url: None,
    };
    Ranking {
        period: Period::FourWeeks,
        captured: at,
        source: SourceId::Sample,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries: vec![Rc::new(artist)],
    }
}

#[test]
fn everything_that_saves_reads_and_saves_in_one_turn() {
    let engine = Rc::<Watched>::default();
    let account = Account {
        source: SourceId::Sample,
        id: "me".into(),
        former: None,
    };
    let rules = StorageRules {
        song_rankings: Retention::Unlimited,
        artist_rankings: Retention::Unlimited,
        plays: Retention::Unlimited,
        ..Default::default()
    };
    // Through a gate, as the app does it.
    let gate = Rc::new(Gate::new(engine.clone()));
    let library = now(Library::open(gate, account, rules)).unwrap();
    engine.outside.take();
    let at = Moment::new(Date::new(2026, 5, 3), 8, 0);
    let alone = |what: &str| {
        assert_eq!(engine.outside.take(), Vec::<&str>::new(), "{what}");
        assert_eq!(engine.turns.replace(0), 1, "{what}");
        assert!(!engine.taken.get(), "{what}");
    };

    now(library.keep_artists(&artists(at), Origin::Device)).unwrap();
    alone("a ranking");
    let range = Coverage {
        source: SourceId::Sample,
        start: at,
        end: Moment::from_utc(at.utc_ms + 1, 0),
        result: CoverageResult::Recorded,
    };
    let log = PlayLog::new(vec![], vec![range], at);
    now(library.keep_plays(&log, Origin::Device)).unwrap();
    alone("plays");
    let archive = now(library.export()).unwrap();
    engine.outside.take();
    now(library.import(archive)).unwrap();
    alone("an import");
    now(library.forget_expired(at)).unwrap();
    alone("old records");
    now(library.remove_play("play/none", at)).unwrap();
    alone("one play");
    now(library.remove_day(List::Artists, Period::FourWeeks, at.date, at)).unwrap();
    alone("one day");
    now(library.clear()).unwrap();
    alone("one account");
    now(wipe(&*engine, None)).unwrap();
    alone("everyone");
}
