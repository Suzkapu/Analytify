//! Several people and devices with one server. Every person and song is invented.

mod common;

use analytify_core::{Date, Period, Retention, SourceError, StorageRules};
use analytify_server::{Found, House, Problem, Room};
use analytify_storage::{
    Archive, Change, DeletionRecord, Engine, FileEngine, Library, List, MemoryEngine, StoreError,
    contract::now as at_once,
};
use analytify_sync::{self as sync, Centre, Done, Pending, Remote, Side, run};
use common::*;
use std::{path::PathBuf, rc::Rc, time::Duration};

fn wait<T>(work: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build();
    runtime.unwrap().block_on(work)
}

fn house_on(engine: Rc<dyn Engine>, fake: &Fake) -> Rc<House> {
    let clock = fake.clone();
    let clock = Rc::new(move || clock.moment());
    Rc::new(House::new(engine, Rc::new(fake.clone()), clock))
}

fn start() -> (Rc<House>, Fake, Rc<MemoryEngine>) {
    let (fake, engine) = (Fake::default(), Rc::<MemoryEngine>::default());
    (house_on(engine.clone(), &fake), fake, engine)
}

/// Everything the server has saved, as text.
fn saved(engine: &dyn Engine) -> String {
    format!("{:?}", at_once(engine.scan(String::new())).unwrap())
}

struct Device {
    house: Rc<House>,
    key: String,
    library: Library,
}

struct Wire<'a>(&'a House, &'a str);

fn problem(problem: Problem) -> sync::Problem {
    match problem {
        Problem::SignedOut => sync::Problem::SignedOut,
        Problem::StartedOver => sync::Problem::StartedOver,
        _ => sync::Problem::TryLater,
    }
}

impl Remote for Wire<'_> {
    fn centre(&self) -> Pending<'_, Centre> {
        Box::pin(async { self.0.centre(self.1).await.map_err(problem) })
    }
    fn exchange(
        &self,
        generation: String,
        part: String,
        sent: Option<String>,
    ) -> Pending<'_, String> {
        Box::pin(async move {
            let answer = self.0.exchange(self.1, &generation, &part, sent.as_deref());
            answer.await.map_err(problem)
        })
    }
}

impl Device {
    fn new(house: &Rc<House>, name: &str) -> Self {
        let rules = StorageRules {
            song_rankings: Retention::Unlimited,
            artist_rankings: Retention::Unlimited,
            plays: Retention::Unlimited,
            ..Default::default()
        };
        let engine = Rc::<MemoryEngine>::default();
        Self {
            house: house.clone(),
            key: wait(house.connect(format!("access-{name}"))).unwrap().text,
            library: at_once(Library::open(engine, account(name), rules)).unwrap(),
        }
    }
    fn sync(&self) -> Result<Done, sync::Problem> {
        wait(run(
            &self.library,
            &Wire(&self.house, &self.key),
            None,
            Side::Both,
        ))
    }
    fn plays(&self) -> usize {
        at_once(self.library.export()).unwrap().plays.len()
    }
    fn days(&self) -> Vec<Date> {
        at_once(self.library.days(List::Songs, Period::FourWeeks)).unwrap()
    }
    fn collect(&self, fake: &Fake, name: &str) {
        let grant = fake.grant(name);
        wait(self.house.start_collecting(&self.key, grant)).unwrap();
        self.pull_due();
    }
    fn pull_due(&self) -> usize {
        let due = wait(self.house.due()).unwrap();
        for id in &due {
            wait(self.house.pull(id)).unwrap();
        }
        due.len()
    }
    fn status(&self) -> analytify_server::Status {
        wait(self.house.status(&self.key)).unwrap()
    }
    fn trouble(&self) -> Option<String> {
        self.status().collecting.unwrap().problem
    }
}

