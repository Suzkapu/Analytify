//! Devices, a place in the middle and a bad connection between them. Everything is invented.

use analytify_core::{Account, Moment, Retention, SourceId, StorageRules};
use analytify_storage::{
    Archive, Item, Library, MemoryEngine, PlayRecord, RankingRecord, SongRecord, StoreError,
    contract::now as wait,
};
use analytify_sync::{Centre, Done, Pending, Problem, Remote, Side, exchange, run};
use std::{cell::RefCell, rc::Rc};

const START: i64 = 1_777_802_400_000;
const DAY: i64 = 86_400_000;

fn library(id: &str) -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: id.into(),
        former: None,
    };
    let rules = StorageRules {
        plays: Retention::Unlimited,
        song_rankings: Retention::Unlimited,
        ..Default::default()
    };
    wait(Library::open(Rc::<MemoryEngine>::default(), account, rules)).unwrap()
}

fn archive(times: &[i64]) -> Archive {
    let mut archive = Archive::new("spotify", "me");
    archive.items = vec![Item::Song(SongRecord {
        id: "a".into(),
        title: "Uferlicht".into(),
        ..Default::default()
    })];
    let plays = times.iter().map(|at| PlayRecord {
        at: Moment::from_utc(*at, 0).into(),
        song: "a".into(),
        ..Default::default()
    });
    archive.plays = plays.collect();
    archive
}

fn device(times: &[i64]) -> Library {
    let library = library("me");
    wait(library.import(archive(times))).unwrap();
    library
}

fn plays(library: &Library) -> usize {
    wait(library.export()).unwrap().plays.len()
}

/// The place in the middle, with a list of what goes wrong next.
struct Middle {
    library: Library,
    generation: RefCell<String>,
    /// What arrived, as part and whether something came along.
    asked: RefCell<Vec<(String, bool)>>,
    faults: RefCell<Vec<Fault>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// Nothing arrives.
    Lost,
    /// It is saved, but the answer never comes back.
    AnswerLost,
    /// The answer is not one of ours.
    Strange,
}

impl Middle {
    fn new() -> Self {
        Self {
            library: library("me"),
            generation: RefCell::new("first".into()),
            asked: RefCell::default(),
            faults: RefCell::default(),
        }
    }
    fn fault(&self) -> Fault {
        self.faults.borrow_mut().pop().unwrap_or(Fault::None)
    }
}

impl Remote for Middle {
    fn centre(&self) -> Pending<'_, Centre> {
        Box::pin(async {
            let generation = self.generation.borrow().clone();
            Ok(Centre {
                generation,
                marks: self.library.marks().await.unwrap(),
            })
        })
    }
    fn exchange(
        &self,
        generation: String,
        part: String,
        sent: Option<String>,
    ) -> Pending<'_, String> {
        Box::pin(async move {
            assert_eq!(generation, *self.generation.borrow());
            self.asked.borrow_mut().push((part.clone(), sent.is_some()));
            let fault = self.fault();
            if fault == Fault::Lost {
                return Err(Problem::Offline);
            }
            let answer = exchange(&self.library, &part, sent.as_deref()).await?;
            match fault {
                Fault::AnswerLost => Err(Problem::Offline),
                Fault::Strange => Ok("<html>".into()),
                _ => Ok(answer),
            }
        })
    }
}

fn sync(device: &Library, middle: &Middle) -> Result<Done, Problem> {
    wait(run(device, middle, None, Side::Both))
}

#[test]
fn two_devices_and_the_middle_end_up_equal() {
    let middle = Middle::new();
    let (one, two) = (device(&[START]), device(&[START + 1, START + 40 * DAY]));
    let first = sync(&one, &middle).unwrap();
    assert_eq!((first.generation.as_str(), first.plays), ("first", 0));
    assert_eq!(sync(&two, &middle).unwrap().plays, 1);
    let last = sync(&one, &middle).unwrap();
    assert_eq!((last.plays, last.rankings), (2, 0));
    let expected = wait(middle.library.export()).unwrap();
    assert_eq!(expected.plays.len(), 3);
    for device in [&one, &two] {
        assert_eq!(wait(device.export()).unwrap(), expected);
    }
    // Nothing travels when nothing is new.
    middle.asked.borrow_mut().clear();
    assert_eq!(
        sync(&one, &middle).unwrap(),
        Done {
            generation: "first".into(),
            ..Done::default()
        }
    );
    assert!(middle.asked.borrow().is_empty());
}

