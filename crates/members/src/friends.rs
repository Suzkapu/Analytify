use crate::{
    DAY, Problem, Secret, mark,
    records::{all, clean_name, get, put},
};
use analytify_storage::{Change, Engine, StoreError};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

const INVITATION: i64 = 7 * DAY;
/// How long someone is left alone after they declined.
const PAUSE: i64 = 30 * DAY;
/// How long an old link can still say why it does not work.
const EXPLAIN: i64 = 30 * DAY;
const MOST_OPEN: usize = 20;
/// Cancelled links count here too, or making and cancelling them would fill the server.
const MOST_A_WEEK: usize = 100;
const LONGEST_ADDRESS: usize = 500;

const FACES: &str = "friends/face/";
const PAIRS: &str = "friends/pair/";
const LINKS: &str = "friends/link/";

/// Why something about friends does not work.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The link never existed, or someone blocked the other one. Nobody learns which.
    Unknown,
    Expired,
    Used,
    Cancelled,
    /// It is their own link.
    Yourself,
    /// They declined this person less than 30 days ago.
    Declined,
    TooMany,
    BadName,
    BadPicture,
    /// They have not chosen yet what others see of them.
    NoFace,
    Storage(StoreError),
}

impl From<StoreError> for Refusal {
    fn from(error: StoreError) -> Self {
        Self::Storage(error)
    }
}

// These shapes are saved, so a field is never renamed or removed. New ones need a default.

/// All that others see of someone.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Face {
    pub name: String,
    pub picture: Option<String>,
}

/// Everything between two people is one record, so both sides always agree.
#[derive(Serialize, Deserialize)]
struct PairRecord {
    people: [String; 2],
    since_ms: Option<i64>,
    /// Who of the two blocked the other one.
    blocked_by: Vec<String>,
    /// Who declined, and until when they are left alone.
    declined: Vec<(String, i64)>,
}

impl PairRecord {
    fn other(&self, id: &str) -> Option<&String> {
        let [a, b] = &self.people;
        match id {
            id if id == a => Some(b),
            id if id == b => Some(a),
            _ => None,
        }
    }

    /// Forgets `me`, except that the other one wants to be left alone. Their ID goes as well. The
    /// mark of the pair is enough to know them if they come back.
    fn without(mut self, me: &str) -> Self {
        self.since_ms = None;
        self.blocked_by.retain(|who| who != me);
        self.declined.retain(|(who, _)| who != me);
        for id in self.people.iter_mut().filter(|id| *id == me) {
            id.clear();
        }
        self
    }