#[test]
fn old_data_waits_for_its_person_and_new_data_comes_on_top() {
    let (house, fake, engine) = start();
    let found = wait(house.import(&old_data(&["mira", "jon"]))).unwrap();
    let expected = Found {
        people: 2,
        waiting: 2,
        rankings: 2,
        plays: 6,
        ..Found::default()
    };
    assert_eq!(found, expected);
    // A second time finds everything there.
    let again = wait(house.import(&old_data(&["mira", "jon"]))).unwrap();
    assert_eq!((again.rankings, again.plays, again.already), (0, 0, 8));

    let mira = Device::new(&house, "mira");
    assert!(!saved(&*engine).contains("old-mira/"), "it moved");
    mira.collect(&fake, "mira");
    let done = mira.sync().unwrap();
    // The old service and the new one both have one of the plays.
    assert_eq!((done.plays, mira.plays()), (4, 4));
    let days = [Date::new(2026, 5, 7), Date::new(2026, 5, 9)];
    assert_eq!(mira.days(), days);

    // The old service ran on for a while. Whoever is here gets the rest directly.
    let more = old_data(&["mira", "jon"])
        + "{\"row\":\"play\",\"account\":\"old-mira\",\
        \"song\":\"c\",\"utc_ms\":1777800000000,\"offset\":120}\n";
    let found = wait(house.import(&more)).unwrap();
    assert_eq!((found.people, found.waiting, found.plays), (2, 1, 1));
    mira.sync().unwrap();
    assert_eq!(mira.plays(), 5);

    // Nobody sees the data of someone else.
    let jon = Device::new(&house, "jon");
    jon.sync().unwrap();
    assert_eq!(jon.plays(), 3);
    let eva = Device::new(&house, "eva");
    assert_eq!(eva.sync().unwrap().plays, 0);
}

#[test]
fn two_devices_and_the_server_end_with_the_same() {
    let (house, fake, _) = start();
    let (phone, laptop) = (Device::new(&house, "mira"), Device::new(&house, "mira"));
    phone.collect(&fake, "mira");
    // Both also saved what they saw themselves.
    fake.with(|w| w.plays.push(("c", 5)));
    let live = common::person(&fake, "mira");
    for device in [&phone, &laptop] {
        fake.later(MINUTE);
        let log = wait(live.plays()).unwrap();
        let origin = analytify_storage::Origin::Device;
        at_once(device.library.keep_plays(&log, origin)).unwrap();
        let songs = wait(live.top_songs(Period::FourWeeks, live.today())).unwrap();
        at_once(device.library.keep_songs(&songs, origin)).unwrap();
    }
    for device in [&phone, &laptop, &phone] {
        device.sync().unwrap();
    }
    let all = |device: &Device| at_once(device.library.marks()).unwrap();
    assert_eq!(all(&phone), all(&laptop));
    assert_eq!(all(&phone), wait(house.centre(&phone.key)).unwrap().marks);
    assert_eq!(phone.plays(), 3);
    assert_eq!(phone.sync().unwrap().plays, 0);
}

#[test]
fn a_strange_device_gets_nothing() {
    let (house, _, engine) = start();
    let refused = wait(house.connect("stolen".into()));
    assert_eq!(refused.err(), Some(Problem::Source(SourceError::Reconnect)));
    assert_eq!(saved(&*engine), "[]");
    let mira = Device::new(&house, "mira");
    // Whoever reads the file still has no key.
    assert!(!saved(&*engine).contains(&mira.key));
    let signed_out = || Some(Problem::SignedOut);
    for key in ["", "x", "id-mira"] {
        assert_eq!(wait(house.centre(key)).err(), signed_out());
        assert_eq!(wait(house.status(key)).err(), signed_out());
        assert_eq!(wait(house.delete(key)).err(), signed_out());
        assert_eq!(wait(house.stop_collecting(key)).err(), signed_out());
        let grant = "mira/x".to_string();
        assert_eq!(wait(house.start_collecting(key, grant)).err(), signed_out());
        assert_eq!(
            wait(house.exchange(key, "", "times", None)).err(),
            signed_out()
        );
    }
    // Nobody can send music of one account into another.
    let jon = Device::new(&house, "jon");
    let generation = wait(house.centre(&jon.key)).unwrap().generation;
    let foreign = at_once(mira.library.part("2026-05")).unwrap().to_text();
    let sent = wait(house.exchange(&jon.key, &generation, "2026-05", Some(&foreign)));
    assert_eq!(sent.err(), Some(Problem::Storage(StoreError::OtherAccount)));
}

