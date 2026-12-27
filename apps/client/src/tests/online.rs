//! Two devices and a server between them, without a network. Everything is invented.

use super::*;
use crate::server::Pending;
use analytify_core::{Account, SourceId};
use analytify_storage::{
    Archive, Item, MemoryEngine, PlayRecord, SongRecord, StoreError, contract::now as wait,
};
use analytify_sync::{AGREED, exchange};

const HOUR: i64 = 3_600_000;
const START: i64 = 1_777_802_400_000;

fn library() -> Library {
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

fn play(library: &Library, hour: i64) {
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

fn plays(library: &Library) -> usize {
    wait(library.export()).unwrap().plays.len()
}

type Interruption = Box<dyn Fn(&Question)>;

/// The server, with one account.
struct Fake {
    library: Library,
    generation: RefCell<String>,
    keys: RefCell<Vec<String>>,
    made: Cell<usize>,
    collecting: RefCell<Option<serde_json::Value>>,
    asked: RefCell<Vec<Question>>,
    faults: RefCell<Vec<Fault>>,
    /// Happens while the answer is on its way.
    meanwhile: RefCell<Option<Interruption>>,
}

struct Way2(Rc<Fake>);

impl Fake {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            library: library(),
            generation: RefCell::new("one".into()),
            keys: RefCell::default(),
            made: Cell::new(0),
            collecting: RefCell::default(),
            asked: RefCell::default(),
            faults: RefCell::default(),
            meanwhile: RefCell::default(),
        })
    }

    fn device(self: &Rc<Self>) -> Online {
        let access = || -> Access { Box::pin(std::future::ready(Ok("access-me".into()))) };
        Online::new(Rc::new(Way2(self.clone())), Rc::new(access))
    }

    fn paths(&self) -> Vec<String> {
        let paths = |q: &Question| format!("{:?} {}", q.way, q.path);
        self.asked.take().iter().map(paths).collect()
    }

    fn answer(&self, question: &Question) -> Result<String, Fault> {
        if !self.faults.borrow().is_empty() {
            return Err(self.faults.borrow_mut().remove(0));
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
                *self.generation.borrow_mut() = "two".into();
                self.collecting.take();
                wait(self.library.clear()).unwrap();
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

impl Server for Way2 {
    fn ask(&self, question: Question) -> Pending<String> {
        let answer = self.0.answer(&question);
        if let Some(meanwhile) = &*self.0.meanwhile.borrow() {
            meanwhile(&question);
        }
        self.0.asked.borrow_mut().push(question);
        Box::pin(std::future::ready(answer))
    }
}

/// Another device has its own storage, which stands in for the one of this test.
fn elsewhere<T>(work: impl FnOnce() -> T) -> T {
    let here = platform::read(Store::Device, ONLINE);
    platform::remove(Store::Device, ONLINE);
    let result = work();
    platform::remove(Store::Device, ONLINE);
    if let Some(here) = here {
        platform::write(Store::Device, ONLINE, &here).unwrap();
    }
    result
}

fn round(online: &Online, library: &Library) -> Result<Option<usize>, Fault> {
    let done = wait(online.round("me", library))?;
    Ok(done.map(|done| done.plays))
}

#[test]
fn nothing_is_asked_or_left_before_someone_switches_something_on() {
    let fake = Fake::new();
    let online = fake.device();
    assert!(!agreed("me") && !syncs("me") && !takes_part("me"));
    assert_eq!(round(&online, &library()), Ok(None));
    wait(online.leave("me"));
    step_back("me");
    online.stop_sync("me", true);
    assert!(fake.paths().is_empty());
    // Looking at the switches only asks whether there is a server.
    assert_eq!(wait(online.look("me")), Ok(None));
    assert_eq!(fake.paths(), ["Get /status"]);
    assert!(platform::read(Store::Device, ONLINE).is_none());
    for fault in [Fault::Missing, Fault::Offline] {
        fake.faults.borrow_mut().push(fault);
        assert_eq!(wait(online.look("me")), Err(fault));
    }
}

#[test]
fn two_devices_end_up_with_the_same_plays() {
    let fake = Fake::new();
    let (phone, computer) = (library(), library());
    play(&phone, 1);
    play(&computer, 2);
    play(&fake.library, 3);
    let online = fake.device();
    wait(online.start_sync("me")).unwrap();
    assert!(agreed("me") && syncs("me") && takes_part("me") && !agreed("other"));
    assert_eq!(round(&online, &phone), Ok(Some(1)));
    elsewhere(|| {
        let other = fake.device();
        wait(other.start_sync("me")).unwrap();
        assert_eq!(round(&other, &computer), Ok(Some(2)));
    });
    assert_eq!(round(&online, &phone), Ok(Some(1)));
    assert_eq!(
        (plays(&phone), plays(&computer), plays(&fake.library)),
        (3, 3, 3)
    );
    assert_eq!(round(&online, &phone), Ok(Some(0)));
}

#[test]
fn switching_off_stops_the_exchange_and_keeps_the_music() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    play(&phone, 1);
    wait(online.start_sync("me")).unwrap();
    round(&online, &phone).unwrap();
    online.stop_sync("me", false);
    assert!(agreed("me") && !syncs("me"));
    play(&phone, 2);
    fake.paths();
    assert_eq!(round(&online, &phone), Ok(None));
    assert!(fake.paths().is_empty());
    assert_eq!((plays(&phone), plays(&fake.library)), (2, 1));
}

#[test]
fn collecting_brings_new_plays_here_and_sends_nothing() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    play(&phone, 1);
    wait(online.start_collecting("me", "the permit")).unwrap();
    assert_eq!(fake.asked.borrow()[1].body, "the permit");
    assert!(agreed("me") && !syncs("me") && takes_part("me"));
    let collecting = wait(online.look("me")).unwrap().unwrap();
    assert_eq!(collecting.last.unwrap().utc_ms, START);
    assert_eq!(collecting.problem, None);
    play(&fake.library, 2);
    assert_eq!(round(&online, &phone), Ok(Some(1)));
    assert_eq!((plays(&phone), plays(&fake.library)), (2, 1));
    // Sync on top sends the rest, and without it again only taking is left.
    wait(online.start_sync("me")).unwrap();
    wait(online.start_collecting("me", "again")).unwrap();
    assert!(syncs("me"));
    round(&online, &phone).unwrap();
    assert_eq!(plays(&fake.library), 2);
    online.stop_sync("me", true);
    assert!(takes_part("me") && !syncs("me"));
    wait(online.stop_collecting("me")).unwrap();
    assert!(!takes_part("me") && agreed("me"));
    assert_eq!(wait(online.look("me")), Ok(None));
}