#[test]
fn a_break_at_any_point_is_made_good_the_next_time() {
    let times = [START, START + 40 * DAY, START + 80 * DAY];
    for fault in [Fault::Lost, Fault::AnswerLost, Fault::Strange] {
        for before in 0..times.len() {
            let middle = Middle::new();
            wait(middle.library.import(archive(&[START + 5]))).unwrap();
            let device = device(&times);
            let mut faults = vec![fault];
            faults.extend(vec![Fault::None; before]);
            middle.faults.replace(faults);
            let expected = match fault {
                Fault::Strange => Problem::Storage(StoreError::Damaged("not an archive".into())),
                _ => Problem::Offline,
            };
            assert_eq!(sync(&device, &middle), Err(expected));
            sync(&device, &middle).unwrap();
            assert_eq!((plays(&device), plays(&middle.library)), (4, 4));
        }
    }
}

/// Collecting without sync brings results to a device and takes nothing from it.
#[test]
fn a_device_can_take_without_giving() {
    let middle = Middle::new();
    wait(middle.library.import(archive(&[START]))).unwrap();
    let device = device(&[START + 1, START + 40 * DAY]);
    let done = wait(run(&device, &middle, None, Side::Take)).unwrap();
    assert_eq!(done.plays, 1);
    assert_eq!((plays(&device), plays(&middle.library)), (3, 1));
    // The month that only this device has is not even mentioned.
    assert_eq!(*middle.asked.borrow(), [("2026-05".to_string(), false)]);
}

/// Someone deleted the data online. A device that still has it must not bring it back on its own.
#[test]
fn after_a_new_beginning_nothing_is_sent_before_someone_agrees() {
    let middle = Middle::new();
    let device = device(&[START]);
    let known = Some("before".to_string());
    let result = wait(run(&device, &middle, known, Side::Both));
    assert_eq!(result, Err(Problem::StartedOver));
    assert_eq!(plays(&middle.library), 0);
    let known = Some("first".to_string());
    assert!(wait(run(&device, &middle, known, Side::Both)).is_ok());
    assert_eq!(plays(&middle.library), 1);
}

#[test]
fn nothing_of_another_account_gets_in_on_either_side() {
    let middle = Middle::new();
    let other = library("other");
    let mut foreign = archive(&[START]);
    foreign.account = "other".into();
    wait(other.import(foreign)).unwrap();
    let refused = Err(Problem::Storage(StoreError::OtherAccount));
    assert_eq!(sync(&other, &middle), refused);
    assert_eq!(plays(&middle.library), 0);
    wait(middle.library.import(archive(&[START + 40 * DAY]))).unwrap();
    assert_eq!(wait(run(&other, &middle, None, Side::Take)), refused);
    assert_eq!(plays(&other), 1);
}

#[test]
fn an_unknown_part_is_refused() {
    let middle = library("me");
    assert!(wait(exchange(&middle, "../secret", None)).is_err());
}

#[test]
fn the_state_of_the_middle_survives_the_way() {
    let centre = Centre {
        generation: "g".into(),
        marks: [("2026-05".to_string(), "ab".to_string())].into(),
    };
    let text = serde_json::to_string(&centre).unwrap();
    assert_eq!(text, r#"{"generation":"g","marks":{"2026-05":"ab"}}"#);
    assert_eq!(serde_json::from_str::<Centre>(&text).unwrap(), centre);
}

/// Every one counts, also when they come with several parts.
#[test]
fn lists_travel_like_plays() {
    let middle = Middle::new();
    let mut lists = archive(&[]);
    let list = |days: i64| RankingRecord {
        list: "songs".into(),
        period: "4-weeks".into(),
        at: Moment::from_utc(START + days * DAY, 0).into(),
        completeness: "complete".into(),
        basis: "reported".into(),
        origin: Default::default(),
        entries: vec!["a".into()],
    };
    lists.rankings = vec![list(0), list(1), list(40)];
    wait(middle.library.import(lists)).unwrap();
    let device = library("me");
    assert_eq!(sync(&device, &middle).unwrap().rankings, 3);
}