#[test]
fn a_signed_out_device_is_forgotten() {
    let (house, fake, engine) = start();
    let (phone, laptop) = (Device::new(&house, "mira"), Device::new(&house, "mira"));
    phone.collect(&fake, "mira");
    wait(house.disconnect(&laptop.key)).unwrap();
    assert_eq!(laptop.sync().err(), Some(sync::Problem::SignedOut));
    // Twice is fine, the app may not have heard the answer.
    wait(house.disconnect(&laptop.key)).unwrap();
    // The music stays for the next device.
    wait(house.disconnect(&phone.key)).unwrap();
    let new = Device::new(&house, "mira");
    assert_eq!(new.sync().unwrap().plays, 2);
    // Without any music nothing of the person is left either.
    wait(house.delete(&new.key)).unwrap();
    wait(house.disconnect(&new.key)).unwrap();
    assert!(!saved(&*engine).contains("mira"), "{}", saved(&*engine));
}

#[test]
fn plays_come_every_hour_and_lists_once_a_day() {
    let (house, fake, _) = start();
    let mira = Device::new(&house, "mira");
    assert_eq!(mira.status().collecting, None);
    mira.collect(&fake, "mira");
    let collecting = mira.status().collecting.unwrap();
    assert_eq!(
        (collecting.since_ms, collecting.last_ms),
        (NOON, Some(NOON))
    );
    assert_eq!(collecting.problem, None);
    // One question to find out who it is, one for the plays and one for each list of songs.
    let asked = || fake.with(|w| std::mem::take(&mut w.asked));
    assert_eq!(asked(), 1 + 1 + 1 + 3);
    fake.later(HOUR - 1);
    assert_eq!(mira.pull_due(), 0);
    fake.later(1);
    fake.with(|w| w.plays.push(("c", -20)));
    assert_eq!(mira.pull_due(), 1);
    assert_eq!(asked(), 1);
    assert_eq!(mira.status().collecting.unwrap().last_ms, Some(NOON + HOUR));
    fake.later(DAY);
    mira.pull_due();
    assert_eq!(asked(), 4);
    mira.sync().unwrap();
    assert_eq!((mira.plays(), mira.days().len()), (3, 2));
}

#[test]
fn problems_are_tried_again_at_the_right_time() {
    let (house, fake, engine) = start();
    let mira = Device::new(&house, "mira");
    mira.collect(&fake, "mira");
    for (error, name, wait_for) in [
        (SourceError::Offline, "later", 5 * MINUTE),
        (SourceError::Busy, "later", 5 * MINUTE),
        (SourceError::Unreadable, "later", 5 * MINUTE),
        (SourceError::UsedUp, "used-up", 6 * HOUR),
        (SourceError::Denied, "denied", DAY),
    ] {
        fake.with(|w| w.error = Some(error));
        fake.later(DAY);
        let last = mira.status().collecting.unwrap().last_ms;
        assert_eq!(mira.pull_due(), 1);
        assert_eq!(mira.trouble().as_deref(), Some(name), "{error:?}");
        assert_eq!(mira.status().collecting.unwrap().last_ms, last);
        fake.later(wait_for - 1);
        assert_eq!(mira.pull_due(), 0, "{error:?}");
        fake.later(1);
        fake.with(|w| w.error = None);
        assert_eq!(mira.pull_due(), 1, "{error:?}");
        assert_eq!(mira.trouble(), None);
    }
    // Someone withdrew the permission. Only they can give it again.
    fake.with(|w| w.keys.clear());
    fake.later(HOUR);
    assert_eq!(mira.pull_due(), 1);
    assert_eq!(mira.trouble().as_deref(), Some("reconnect"));
    assert!(!saved(&*engine).contains("first"), "the void key is gone");
    fake.later(30 * DAY);
    assert_eq!(mira.pull_due(), 0);
    mira.collect(&fake, "mira");
    assert_eq!(mira.trouble(), None);
}

