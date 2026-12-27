//! What each account switched on here, and the rounds with the server that follow from it.

use crate::server::{Fault, Question, Server, Way};
use analytify_core::Moment;
use analytify_platform::{self as platform, Store};
use analytify_settings::Collecting;
use analytify_storage::Library;
use analytify_sync::{Centre, Done, Problem, Remote, Side, run};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    future::Future,
    pin::Pin,
    rc::Rc,
};

const ONLINE: &str = "online";

/// What this device takes part in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Part {
    #[default]
    Nothing,
    /// Only what the server collects comes here.
    Take,
    Both,
}

/// As long as there is one for an account, its music may stay on this device.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
struct Record {
    key: Option<String>,
    /// What the server had when this device was there last.
    generation: Option<String>,
    part: Part,
}

fn records() -> BTreeMap<String, Record> {
    let text = platform::read(Store::Device, ONLINE).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn record(who: &str) -> Option<Record> {
    records().remove(who)
}

fn write(records: &BTreeMap<String, Record>) -> Result<(), Fault> {
    let text = serde_json::to_string(records).map_err(|_| Fault::Storage)?;
    platform::write(Store::Device, ONLINE, &text).map_err(|_| Fault::Storage)
}

/// Another tab can have changed something in between, so every change reads first.
fn update(who: &str, change: impl FnOnce(&mut Record)) -> Result<(), Fault> {
    let mut records = records();
    change(records.entry(who.into()).or_default());
    write(&records)
}

fn update_known(who: &str, change: impl FnOnce(&mut Record)) {
    if record(who).is_some() {
        let _ = update(who, change);
    }
}

fn wants(who: &str) -> Part {
    record(who).unwrap_or_default().part
}

/// Whether this account agreed to saving its music on this device.
pub fn agreed(who: &str) -> bool {
    record(who).is_some()
}

pub fn syncs(who: &str) -> bool {
    wants(who) == Part::Both
}

/// Whether there is anything to do in a round.
pub fn takes_part(who: &str) -> bool {
    wants(who) != Part::Nothing
}

/// Leaves everything that is online and stops bringing it here.
pub fn step_back(who: &str) {
    update_known(who, |record| {
        record.part = Part::Nothing;
        record.generation = None;
    });
}

pub type Access = Pin<Box<dyn Future<Output = Result<String, Fault>>>>;

pub struct Online {
    server: Rc<dyn Server>,
    /// Proves to the server who someone is.
    access: Rc<dyn Fn() -> Access>,
    busy: Cell<bool>,
}

/// Ends the round also if nobody waits for it any more.
struct Turn<'a>(&'a Cell<bool>);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[derive(Deserialize)]
struct Key {
    key: String,
}

#[derive(Deserialize)]
struct Status {
    collecting: Option<Told>,
}

/// What the server says about collecting.
#[derive(Deserialize)]
struct Told {
    last_ms: Option<i64>,
    problem: Option<String>,
}

impl Told {
    fn seen(self, offset: i16) -> Collecting {
        Collecting {
            last: self.last_ms.map(|ms| Moment::from_utc(ms, offset)),
            problem: self.problem.map(|name| match name.as_str() {
                "reconnect" => Fault::Reconnect,
                "denied" => Fault::Denied,
                _ => Fault::TryLater,
            }),
        }
    }
}

/// An answer that nobody expects comes from another version. Later both are the same again.
fn parsed<T: DeserializeOwned>(text: &str) -> Result<T, Fault> {
    serde_json::from_str(text).map_err(|_| Fault::TryLater)
}

impl From<Problem> for Stop {
    fn from(problem: Problem) -> Self {
        Self::Because(match problem {
            Problem::Offline => Fault::Offline,
            Problem::SignedOut => Fault::SignedOut,
            Problem::StartedOver => Fault::StartedOver,
            Problem::TryLater => Fault::TryLater,
            Problem::Storage(_) => Fault::Storage,
        })
    }
}

/// Why a round ended early.
enum Stop {
    /// The person changed their mind meanwhile.
    Changed,
    Because(Fault),
}