#[test]
fn the_end_of_collecting_leaves_sync_alone() {
    let fake = Fake::new();
    let online = fake.device();
    wait(online.start_sync("me")).unwrap();
    wait(online.start_collecting("me", "permit")).unwrap();
    fake.faults.borrow_mut().push(Fault::Offline);
    assert_eq!(wait(online.stop_collecting("me")), Err(Fault::Offline));
    wait(online.stop_collecting("me")).unwrap();
    assert!(syncs("me"));
}

/// The permission may have come from another account, or the connection was lost.
#[test]
fn a_refused_permission_leaves_nothing_behind() {
    let fake = Fake::new();
    let online = fake.device();
    let refuse = |fault| {
        fake.meanwhile.replace(Some(Box::new({
            let fake = Rc::downgrade(&fake);
            move |question: &Question| {
                if question.path == "/devices" {
                    fake.upgrade().unwrap().faults.borrow_mut().push(fault);
                }
            }
        })));
    };
    refuse(Fault::OtherAccount);
    let started = wait(online.start_collecting("me", "permit"));
    assert_eq!(started, Err(Fault::OtherAccount));
    assert!(!agreed("me") && fake.keys.borrow().is_empty());
    fake.meanwhile.take();
    wait(online.start_sync("me")).unwrap();
    fake.faults.borrow_mut().push(Fault::OtherAccount);
    assert!(wait(online.start_collecting("me", "permit")).is_err());
    assert!(syncs("me"));
}

#[test]
fn what_the_server_says_about_collecting_is_understood() {
    let seen = |problem: Option<&str>| {
        let told = Told {
            last_ms: Some(START),
            problem: problem.map(String::from),
        };
        told.seen(60)
    };
    assert_eq!(seen(None).last, Some(Moment::from_utc(START, 60)));
    assert_eq!(seen(None).problem, None);
    assert_eq!(seen(Some("reconnect")).problem, Some(Fault::Reconnect));
    assert_eq!(seen(Some("denied")).problem, Some(Fault::Denied));
    assert_eq!(seen(Some("used-up")).problem, Some(Fault::TryLater));
}

#[test]
fn a_forgotten_device_signs_in_again_on_its_own() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    wait(online.start_sync("me")).unwrap();
    play(&phone, 1);
    fake.keys.borrow_mut().clear();
    assert_eq!(round(&online, &phone), Ok(Some(0)));
    assert_eq!(plays(&fake.library), 1);
    fake.keys.borrow_mut().clear();
    assert_eq!(wait(online.look("me")), Ok(None));
    assert_eq!(fake.made.get(), 3);
    // Not for ever, if the server never knows it.
    for _ in 0..4 {
        fake.faults.borrow_mut().push(Fault::SignedOut);
    }
    assert_eq!(round(&online, &phone), Err(Fault::SignedOut));
}