#[test]
fn only_the_own_account_can_be_collected() {
    let (house, fake, engine) = start();
    let mira = Device::new(&house, "mira");
    let foreign = wait(house.start_collecting(&mira.key, fake.grant("jon")));
    assert_eq!(
        foreign.err(),
        Some(Problem::Storage(StoreError::OtherAccount))
    );
    let odd = wait(house.start_collecting(&mira.key, "odd".into()));
    assert_eq!(odd.err(), Some(Problem::Unreadable));
    let void = wait(house.start_collecting(&mira.key, "mira/void".into()));
    assert_eq!(void.err(), Some(Problem::Source(SourceError::Reconnect)));
    assert_eq!(mira.status().collecting, None);
    assert!(!saved(&*engine).contains("jon"));
}

/// The moment in which most things could go wrong: something changes while an answer is on its way.
fn meanwhile(fake: &Fake, one: impl Future<Output = ()>, other: impl Future<Output = ()>) {
    fake.with(|w| w.paused = true);
    wait(async {
        tokio::join!(one, async {
            tokio::task::yield_now().await;
            other.await;
            fake.with(|w| w.paused = false);
        })
    });
}

#[test]
fn nothing_is_saved_after_the_permission_is_gone() {
    for delete in [false, true] {
        let (house, fake, engine) = start();
        let mira = Device::new(&house, "mira");
        let grant = fake.grant("mira");
        wait(house.start_collecting(&mira.key, grant)).unwrap();
        meanwhile(
            &fake,
            async { house.pull("id-mira").await.unwrap() },
            async {
                let result = if delete {
                    house.delete(&mira.key).await
                } else {
                    house.stop_collecting(&mira.key).await
                };
                result.unwrap();
            },
        );
        assert_eq!(mira.status().collecting, None);
        let left = saved(&*engine);
        assert!(!left.contains("play") && !left.contains("first"), "{left}");
        fake.later(DAY);
        assert_eq!(mira.pull_due(), 0);
        wait(house.pull("id-mira")).unwrap();
        assert_eq!(saved(&*engine), left);
    }
}

#[test]
fn a_new_permission_during_a_round_wins() {
    let (house, fake, _) = start();
    let mira = Device::new(&house, "mira");
    wait(house.start_collecting(&mira.key, fake.grant("mira"))).unwrap();
    fake.with(|w| w.paused = true);
    wait(async {
        tokio::join!(async { house.pull("id-mira").await.unwrap() }, async {
            tokio::task::yield_now().await;
            // A second round at the same time would use the same key twice. It has nothing to wait for.
            let second = std::pin::pin!(house.pull("id-mira"));
            assert_eq!(
                tokio::time::timeout(Duration::ZERO, second).await,
                Ok(Ok(()))
            );
            assert!(house.due().await.unwrap().is_empty());
            fake.with(|w| w.paused = false);
            let grant = fake.grant("mira");
            house.start_collecting(&mira.key, grant).await.unwrap();
        })
    });
    // The old round found its key void, but that says nothing about the new one.
    assert_eq!(mira.trouble(), None);
    assert_eq!(mira.pull_due(), 1);
    assert_eq!(mira.trouble(), None);
}

#[test]
fn a_device_that_leaves_meanwhile_starts_nothing() {
    for delete in [false, true] {
        let (house, fake, engine) = start();
        let mira = Device::new(&house, "mira");
        let grant = fake.grant("mira");
        meanwhile(
            &fake,
            async {
                let result = house.start_collecting(&mira.key, grant).await;
                let expected = if delete {
                    Problem::StartedOver
                } else {
                    Problem::SignedOut
                };
                assert_eq!(result.err(), Some(expected));
            },
            async {
                if delete {
                    house.delete(&mira.key).await.unwrap();
                } else {
                    house.disconnect(&mira.key).await.unwrap();
                }
            },
        );
        assert!(!saved(&*engine).contains("first"));
    }
}