    fn change(&self, id: &str) -> Change {
        if self.since_ms.is_none() && self.blocked_by.is_empty() && self.declined.is_empty() {
            Change::Remove(format!("{PAIRS}{id}"))
        } else {
            put(PAIRS, id, self)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum State {
    Open,
    Used,
    Cancelled,
}

#[derive(Serialize, Deserialize)]
struct LinkRecord {
    from: String,
    until_ms: i64,
    state: State,
}

impl LinkRecord {
    fn is_open(&self, now: i64) -> bool {
        self.state == State::Open && now < self.until_ms
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Friend {
    pub id: String,
    pub face: Face,
    pub since_ms: i64,
}

/// A link that nobody has used yet. Its ID cancels or renews it but does not open it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OpenInvitation {
    pub id: String,
    pub until_ms: i64,
}

/// The same for both sides, whoever is named first.
fn pair(a: &str, b: &str) -> String {
    let mut both = [a, b];
    both.sort_unstable();
    let [first, second] = both;
    // The length keeps two different pairs apart.
    mark(&format!("{}/{first}/{second}", first.len()))
}

/// Who is friends with whom. The IDs come from the server after it has checked who is asking. Only
/// one task at a time may change something. Being friends shares nothing.
#[derive(Clone)]
pub struct Friends {
    engine: Rc<dyn Engine>,
}

impl Friends {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self { engine }
    }

    async fn between(&self, a: &str, b: &str) -> Result<PairRecord, StoreError> {
        let found = get(&*self.engine, PAIRS, &pair(a, b)).await?;
        Ok(found.unwrap_or_else(|| PairRecord {
            people: [a.into(), b.into()],
            since_ms: None,
            blocked_by: Vec::new(),
            declined: Vec::new(),
        }))
    }

    async fn pairs_of(&self, me: &str) -> Result<Vec<(String, PairRecord)>, StoreError> {
        let pairs: Vec<(String, PairRecord)> = all(&*self.engine, PAIRS).await?;
        let mine = pairs
            .into_iter()
            .filter(|(_, pair)| pair.other(me).is_some());
        Ok(mine.collect())
    }

    async fn links_of(&self, me: &str) -> Result<Vec<(String, LinkRecord)>, StoreError> {
        let links: Vec<(String, LinkRecord)> = all(&*self.engine, LINKS).await?;
        Ok(links.into_iter().filter(|(_, l)| l.from == me).collect())
    }

    /// What others see of someone, if they have chosen it.
    pub async fn face(&self, id: &str) -> Result<Option<Face>, StoreError> {
        get(&*self.engine, FACES, &mark(id)).await
    }

    async fn commit(&self, changes: Vec<Change>) -> Result<(), Refusal> {
        Ok(self.engine.commit(changes).await?)
    }

    /// Sets what others see. Without it nobody can invite or accept.
    pub async fn introduce(
        &self,
        me: &str,
        name: &str,
        picture: Option<&str>,
    ) -> Result<(), Refusal> {
        let name = clean_name(name).map_err(|_: Problem| Refusal::BadName)?;
        // The devices of friends load this address.
        let safe = |address: &str| {
            address.starts_with("https://")
                && address.len() <= LONGEST_ADDRESS
                && address.chars().all(|c| c.is_ascii_graphic())
        };
        if !picture.is_none_or(safe) {
            return Err(Refusal::BadPicture);
        }
        let picture = picture.map(String::from);
        let mut changes = vec![put(FACES, &mark(me), &Face { name, picture })];
        // Whoever blocked them before they left can see and end that again.
        let pairs: Vec<(String, PairRecord)> = all(&*self.engine, PAIRS).await?;
        for (id, mut between) in pairs {
            let other = between.other("").cloned();
            if let Some(other) = other.filter(|other| pair(me, other) == id) {
                between.people = [me.into(), other];
                changes.push(between.change(&id));
            }
        }
        self.commit(changes).await
    }

    async fn new_link(
        &self,
        me: &str,
        mut changes: Vec<Change>,
        chance: [u8; 32],
        now: i64,
    ) -> Result<Secret, Refusal> {
        let links = self.links_of(me).await?;
        let this_week = links.iter().filter(|(_, link)| now < link.until_ms);
        if this_week.count() >= MOST_A_WEEK {
            return Err(Refusal::TooMany);
        }
        let secret = Secret::new(chance);
        let record = LinkRecord {
            from: me.into(),
            until_ms: now + INVITATION,
            state: State::Open,
        };
        changes.push(put(LINKS, &secret.mark(), &record));
        self.commit(changes).await?;
        Ok(secret)
    }

    /// A link for one person.
    pub async fn invite(&self, me: &str, chance: [u8; 32], now: i64) -> Result<Secret, Refusal> {
        self.face(me).await?.ok_or(Refusal::NoFace)?;
        if self.invitations(me, now).await?.len() >= MOST_OPEN {
            return Err(Refusal::TooMany);
        }
        self.new_link(me, Vec::new(), chance, now).await
    }

    /// The links that still work, the oldest first.
    pub async fn invitations(&self, me: &str, now: i64) -> Result<Vec<OpenInvitation>, Refusal> {
        let links = self.links_of(me).await?.into_iter();
        let open = links.filter(|(_, link)| link.is_open(now));
        let mut open: Vec<_> = open
            .map(|(id, link)| OpenInvitation {
                id,
                until_ms: link.until_ms,
            })
            .collect();
        open.sort_by_key(|link| link.until_ms);
        Ok(open)
    }

    async fn own_link(&self, me: &str, id: &str) -> Result<LinkRecord, Refusal> {
        let link: Option<LinkRecord> = get(&*self.engine, LINKS, id).await?;
        let link = link.filter(|link| link.from == me);
        let link = link.ok_or(Refusal::Unknown)?;
        match link.state {
            State::Used => Err(Refusal::Used),
            _ => Ok(link),
        }
    }

    pub async fn cancel(&self, me: &str, id: &str) -> Result<(), Refusal> {
        let mut link = self.own_link(me, id).await?;
        link.state = State::Cancelled;
        self.commit(vec![put(LINKS, id, &link)]).await
    }

    /// Seven more days with a new link. The one before stops working, wherever it was sent.
    pub async fn renew(
        &self,
        me: &str,
        id: &str,
        chance: [u8; 32],
        now: i64,
    ) -> Result<Secret, Refusal> {
        let mut link = self.own_link(me, id).await?;
        let others = self.invitations(me, now).await?;
        if others.iter().filter(|other| other.id != id).count() >= MOST_OPEN {
            return Err(Refusal::TooMany);
        }
        link.state = State::Cancelled;
        self.new_link(me, vec![put(LINKS, id, &link)], chance, now)
            .await
    }

    /// The link and everything between the two, if `me` may answer it.
    async fn open(
        &self,
        me: &str,
        link: &str,
        now: i64,
    ) -> Result<(LinkRecord, PairRecord), Refusal> {
        let record: Option<LinkRecord> = get(&*self.engine, LINKS, &mark(link)).await?;
        let record = record.ok_or(Refusal::Unknown)?;
        if record.from == me {
            return Err(Refusal::Yourself);
        }
        let pair = self.between(me, &record.from).await?;
        if !pair.blocked_by.is_empty() {
            return Err(Refusal::Unknown);
        }
        // A second tap or a second device comes to the same result.
        if pair.since_ms.is_some() {
            return Ok((record, pair));
        }
        match record.state {
            State::Used => return Err(Refusal::Used),
            State::Cancelled => return Err(Refusal::Cancelled),
            State::Open if now >= record.until_ms => return Err(Refusal::Expired),
            State::Open => {}
        }
        if pair
            .declined
            .iter()
            .any(|(who, until)| who == me && now < *until)
        {
            return Err(Refusal::Declined);
        }
        Ok((record, pair))
    }

    /// Who sent a link. Looking does not use it up.
    pub async fn look(&self, me: &str, link: &str, now: i64) -> Result<Face, Refusal> {
        let (link, _) = self.open(me, link, now).await?;
        self.face(&link.from).await?.ok_or(Refusal::Unknown)
    }

    pub async fn accept(&self, me: &str, link: &str, now: i64) -> Result<(), Refusal> {
        let (mut record, mut between) = self.open(me, link, now).await?;
        if between.since_ms.is_some() {
            return Ok(());
        }
        self.face(me).await?.ok_or(Refusal::NoFace)?;
        record.state = State::Used;
        between.since_ms = Some(now);
        between.declined.clear();
        self.commit(vec![
            put(LINKS, &mark(link), &record),
            between.change(&pair(me, &record.from)),
        ])
        .await
    }

    /// Uses the link up. Further links from the same person do nothing for 30 days.
    pub async fn decline(&self, me: &str, link: &str, now: i64) -> Result<(), Refusal> {
        let (mut record, mut between) = self.open(me, link, now).await?;
        if between.since_ms.is_some() {
            return Err(Refusal::Used);
        }
        record.state = State::Used;
        between.declined.retain(|(who, _)| who != me);
        between.declined.push((me.into(), now + PAUSE));
        self.commit(vec![
            put(LINKS, &mark(link), &record),
            between.change(&pair(me, &record.from)),
        ])
        .await
    }

    /// Everyone by name.
    pub async fn list(&self, me: &str) -> Result<Vec<Friend>, Refusal> {
        let mut friends = Vec::new();
        for (_, pair) in self.pairs_of(me).await? {
            let (Some(other), Some(since_ms)) = (pair.other(me), pair.since_ms) else {
                continue;
            };
            let face = self.face(other).await?;
            friends.extend(face.map(|face| Friend {
                id: other.clone(),
                face,
                since_ms,
            }));
        }
        friends.sort_by_key(|friend| friend.face.name.to_lowercase());
        Ok(friends)
    }

    /// Ask this again for every access, because the page of a former friend may still be open.
    pub async fn are_friends(&self, a: &str, b: &str) -> Result<bool, Refusal> {
        Ok(self.between(a, b).await?.since_ms.is_some())
    }

    pub async fn remove(&self, me: &str, other: &str) -> Result<(), Refusal> {
        let mut between = self.between(me, other).await?;
        between.since_ms = None;
        self.commit(vec![between.change(&pair(me, other))]).await
    }

    /// Ends the friendship. Neither of the two can use a link of the other one any more.
    pub async fn block(&self, me: &str, other: &str) -> Result<(), Refusal> {
        if me == other {
            return Err(Refusal::Yourself);
        }
        // Without this, anyone could fill the server with people who don't exist.
        self.face(other).await?.ok_or(Refusal::Unknown)?;
        let mut between = self.between(me, other).await?;
        between.since_ms = None;
        if !between.blocked_by.iter().any(|who| who == me) {
            between.blocked_by.push(me.into());
        }
        self.commit(vec![between.change(&pair(me, other))]).await
    }

    /// Does not bring the friendship back, and does not end a block by the other one.
    pub async fn unblock(&self, me: &str, other: &str) -> Result<(), Refusal> {
        let mut between = self.between(me, other).await?;
        between.blocked_by.retain(|who| who != me);
        self.commit(vec![between.change(&pair(me, other))]).await
    }

    /// Whom `me` blocked, with their names. Being blocked by someone is never shown.
    pub async fn blocked(&self, me: &str) -> Result<Vec<(String, Face)>, Refusal> {
        let mut blocked = Vec::new();
        for (_, pair) in self.pairs_of(me).await? {
            let mine = pair.blocked_by.iter().any(|who| who == me);
            if let Some(other) = pair.other(me).filter(|_| mine) {
                let face = self.face(other).await?;
                blocked.extend(face.map(|face| (other.clone(), face)));
            }
        }
        blocked.sort_by_key(|(_, face)| face.name.to_lowercase());
        Ok(blocked)
    }

    /// Deletes everything about someone who leaves, also on the side of their friends. Only a block
    /// or a refusal by someone else stays, or leaving and coming back would get around it.
    pub async fn clear(&self, me: &str) -> Result<(), Refusal> {
        let pairs = self.pairs_of(me).await?.into_iter();
        let mut changes: Vec<_> = pairs
            .map(|(id, pair)| pair.without(me).change(&id))
            .collect();
        let links = self.links_of(me).await?.into_iter();
        changes.extend(links.map(|(id, _)| Change::Remove(format!("{LINKS}{id}"))));
        changes.push(Change::Remove(format!("{FACES}{}", mark(me))));
        self.commit(changes).await?;
        Ok(self.engine.erase().await?)
    }

    /// Whether anything is left about this ID. Whoever hands out the IDs has to keep it until then,
    /// or a blocked person would come back as someone else.
    pub async fn knows(&self, me: &str) -> Result<bool, Refusal> {
        if self.face(me).await?.is_some() || !self.pairs_of(me).await?.is_empty() {
            return Ok(true);
        }
        let pairs: Vec<(String, PairRecord)> = all(&*self.engine, PAIRS).await?;
        let gone = |(id, between): &(String, PairRecord)| {
            let other = between.other("");
            other.is_some_and(|other| pair(me, other) == *id)
        };
        Ok(pairs.iter().any(gone))
    }

    /// Clears away what has run out. Call it when the server starts and once in a while.
    pub async fn tidy(&self, now: i64) -> Result<(), Refusal> {
        let links: Vec<(String, LinkRecord)> = all(&*self.engine, LINKS).await?;
        let old = links
            .into_iter()
            .filter(|(_, l)| now >= l.until_ms + EXPLAIN);
        let mut changes: Vec<_> = old
            .map(|(id, _)| Change::Remove(format!("{LINKS}{id}")))
            .collect();
        let pairs: Vec<(String, PairRecord)> = all(&*self.engine, PAIRS).await?;
        for (id, mut pair) in pairs {
            let before = pair.declined.len();
            pair.declined.retain(|(_, until)| now < *until);
            if pair.declined.len() != before {
                changes.push(pair.change(&id));
            }
        }
        self.commit(changes).await
    }
}