#[test]
fn signing_out_takes_the_key_away_and_the_choice_stays() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    wait(online.start_sync("me")).unwrap();
    wait(online.leave("me"));
    assert!(fake.keys.borrow().is_empty());
    assert!(
        !platform::read(Store::Device, ONLINE)
            .unwrap()
            .contains("key-1")
    );
    assert!(syncs("me"));
    assert_eq!(round(&online, &phone), Ok(Some(0)));
    assert_eq!(*fake.keys.borrow(), ["key-2"]);
}

/// Otherwise the other devices would bring everything back.
#[test]
fn after_deleting_online_data_every_device_stops() {
    let fake = Fake::new();
    let (phone, computer) = (library(), library());
    play(&phone, 1);
    let online = fake.device();
    wait(online.start_sync("me")).unwrap();
    round(&online, &phone).unwrap();
    elsewhere(|| {
        let other = fake.device();
        wait(other.start_sync("me")).unwrap();
        round(&other, &computer).unwrap();
        // Without a connection nothing changes.
        fake.faults.borrow_mut().push(Fault::Offline);
        assert_eq!(wait(other.delete("me")), Err(Fault::Offline));
        assert!(syncs("me"));
        assert_eq!(round(&other, &computer), Ok(Some(0)));
        wait(other.delete("me")).unwrap();
        assert!(agreed("me") && !takes_part("me"));
    });
    assert_eq!(round(&online, &phone), Err(Fault::StartedOver));
    assert!(agreed("me") && !takes_part("me"));
    assert_eq!(
        (plays(&phone), plays(&computer), plays(&fake.library)),
        (1, 1, 0)
    );
    // Only the person can start again, and then it works.
    wait(online.start_sync("me")).unwrap();
    assert_eq!(round(&online, &phone), Ok(Some(0)));
    assert_eq!(plays(&fake.library), 1);
}

#[test]
fn a_change_of_mind_during_a_round_wins() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    play(&fake.library, 1);
    let changes: [fn(); 2] = [
        || step_back("me"),
        || {
            update_known("me", |record| record.key = Some("another".into()));
        },
    ];
    for change in changes {
        wait(online.start_sync("me")).unwrap();
        fake.meanwhile.replace(Some(Box::new(move |question| {
            if question.path.starts_with("/parts") {
                change();
            }
        })));
        assert_eq!(round(&online, &phone), Ok(None));
        assert_eq!(plays(&phone), 0);
        fake.meanwhile.take();
        wait(online.leave("me"));
    }
}

#[test]
fn a_problem_is_named_and_the_next_round_goes_on() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    play(&fake.library, 1);
    wait(online.start_sync("me")).unwrap();
    for fault in [
        Fault::Offline,
        Fault::TryLater,
        Fault::Denied,
        Fault::Missing,
    ] {
        fake.faults.borrow_mut().push(fault);
        assert_eq!(round(&online, &phone), Err(fault));
        assert!(!online.busy.get());
        wait(online.settle());
    }
    assert_eq!(round(&online, &phone), Ok(Some(1)));
}

#[test]
fn there_is_only_one_round_at_a_time() {
    let fake = Fake::new();
    let (online, phone) = (fake.device(), library());
    wait(online.start_sync("me")).unwrap();
    online.busy.set(true);
    assert_eq!(round(&online, &phone), Ok(None));
    // A round that nobody waits for any more ends as well.
    drop(Turn(&online.busy));
    assert_eq!(round(&online, &phone), Ok(Some(0)));
}

#[test]
fn a_device_without_room_says_so() {
    let problem = |problem: Problem| match Stop::from(problem) {
        Stop::Because(fault) => Some(fault),
        Stop::Changed => None,
    };
    assert_eq!(problem(Problem::Offline), Some(Fault::Offline));
    assert_eq!(problem(Problem::SignedOut), Some(Fault::SignedOut));
    assert_eq!(problem(Problem::StartedOver), Some(Fault::StartedOver));
    assert_eq!(problem(Problem::TryLater), Some(Fault::TryLater));
    let full = Problem::Storage(StoreError::Blocked);
    assert_eq!(problem(full), Some(Fault::Storage));
}

#[test]
fn deleting_everything_here_signs_out_every_account() {
    let fake = Fake::new();
    let online = fake.device();
    for who in ["me", "other"] {
        wait(online.start_sync(who)).unwrap();
    }
    assert_eq!(fake.keys.borrow().len(), 2);
    wait(online.forget_all());
    assert!(fake.keys.borrow().is_empty() && !agreed("me") && !agreed("other"));
    assert!(platform::read(Store::Device, ONLINE).is_none());
}