#[test]
fn deleted_music_does_not_come_back() {
    let (house, fake, engine) = start();
    wait(house.import(&old_data(&["mira"]))).unwrap();
    let (phone, laptop) = (Device::new(&house, "mira"), Device::new(&house, "mira"));
    phone.collect(&fake, "mira");
    let before = laptop.sync().unwrap().generation;
    wait(house.delete(&phone.key)).unwrap();
    assert_eq!(phone.status().collecting, None);
    assert!(!saved(&*engine).contains("Song a"));
    // The other device hears of it and does not bring everything back.
    let known = Some(before.clone());
    let wire = Wire(&house, &laptop.key);
    let round = run(&laptop.library, &wire, known, Side::Both);
    assert_eq!(wait(round), Err(sync::Problem::StartedOver));
    let late = wait(house.exchange(&laptop.key, &before, "2026-05", None));
    assert_eq!(late, Err(Problem::StartedOver));
    // Neither does the old service.
    let found = wait(house.import(&old_data(&["mira"]))).unwrap();
    assert_eq!((found.people, found.refused, found.plays), (1, 1, 0));
    assert!(!saved(&*engine).contains("Song a"));
}

#[test]
fn odd_requests_change_nothing() {
    let (house, _, engine) = start();
    let mira = Device::new(&house, "mira");
    let generation = wait(house.centre(&mira.key)).unwrap().generation;
    let before = saved(&*engine);
    let sent = wait(house.exchange(&mira.key, &generation, "2026-05", Some("{}")));
    assert_eq!(sent, Err(Problem::Unreadable));
    assert!(wait(house.exchange(&mira.key, &generation, "../x", None)).is_err());
    assert_eq!(wait(house.import("{}")), Err(Problem::Unreadable));
    assert_eq!(saved(&*engine), before);
}

#[test]
fn devices_nobody_uses_are_forgotten() {
    let (house, fake, engine) = start();
    let (phone, laptop) = (Device::new(&house, "mira"), Device::new(&house, "mira"));
    fake.later(300 * DAY);
    let before = saved(&*engine);
    phone.sync().unwrap();
    assert_ne!(saved(&*engine), before, "it was seen");
    let before = saved(&*engine);
    fake.later(DAY - 1);
    phone.sync().unwrap();
    assert_eq!(saved(&*engine), before, "once a day is enough");
    wait(house.tidy()).unwrap();
    assert!(laptop.sync().is_ok());
    fake.later(400 * DAY);
    phone.sync().unwrap();
    wait(house.tidy()).unwrap();
    assert!(phone.sync().is_ok());
    assert_eq!(laptop.sync().err(), Some(sync::Problem::SignedOut));
}

/// A year has up to 366 days, and someone may come back on the same day.
#[test]
fn a_device_is_known_for_a_whole_year() {
    let (house, fake, _) = start();
    let phone = Device::new(&house, "mira");
    fake.later(366 * DAY);
    wait(house.tidy()).unwrap();
    assert!(phone.sync().is_ok());
    fake.later(366 * DAY + 1);
    wait(house.tidy()).unwrap();
    assert_eq!(phone.sync().err(), Some(sync::Problem::SignedOut));
}

/// A file that is gone after the test.
struct Place(PathBuf);
impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn a_restart_goes_on_where_it_stopped() {
    let place = format!("analytify-server-{}", std::process::id());
    let place = Place(std::env::temp_dir().join(place));
    let fake = Fake::default();
    let open = || house_on(Rc::new(FileEngine::open(&place.0).unwrap()), &fake);
    let key = {
        let mira = Device::new(&open(), "mira");
        mira.collect(&fake, "mira");
        mira.key
    };
    fake.later(HOUR);
    fake.with(|w| w.plays.push(("c", -20)));
    let house = open();
    // The key that Spotify replaced during the last round was saved.
    assert_eq!(wait(house.due()).unwrap(), ["id-mira"]);
    wait(house.pull("id-mira")).unwrap();
    let status = wait(house.status(&key)).unwrap();
    assert_eq!(status.collecting.unwrap().problem, None);
    let centre = wait(house.centre(&key)).unwrap();
    assert!(centre.marks.contains_key("2026-05"));
}