impl Online {
    pub fn new(server: Rc<dyn Server>, access: Rc<dyn Fn() -> Access>) -> Self {
        Self {
            server,
            access,
            busy: Cell::new(false),
        }
    }

    async fn ask(&self, way: Way, path: &str, key: &str, body: &str) -> Result<String, Fault> {
        let question = Question {
            way,
            path: path.into(),
            key: Some(key.into()),
            body: body.into(),
        };
        self.server.ask(question).await
    }

    /// Signs this device in, unless it is already.
    async fn key(&self, who: &str) -> Result<String, Fault> {
        if let Some(key) = record(who).and_then(|record| record.key) {
            return Ok(key);
        }
        let access = (self.access)().await?;
        let question = Question {
            way: Way::Post,
            path: "/devices".into(),
            key: None,
            body: json!({ "access": access }).to_string(),
        };
        let Key { key } = parsed(&self.server.ask(question).await?)?;
        update(who, |record| record.key = Some(key.clone()))?;
        Ok(key)
    }

    /// The server forgets devices that were away for a year. Then this one signs in again.
    async fn tell(&self, who: &str, way: Way, path: &str, body: &str) -> Result<String, Fault> {
        let key = self.key(who).await?;
        match self.ask(way, path, &key, body).await {
            Err(Fault::SignedOut) => {
                update_known(who, |record| record.key = None);
                let key = self.key(who).await?;
                self.ask(way, path, &key, body).await
            }
            answer => answer,
        }
    }

    /// Whether there is a server, and what it does for this account. Someone who never switched
    /// anything on here only learns whether it is there.
    pub async fn look(&self, who: &str) -> Result<Option<Collecting>, Fault> {
        if !agreed(who) {
            let question = Question {
                way: Way::Get,
                path: "/status".into(),
                key: None,
                body: String::new(),
            };
            return match self.server.ask(question).await {
                Err(Fault::SignedOut) => Ok(None),
                Err(fault) => Err(fault),
                Ok(_) => Err(Fault::Missing),
            };
        }
        let status: Status = parsed(&self.tell(who, Way::Get, "/status", "").await?)?;
        let offset = platform::now().offset_minutes;
        Ok(status.collecting.map(|told| told.seen(offset)))
    }

    pub async fn start_sync(&self, who: &str) -> Result<(), Fault> {
        self.key(who).await?;
        update(who, |record| {
            record.part = Part::Both;
            record.generation = None;
        })
    }

    /// Saved music stays, also online. What the server collects still comes here.
    pub fn stop_sync(&self, who: &str, collecting: bool) {
        update_known(who, |record| {
            record.part = if collecting {
                Part::Take
            } else {
                Part::Nothing
            };
        });
    }

    /// Hands the permission of Spotify to the server.
    pub async fn start_collecting(&self, who: &str, permit: &str) -> Result<(), Fault> {
        let new = !agreed(who);
        let started = self.tell(who, Way::Put, "/collecting", permit).await;
        if let Err(fault) = started {
            if new {
                self.leave(who).await;
                let mut records = records();
                records.remove(who);
                let _ = write(&records);
            }
            return Err(fault);
        }
        update(who, |record| {
            if record.part == Part::Nothing {
                record.part = Part::Take;
                record.generation = None;
            }
        })
    }

    pub async fn stop_collecting(&self, who: &str) -> Result<(), Fault> {
        self.tell(who, Way::Delete, "/collecting", "").await?;
        update_known(who, |record| {
            if record.part == Part::Take {
                record.part = Part::Nothing;
            }
        });
        Ok(())
    }

    /// Deletes everything that the server has of this account.
    pub async fn delete(&self, who: &str) -> Result<(), Fault> {
        // First this device, so that a round on its way brings nothing back.
        let before = record(who);
        step_back(who);
        let deleted = self.tell(who, Way::Delete, "/data", "").await;
        if let (Err(_), Some(before)) = (&deleted, before) {
            update_known(who, |record| {
                record.part = before.part;
                record.generation = before.generation;
            });
        }
        deleted.map(|_| ())
    }

