use crate::{Keep, Provider};
use analytify_core::{Account, Moment, SourceError, SourceId};
use analytify_legacy::convert;
use analytify_members::{Secret, mark};
use analytify_storage::{
    Archive, Change, Engine, Gate, Held, Imported, Library, StoreError, inspect,
};
use analytify_sync::{AGREED, Centre};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet},
    rc::Rc,
};

const DAY: i64 = 86_400_000;
/// A device that was away for longer signs in again.
const FORGOTTEN: i64 = 366 * DAY;

/// Why something is not possible.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Problem {
    /// The server does not know this device any more.
    SignedOut,
    /// Everything was deleted since the device was here last.
    StartedOver,
    Unreadable,
    /// There is no room left for more music.
    Full,
    /// This server does not offer it.
    SwitchedOff,
    /// Something about friends is not possible, with a short name for the reason.
    Friends(&'static str),
    Source(SourceError),
    Storage(StoreError),
}

impl From<StoreError> for Problem {
    fn from(error: StoreError) -> Self {
        Self::Storage(error)
    }
}

/// What the switches in the app show.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct Status {
    pub generation: String,
    pub collecting: Option<Collecting>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Collecting {
    pub since_ms: i64,
    /// The last round without a problem.
    pub last_ms: Option<i64>,
    /// `None` if only the person can go on.
    pub next_ms: Option<i64>,
    pub problem: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Person {
    pub id: String,
    pub former: Option<String>,
    pub generation: String,
    pub collecting: Option<Collecting>,
    /// How much each part of the music takes.
    #[serde(default)]
    pub sizes: BTreeMap<String, usize>,
}

impl Person {
    pub(crate) fn account(&self) -> Account {
        Account {
            source: SourceId::Spotify,
            id: self.id.clone(),
            former: self.former.clone(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Device {
    account: String,
    seen_ms: i64,
}

/// What an import of old data found. Only counts, so that it can be shown to anyone.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Found {
    pub people: usize,
    /// People who were never here. Their data waits for them.
    pub waiting: usize,
    /// People who deleted everything here.
    pub refused: usize,
    pub rankings: usize,
    pub plays: usize,
    pub already: usize,
    pub skipped: usize,
}

/// How many characters of music there may be, for each person and for all together. Everyone with a
/// Spotify account can come here, and the website lives on the same computer.
#[derive(Clone, Copy)]
pub struct Room {
    pub each: usize,
    pub all: usize,
}

const ROOM: Room = Room {
    each: 32_000_000,
    all: 256_000_000,
};

/// Everything the server knows and does. Music is saved the same way as on a device, separately for
/// each account.
pub struct House {
    pub(crate) engine: Rc<dyn Engine>,
    pub(crate) provider: Rc<dyn Provider>,
    pub(crate) clock: Rc<dyn Fn() -> Moment>,
    /// Rounds on their way. Closing the gate of one stops it from saving anything.
    pub(crate) rounds: RefCell<BTreeMap<String, Rc<Gate>>>,
    room: Room,
    pub(crate) friends_on: bool,
}

const PEOPLE: &str = "server/account/";
const DEVICES: &str = "server/device/";

fn person_key(id: &str) -> String {
    format!("{PEOPLE}{}", mark(id))
}

pub(crate) fn grant_key(id: &str) -> String {
    format!("server/grant/{}", mark(id))
}

pub(crate) fn put(key: String, value: &impl Serialize) -> Change {
    let text = serde_json::to_string(value).expect("records always become JSON");
    Change::Put(key, text)
}

fn read_as<T: DeserializeOwned>(key: &str, text: &str) -> Result<T, StoreError> {
    serde_json::from_str(text).map_err(|_| StoreError::Damaged(key.into()))
}

/// Whoever deleted everything gets nothing back from the old service. Only a mark of the older ID
/// stays, also if they are forgotten here.
fn emptied_key(former: &str) -> String {
    format!("server/emptied/{}", mark(former))
}

/// Where data of someone waits who was never here.
fn waiting(former: &str) -> Account {
    Account {
        source: SourceId::Spotify,
        id: format!("waiting {former}"),
        former: Some(former.into()),
    }
}

pub(crate) fn chance() -> [u8; 32] {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("secrets need a safe source of chance");
    bytes
}

/// Does not tell anything about the account, so it may stand anywhere.
pub(crate) fn generation() -> String {
    let mut text = Secret::new(chance()).text;
    text.truncate(32);
    text
}

impl House {
    pub fn new(
        engine: Rc<dyn Engine>,
        provider: Rc<dyn Provider>,
        clock: Rc<dyn Fn() -> Moment>,
    ) -> Self {
        Self {
            engine,
            provider,
            clock,
            rounds: RefCell::default(),
            room: ROOM,
            friends_on: false,
        }
    }

    pub fn with_room(self, room: Room) -> Self {
        Self { room, ..self }
    }

    /// Lets people become friends. Without this the server refuses every request about it.
    pub fn with_friends(self, friends_on: bool) -> Self {
        Self { friends_on, ..self }
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        key: &str,
    ) -> Result<Option<T>, StoreError> {
        let text = self.engine.read(vec![key.into()]).await?.remove(0);
        text.map(|text| read_as(key, &text)).transpose()
    }

    pub(crate) async fn all<T: DeserializeOwned>(
        &self,
        prefix: &str,
    ) -> Result<Vec<(String, T)>, StoreError> {
        let pairs = self.engine.scan(prefix.into()).await?.into_iter();
        pairs
            .map(|(key, text)| read_as(&key, &text).map(|value| (key, value)))
            .collect()
    }

    pub(crate) async fn library(
        &self,
        engine: Rc<dyn Engine>,
        account: Account,
    ) -> Result<Library, StoreError> {
        Library::open(engine, account, AGREED).await
    }

    pub(crate) async fn person(&self, id: &str) -> Result<Option<Person>, StoreError> {
        self.get(&person_key(id)).await
    }

    pub(crate) async fn people(&self) -> Result<Vec<Person>, StoreError> {
        let people = self.all(PEOPLE).await?.into_iter();
        Ok(people.map(|(_, person)| person).collect())
    }

    pub(crate) async fn save(&self, person: &Person, more: Vec<Change>) -> Result<(), StoreError> {
        let mut changes = vec![put(person_key(&person.id), person)];
        changes.extend(more);
        self.engine.commit(changes).await
    }

    async fn own_library(&self, person: &Person) -> Result<Library, StoreError> {
        self.library(self.engine.clone(), person.account()).await
    }

    /// Lets a device in that can read the account at the provider. The secret is its key here.
    pub async fn connect(&self, access: String) -> Result<Secret, Problem> {
        let account = self.provider.whose(access).await;
        let account = account.map_err(Problem::Source)?;
        let person = match self.person(&account.id).await? {
            Some(person) => Person {
                former: account.former,
                ..person
            },
            None => Person {
                id: account.id,
                former: account.former,
                generation: generation(),
                collecting: None,
                sizes: BTreeMap::new(),
            },
        };
        let secret = Secret::new(chance());
        let device = Device {
            account: person.id.clone(),
            seen_ms: (self.clock)().utc_ms,
        };
        let key = format!("{DEVICES}{}", mark(&secret.text));
        self.save(&person, vec![put(key, &device)]).await?;
        self.hand_over(&person).await?;
        Ok(secret)
    }

    /// Gives someone the old data that waited for them.
    async fn hand_over(&self, person: &Person) -> Result<(), StoreError> {
        let Some(former) = &person.former else {
            return Ok(());
        };
        let waiting = self.library(self.engine.clone(), waiting(former)).await?;
        let mut archive = waiting.export().await?;
        if archive.rankings.is_empty() && archive.plays.is_empty() {
            return Ok(());
        }
        archive.account = person.id.clone();
        self.own_library(person).await?.import(archive).await?;
        waiting.clear().await
    }

    /// The person behind the key of a device.
    pub(crate) async fn by_key(&self, key: &str) -> Result<Person, Problem> {
        let place = format!("{DEVICES}{}", mark(key));
        let Some(mut device) = self.get::<Device>(&place).await? else {
            return Err(Problem::SignedOut);
        };
        let now = (self.clock)().utc_ms;
        if now - device.seen_ms >= DAY {
            device.seen_ms = now;
            self.engine.commit(vec![put(place, &device)]).await?;
        }
        let person = self.person(&device.account).await?;
        person.ok_or(Problem::SignedOut)
    }

    /// Forgets a device. The music stays for the next one.
    pub async fn disconnect(&self, key: &str) -> Result<(), Problem> {
        let person = match self.by_key(key).await {
            Err(Problem::SignedOut) => return Ok(()),
            person => person?,
        };
        let place = format!("{DEVICES}{}", mark(key));
        self.engine.commit(vec![Change::Remove(place)]).await?;
        let devices = self.all::<Device>(DEVICES).await?;
        let other = devices.iter().any(|(_, d)| d.account == person.id);
        let empty = self.own_library(&person).await?.marks().await?.is_empty();
        let alone = self.friend_id(&person.id).await?.is_none();
        if !other && empty && alone && person.collecting.is_none() {
            let gone = vec![Change::Remove(person_key(&person.id))];
            self.engine.commit(gone).await?;
        }
        Ok(self.engine.erase().await?)
    }

    pub async fn status(&self, key: &str) -> Result<Status, Problem> {
        let person = self.by_key(key).await?;
        Ok(Status {
            generation: person.generation,
            collecting: person.collecting,
        })
    }

    pub async fn centre(&self, key: &str) -> Result<Centre, Problem> {
        let person = self.by_key(key).await?;
        Ok(Centre {
            marks: self.own_library(&person).await?.marks().await?,
            generation: person.generation,
        })
    }

    /// Takes a part of the music and answers with everything there is of it.
    pub async fn exchange(
        &self,
        key: &str,
        generation: &str,
        part: &str,
        sent: Option<&str>,
    ) -> Result<String, Problem> {
        let person = self.by_key(key).await?;
        if person.generation != generation {
            return Err(Problem::StartedOver);
        }
        if let Some(sent) = sent {
            // The room only counts the named part.
            if !Archive::parse(sent).is_ok_and(|sent| sent.is_only(part)) {
                return Err(Problem::Unreadable);
            }
            self.make_room(&person, sent.len()).await?;
        }
        let library = self.own_library(&person).await?;
        let answer = analytify_sync::exchange(&library, part, sent).await?;
        if person.sizes.get(part) != Some(&answer.len()) {
            let mut person = person;
            person.sizes.insert(part.into(), answer.len());
            self.save(&person, Vec::new()).await?;
        }
        Ok(answer)
    }

    /// Nothing of what arrives may be new, but nobody knows that yet. So all of it needs room.
    async fn make_room(&self, person: &Person, more: usize) -> Result<(), Problem> {
        let used = |person: &Person| person.sizes.values().sum::<usize>();
        let all: usize = self.people().await?.iter().map(used).sum();
        if used(person) + more > self.room.each || all + more > self.room.all {
            return Err(Problem::Full);
        }
        Ok(())
    }

    /// Ends a round on its way. What it still gets is not saved.
    pub(crate) fn end_round(&self, id: &str) {
        if let Some(gate) = self.rounds.borrow_mut().remove(id) {
            gate.set_open(false);
        }
    }

    /// Collects from now on, as far as this permission allows it.
    pub async fn start_collecting(&self, key: &str, grant: String) -> Result<(), Problem> {
        let person = self.by_key(key).await?;
        let latest = Rc::new(RefCell::new(grant.clone()));
        let keep: Keep = {
            let latest = latest.clone();
            Rc::new(move |grant| {
                *latest.borrow_mut() = grant;
                Box::pin(std::future::ready(()))
            })
        };
        let source = self.provider.source(grant, keep);
        let account = source.ok_or(Problem::Unreadable)?.account().await;
        if account.map_err(Problem::Source)?.id != person.id {
            return Err(StoreError::OtherAccount.into());
        }
        // Someone may have signed out or deleted everything while the answer was on its way.
        let now = self.by_key(key).await?;
        if now.generation != person.generation {
            return Err(Problem::StartedOver);
        }
        self.end_round(&now.id);
        let at = (self.clock)().utc_ms;
        let person = Person {
            collecting: Some(Collecting {
                since_ms: at,
                last_ms: None,
                next_ms: Some(at),
                problem: None,
            }),
            ..now
        };
        let grant = Change::Put(grant_key(&person.id), latest.borrow().clone());
        self.save(&person, vec![grant]).await?;
        Ok(self.engine.erase().await?)
    }

    /// Forgets the permission. What was collected stays.
    pub async fn stop_collecting(&self, key: &str) -> Result<(), Problem> {
        let person = self.by_key(key).await?;
        let person = Person {
            collecting: None,
            ..person
        };
        self.stop(person, Vec::new()).await
    }

    async fn stop(&self, person: Person, more: Vec<Change>) -> Result<(), Problem> {
        self.end_round(&person.id);
        let mut changes = vec![Change::Remove(grant_key(&person.id))];
        changes.extend(more);
        self.save(&person, changes).await?;
        Ok(self.engine.erase().await?)
    }

    /// Deletes all music and friends of this person and stops collecting. Their devices keep what they have.
    pub async fn delete(&self, key: &str) -> Result<(), Problem> {
        let person = self.by_key(key).await?;
        let former = person.former.as_deref();
        let emptied = former.map(|former| put(emptied_key(former), &true));
        // First the new generation, so that no device brings anything back in between.
        let next = Person {
            generation: generation(),
            collecting: None,
            sizes: BTreeMap::new(),
            ..person.clone()
        };
        self.stop(next, emptied.into_iter().collect()).await?;
        // The music first, so that nothing wrong with friends can keep it here.
        self.own_library(&person).await?.clear().await?;
        self.leave_friends(&person.id).await
    }

    /// Takes the export of the previous Analytify. Doing it twice adds nothing the second time.
    pub async fn import(&self, export: &str) -> Result<Found, Problem> {
        let all = convert(export).map_err(|_| Problem::Unreadable)?;
        let people = self.people().await?;
        let mut found = Found::default();
        for (archive, _) in all {
            found.people += 1;
            if self.get::<bool>(&emptied_key(&archive.account)).await? == Some(true) {
                found.refused += 1;
                continue;
            }
            let former = Some(&archive.account);
            let person = people.iter().find(|p| p.former.as_ref() == former);
            let account = match person {
                Some(person) => person.account(),
                None => {
                    found.waiting += 1;
                    waiting(&archive.account)
                }
            };
            let library = self.library(self.engine.clone(), account).await?;
            let Imported {
                rankings,
                plays,
                already,
                skipped,
            } = library.import(archive).await?;
            found.rankings += rankings;
            found.plays += plays;
            found.already += already;
            found.skipped += skipped;
        }
        Ok(found)
    }

    /// Reads everything once, to find out whether a copy of the data could take its place.
    pub async fn check(&self) -> Result<Held, StoreError> {
        self.people().await?;
        self.all::<Device>(DEVICES).await?;
        inspect(&*self.engine).await
    }

    /// Forgets devices that nobody uses any more and invitations that ran out.
    pub async fn tidy(&self) -> Result<(), Problem> {
        let now = (self.clock)().utc_ms;
        self.tidy_friends(now).await?;
        let devices = self.all::<Device>(DEVICES).await?.into_iter();
        let old = devices.filter(|(_, device)| now - device.seen_ms > FORGOTTEN);
        let old: HashSet<_> = old.map(|(key, _)| key).collect();
        if old.is_empty() {
            return Ok(());
        }
        let old = old.into_iter().map(Change::Remove);
        self.engine.commit(old.collect()).await?;
        Ok(self.engine.erase().await?)
    }
}
