//! The server for sync and collecting as a stand-in, without a network. Everything is invented.

use crate::server::{Fault, Pending, Question, Server, Way};
use analytify_core::{Account, Date, Moment, SourceId};
use analytify_storage::{
    Archive, Item, Library, MemoryEngine, Origin, PlayRecord, RankingRecord, SongRecord,
    contract::now as wait,
};
use analytify_sync::{AGREED, Centre, exchange};
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub const HOUR: i64 = 3_600_000;
pub const START: i64 = 1_777_802_400_000;

pub fn library() -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: "me".into(),
        former: None,
    };
    wait(Library::open(
        Rc::<MemoryEngine>::default(),
        account,
        AGREED,
    ))
    .unwrap()
}

pub fn play(library: &Library, hour: i64) {
    let mut archive = Archive::new("spotify", "me");
    archive.items = vec![Item::Song(SongRecord {
        id: "a".into(),
        title: "Uferlicht".into(),
        ..Default::default()
    })];
    archive.plays = vec![PlayRecord {
        at: Moment::from_utc(START + hour * HOUR, 0).into(),
        song: "a".into(),
        ..Default::default()
    }];
    wait(library.import(archive)).unwrap();
}

/// A list of songs from an earlier day.
pub fn ranking(library: &Library, date: Date) {
    let mut archive = Archive::new("spotify", "me");
    archive.items = vec![Item::Song(SongRecord {
        id: "a".into(),
        title: "Uferlicht".into(),
        ..Default::default()
    })];
    archive.rankings = vec![RankingRecord {
        list: "songs".into(),
        period: "4-weeks".into(),
        at: Moment::new(date, 9, 0).into(),
        completeness: "complete".into(),
        basis: "reported".into(),
        origin: Origin::Server,
        entries: vec!["a".into()],
    }];
    wait(library.import(archive)).unwrap();
}

pub fn plays(library: &Library) -> usize {
    wait(library.export()).unwrap().plays.len()
}

type Interruption = Box<dyn Fn(&Question)>;

/// The server, with one account.
pub struct Office {
    pub library: Library,
    pub generation: RefCell<String>,
    pub keys: RefCell<Vec<String>>,
    pub made: Cell<usize>,
    pub collecting: RefCell<Option<serde_json::Value>>,
    pub asked: RefCell<Vec<Question>>,
    pub faults: RefCell<Vec<Fault>>,
    /// Every question about this gets the same fault until it is taken away.
    pub refused: RefCell<Option<(&'static str, Fault)>>,
    /// Happens while the answer is on its way.
    pub meanwhile: RefCell<Option<Interruption>>,
}

impl Office {
    pub fn new() -> Rc<Self> {
        Rc::new(Self {
            library: library(),
            generation: RefCell::new("one".into()),
            keys: RefCell::default(),
            made: Cell::new(0),
            collecting: RefCell::default(),
            asked: RefCell::default(),
            faults: RefCell::default(),
            refused: RefCell::default(),
            meanwhile: RefCell::default(),
        })
    }

    /// Someone deletes everything of this account.
    pub fn start_over(&self) {
        *self.generation.borrow_mut() = "two".into();
        self.collecting.take();
        wait(self.library.clear()).unwrap();
    }

    pub fn refuses(&self, path: &'static str, fault: Fault) {
        self.refused.replace(Some((path, fault)));
    }

    pub fn paths(&self) -> Vec<String> {
        let paths = |q: &Question| format!("{:?} {}", q.way, q.path);
        self.asked.take().iter().map(paths).collect()
    }

    pub fn answer(&self, question: &Question) -> Result<String, Fault> {
        if !self.faults.borrow().is_empty() {
            return Err(self.faults.borrow_mut().remove(0));
        }
        if let Some((path, fault)) = *self.refused.borrow()
            && question.path.starts_with(path)
        {
            return Err(fault);
        }
        if question.path == "/devices" {
            assert_eq!(question.body, r#"{"access":"access-me"}"#);
            self.made.set(self.made.get() + 1);
            let key = format!("key-{}", self.made.get());
            self.keys.borrow_mut().push(key.clone());
            return Ok(json!({ "key": key }).to_string());
        }
        let key = question.key.clone().unwrap_or_default();
        if !self.keys.borrow().contains(&key) {
            return Err(Fault::SignedOut);
        }
        let done = Ok("{}".to_string());
        match (question.way, question.path.as_str()) {
            (Way::Get, "/status") => Ok(
                json!({ "generation": "g", "collecting": *self.collecting.borrow() }).to_string(),
            ),
            (Way::Get, "/marks") => {
                let centre = Centre {
                    generation: self.generation.borrow().clone(),
                    marks: wait(self.library.marks()).unwrap(),
                };
                Ok(serde_json::to_string(&centre).unwrap())
            }
            (Way::Put, "/collecting") => {
                *self.collecting.borrow_mut() = Some(json!({"since_ms": 0, "last_ms": START}));
                done
            }
            (Way::Delete, "/collecting") => {
                self.collecting.take();
                done
            }
            (Way::Delete, "/device") => {
                self.keys.borrow_mut().retain(|own| *own != key);
                done
            }
            (Way::Delete, "/data") => {
                self.start_over();
                done
            }
            (Way::Post, path) => {
                let (_, part) = path[7..].split_once('/').unwrap();
                let sent = Some(&*question.body).filter(|sent| !sent.is_empty());
                Ok(wait(exchange(&self.library, part, sent)).unwrap())
            }
            other => panic!("{other:?}"),
        }
    }
}

impl Server for Rc<Office> {
    fn ask(&self, question: Question) -> Pending<String> {
        let answer = self.answer(&question);
        if let Some(meanwhile) = &*self.meanwhile.borrow() {
            meanwhile(&question);
        }
        self.asked.borrow_mut().push(question);
        Box::pin(std::future::ready(answer))
    }
}