    /// Takes the key away when someone signs out. The next sign-in gets a new one.
    pub async fn leave(&self, who: &str) {
        let Some(key) = record(who).and_then(|record| record.key) else {
            return;
        };
        update_known(who, |record| record.key = None);
        // Without a connection the server keeps a key that nobody has any more.
        let _ = self.ask(Way::Delete, "/device", &key, "").await;
    }

    /// Forgets all accounts on this device. What is online stays there.
    pub async fn forget_all(&self) {
        let all = records();
        platform::remove(Store::Device, ONLINE);
        for key in all.into_values().filter_map(|record| record.key) {
            let _ = self.ask(Way::Delete, "/device", &key, "").await;
        }
    }

    /// Waits until a round has noticed that it should end.
    pub async fn settle(&self) {
        while self.busy.get() {
            platform::pause(std::time::Duration::from_millis(50)).await;
        }
    }

    /// Brings the library and the server to the same state. `None` if there was nothing to do.
    pub async fn round(&self, who: &str, library: &Library) -> Result<Option<Done>, Fault> {
        if !takes_part(who) || self.busy.replace(true) {
            return Ok(None);
        }
        let _turn = Turn(&self.busy);
        let mut answer = self.exchange(who, library).await;
        if matches!(answer, Err(Stop::Because(Fault::SignedOut))) {
            update_known(who, |record| record.key = None);
            answer = self.exchange(who, library).await;
        }
        match answer {
            Ok(done) => Ok(Some(done)),
            Err(Stop::Changed) => Ok(None),
            Err(Stop::Because(fault)) => {
                if fault == Fault::StartedOver {
                    step_back(who);
                }
                Err(fault)
            }
        }
    }

    async fn exchange(&self, who: &str, library: &Library) -> Result<Done, Stop> {
        let key = self.key(who).await.map_err(Stop::Because)?;
        let now = record(who).unwrap_or_default();
        let side = match now.part {
            Part::Nothing => return Err(Stop::Changed),
            Part::Take => Side::Take,
            Part::Both => Side::Both,
        };
        let remote = Middle {
            online: self,
            who,
            key,
            part: now.part,
            changed: Cell::new(false),
            fault: RefCell::new(None),
        };
        match run(library, &remote, now.generation, side).await {
            _ if remote.changed.get() => Err(Stop::Changed),
            Ok(done) => {
                let generation = Some(done.generation.clone());
                update_known(who, |record| record.generation = generation);
                Ok(done)
            }
            Err(problem) => Err(match remote.fault.take() {
                Some(fault) => Stop::Because(fault),
                None => problem.into(),
            }),
        }
    }
}

/// The server as the exchange sees it, for as long as nobody changes a switch.
struct Middle<'a> {
    online: &'a Online,
    who: &'a str,
    key: String,
    part: Part,
    changed: Cell<bool>,
    /// The exchange knows fewer reasons than the app can explain.
    fault: RefCell<Option<Fault>>,
}

impl Middle<'_> {
    async fn ask(&self, way: Way, path: &str, body: &str) -> Result<String, Problem> {
        let answer = self.online.ask(way, path, &self.key, body).await;
        let now = record(self.who).unwrap_or_default();
        if now.part != self.part || now.key.as_ref() != Some(&self.key) {
            self.changed.set(true);
            return Err(Problem::TryLater);
        }
        answer.map_err(|fault| self.failed(fault))
    }

    fn failed(&self, fault: Fault) -> Problem {
        *self.fault.borrow_mut() = Some(fault);
        Problem::TryLater
    }
}

impl Remote for Middle<'_> {
    fn centre(&self) -> analytify_sync::Pending<'_, Centre> {
        Box::pin(async move {
            let text = self.ask(Way::Get, "/marks", "").await?;
            parsed(&text).map_err(|fault| self.failed(fault))
        })
    }

    fn exchange(
        &self,
        generation: String,
        part: String,
        sent: Option<String>,
    ) -> analytify_sync::Pending<'_, String> {
        Box::pin(async move {
            let path = format!("/parts/{generation}/{part}");
            let body = sent.unwrap_or_default();
            self.ask(Way::Post, &path, &body).await
        })
    }
}

#[cfg(test)]
#[path = "tests/online.rs"]
mod tests;