#[test]
fn a_new_name_of_the_same_account_finds_its_old_data() {
    let (house, fake, _) = start();
    // Plays alone are worth waiting for as well.
    let old = old_data(&["later"]);
    let plays: Vec<_> = old.lines().filter(|l| !l.contains("snapshot")).collect();
    wait(house.import(&plays.join("\n"))).unwrap();
    let mira = Device::new(&house, "mira");
    assert_eq!(mira.sync().unwrap().plays, 0);
    fake.with(|w| w.renamed = Some("old-later"));
    Device::new(&house, "mira");
    assert_eq!(mira.sync().unwrap().plays, 3);
    // From now on that name belongs to someone who is here.
    let found = wait(house.import(&old)).unwrap();
    assert_eq!((found.waiting, found.rankings, found.plays), (0, 1, 0));
}

#[test]
fn two_people_collect_side_by_side() {
    let (house, fake, _) = start();
    let (mira, jon) = (Device::new(&house, "mira"), Device::new(&house, "jon"));
    for (device, name) in [(&mira, "mira"), (&jon, "jon")] {
        wait(house.start_collecting(&device.key, fake.grant(name))).unwrap();
    }
    assert_eq!(mira.pull_due(), 2);
    assert_eq!((mira.trouble(), jon.trouble()), (None, None));
    wait(house.stop_collecting(&mira.key)).unwrap();
    fake.later(HOUR);
    assert_eq!(jon.pull_due(), 1);
    assert_eq!(jon.trouble(), None);
    assert_eq!(jon.sync().unwrap().plays, 2);
}

#[test]
fn someone_stays_known_while_anything_is_left() {
    let (house, fake, _) = start();
    // Another device, although there is no music yet.
    let (one, other) = (Device::new(&house, "eva"), Device::new(&house, "eva"));
    wait(house.disconnect(&one.key)).unwrap();
    assert!(other.sync().is_ok());
    // Music, although nothing is collected and no device is left.
    wait(house.import(&old_data(&["mira"]))).unwrap();
    let last = Device::new(&house, "mira");
    wait(house.disconnect(&last.key)).unwrap();
    assert_eq!(Device::new(&house, "mira").sync().unwrap().plays, 3);
    // Collecting that has not brought anything yet.
    let jon = Device::new(&house, "jon");
    wait(house.start_collecting(&jon.key, fake.grant("jon"))).unwrap();
    wait(house.disconnect(&jon.key)).unwrap();
    assert!(Device::new(&house, "jon").status().collecting.is_some());
}

/// Keys of the saved music of this person, as in their library.
fn music(engine: &MemoryEngine, name: &str) -> Vec<String> {
    let start = format!("spotify/id-{name}/");
    let keys = at_once(engine.keys(start.clone())).unwrap();
    let own = keys.iter().filter_map(|key| key.strip_prefix(&start));
    own.map(String::from).collect()
}

/// Otherwise a second import would bring back what someone removed on their device.
#[test]
fn a_play_that_someone_removed_does_not_come_back_with_the_old_data() {
    let (house, _, engine) = start();
    let mira = Device::new(&house, "mira");
    wait(house.import(&old_data(&["mira"]))).unwrap();
    mira.sync().unwrap();
    let mut removal = at_once(mira.library.export()).unwrap();
    let plays = music(&engine, "mira").into_iter();
    let play = plays.filter(|key| key.starts_with("play/")).min().unwrap();
    removal.plays.clear();
    removal.deleted.push(DeletionRecord {
        record: play,
        ..Default::default()
    });
    at_once(mira.library.import(removal)).unwrap();
    mira.sync().unwrap();
    let again = wait(house.import(&old_data(&["mira"]))).unwrap();
    assert_eq!((again.plays, again.already, again.skipped), (0, 3, 1));
    assert_eq!(mira.plays(), 2);
}

#[test]
fn damaged_music_and_a_lost_permission_are_reported() {
    let (house, fake, engine) = start();
    let mira = Device::new(&house, "mira");
    mira.collect(&fake, "mira");
    let keys = music(&engine, "mira").into_iter();
    let key = keys.filter(|key| key.starts_with("play/")).min().unwrap();
    let key = format!("spotify/id-mira/{key}");
    let before = at_once(engine.read(vec![key.clone()])).unwrap().remove(0);
    let put = |text: String| at_once(engine.commit(vec![Change::Put(key.clone(), text)]));
    put("?".into()).unwrap();
    fake.later(HOUR);
    mira.pull_due();
    assert_eq!(mira.trouble().as_deref(), Some("later"));
    fake.later(5 * MINUTE - 1);
    assert_eq!(mira.pull_due(), 0);
    put(before.unwrap()).unwrap();
    // Written by a version from the future. Nothing can be opened at all.
    let format = |text: &str| vec![Change::Put("format".into(), text.into())];
    at_once(engine.commit(format("99"))).unwrap();
    fake.later(1);
    assert_eq!(mira.pull_due(), 1);
    assert_eq!(mira.trouble().as_deref(), Some("later"));
    at_once(engine.commit(format("1"))).unwrap();
    fake.later(5 * MINUTE);
    assert_eq!(mira.pull_due(), 1);
    assert_eq!(mira.trouble(), None);

    let grants = at_once(engine.keys("server/grant/".into())).unwrap();
    let lost = grants.into_iter().map(Change::Remove).collect();
    at_once(engine.commit(lost)).unwrap();
    fake.later(HOUR);
    mira.pull_due();
    assert_eq!(mira.trouble().as_deref(), Some("reconnect"));
}

/// Also if nothing else is left of them here.
#[test]
fn deleted_music_stays_away_after_signing_out() {
    let (house, _, engine) = start();
    let old = old_data(&["mira", "jon"]);
    wait(house.import(&old)).unwrap();
    let mira = Device::new(&house, "mira");
    wait(house.delete(&mira.key)).unwrap();
    wait(house.disconnect(&mira.key)).unwrap();
    let left = saved(&*engine);
    assert!(
        !left.contains("old-mira") && !left.contains("id-mira"),
        "{left}"
    );
    let found = wait(house.import(&old)).unwrap();
    assert_eq!((found.refused, found.waiting, found.plays), (1, 1, 0));
    let again = Device::new(&house, "mira");
    assert_eq!(again.sync().unwrap().plays, 0);
}

/// Everyone with a Spotify account can send something, but the disk is shared.
#[test]
fn nobody_can_fill_the_server() {
    let fake = Fake::default();
    let clock = fake.clone();
    let clock = Rc::new(move || clock.moment());
    let empty = |from: &str| Archive::new("spotify", from).to_text();
    // The answer to an empty part takes as much as the part itself.
    let size = empty("id-mira").len();
    let room = Room {
        each: 2 * size,
        all: 3 * size,
    };
    let engine = Rc::<MemoryEngine>::default();
    let house = House::new(engine, Rc::new(fake.clone()), clock).with_room(room);
    let house = Rc::new(house);
    let send = |name: &str, device: &Device, part: &str| {
        let generation = device.status().generation;
        let text = empty(name);
        wait(house.exchange(&device.key, &generation, part, Some(&text))).map(|_| ())
    };
    let (mira, nora) = (Device::new(&house, "mira"), Device::new(&house, "nora"));
    assert_eq!(send("id-mira", &mira, "2026-01"), Ok(()));
    assert_eq!(send("id-mira", &mira, "2026-02"), Ok(()));
    assert_eq!(send("id-mira", &mira, "2026-03"), Err(Problem::Full));
    // Reading still works, and others have room until all of it is used.
    let generation = mira.status().generation;
    assert!(wait(house.exchange(&mira.key, &generation, "2026-01", None)).is_ok());
    assert_eq!(send("id-nora", &nora, "2026-01"), Ok(()));
    assert_eq!(send("id-nora", &nora, "2026-01"), Err(Problem::Full));
    wait(house.delete(&mira.key)).unwrap();
    assert_eq!(send("id-nora", &nora, "2026-01"), Ok(()));
    assert_eq!(send("id-mira", &mira, "2026-01"), Ok(()));
}

/// Otherwise a full month could count as an empty one.
#[test]
fn a_part_only_takes_what_belongs_to_it() {
    let (house, fake, engine) = start();
    let mira = Device::new(&house, "mira");
    let other = Device::new(&house, "mira");
    let source = common::person(&fake, "mira");
    let plays = wait(source.plays()).unwrap();
    wait(
        other
            .library
            .keep_plays(&plays, analytify_storage::Origin::Device),
    )
    .unwrap();
    let text = at_once(other.library.part("2026-05")).unwrap().to_text();
    let generation = mira.status().generation;
    let send = |part: &str| wait(house.exchange(&mira.key, &generation, part, Some(&text)));
    assert_eq!(send("2026-04").err(), Some(Problem::Unreadable));
    assert_eq!(send("times").err(), Some(Problem::Unreadable));
    assert!(music(&engine, "mira").is_empty());
    assert!(send("2026-05").is_ok());
    assert!(!music(&engine, "mira").is_empty());
}

fn with_friends() -> (House, Rc<MemoryEngine>, Fake) {
    let engine = Rc::<MemoryEngine>::default();
    let fake = Fake::default();
    let clock = fake.clone();
    let clock = Rc::new(move || clock.moment());
    let house = House::new(engine.clone(), Rc::new(fake.clone()), clock);
    (house.with_friends(true), engine, fake)
}

fn wish(house: &House, key: &str, wish: serde_json::Value) -> serde_json::Value {
    wait(house.befriend(key, serde_json::from_value(wish).unwrap())).unwrap()
}

#[test]
fn damaged_friends_are_reported_but_never_keep_music_here() {
    let (house, engine, fake) = with_friends();
    let key = |name: &str| wait(house.connect(format!("access-{name}"))).unwrap().text;
    let (mira, jon) = (key("mira"), key("jon"));
    wish(
        &house,
        &mira,
        serde_json::json!({ "do": "introduce", "name": "Mira" }),
    );
    for (name, key) in [("mira", &mira), ("jon", &jon)] {
        wait(house.start_collecting(key, fake.grant(name))).unwrap();
        wait(house.pull(&format!("id-{name}"))).unwrap();
    }
    assert!(!music(&engine, "mira").is_empty() && !music(&engine, "jon").is_empty());
    let bad = Change::Put("friends/pair/x".into(), "{".into());
    wait(engine.commit(vec![bad])).unwrap();
    let damaged = Problem::Storage(StoreError::Damaged("friends/pair/x".into()));
    assert_eq!(wait(house.circle(&mira)), Err(damaged.clone()));
    assert_eq!(wait(house.tidy()), Err(damaged.clone()));
    assert_eq!(wait(house.delete(&mira)), Err(damaged));
    // Someone who never used friends does not even notice.
    assert_eq!(wait(house.delete(&jon)), Ok(()));
    assert!(music(&engine, "mira").is_empty() && music(&engine, "jon").is_empty());
}

#[test]
fn the_id_for_friends_is_left_to_chance_and_outlives_a_block() {
    let (house, engine, _) = with_friends();
    let key = |name: &str| wait(house.connect(format!("access-{name}"))).unwrap().text;
    let (mira, jon) = (key("mira"), key("jon"));
    let ids = || wait(engine.scan("server/friend/".into())).unwrap();
    let introduce = |key: &str| {
        wish(
            &house,
            key,
            serde_json::json!({ "do": "introduce", "name": "Someone" }),
        );
        let circle = wait(house.circle(key)).unwrap();
        circle["me"]["id"].as_str().unwrap().to_string()
    };
    let (id, blocked) = (introduce(&mira), introduce(&jon));
    assert_ne!(id, blocked);
    assert_ne!(id, analytify_members::mark("id-mira"));
    wish(
        &house,
        &mira,
        serde_json::json!({ "do": "block", "id": blocked }),
    );
    wait(house.delete(&jon)).unwrap();
    wait(house.tidy()).unwrap();
    assert_eq!(introduce(&jon), blocked, "still the one who is blocked");
    // Without a block nothing is left, and the next ID is a new one.
    wish(
        &house,
        &mira,
        serde_json::json!({ "do": "unblock", "id": blocked }),
    );
    wait(house.delete(&jon)).unwrap();
    assert_eq!(ids().len(), 1);
    // A look at the empty page alone keeps no ID for long.
    wait(house.circle(&jon)).unwrap();
    assert_eq!(ids().len(), 2);
    wait(house.tidy()).unwrap();
    assert_eq!(ids().len(), 1);
    assert_ne!(introduce(&jon), blocked);
}
