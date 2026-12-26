use crate::{Secret, mark};
use analytify_storage::{Change, Engine, StoreError};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::rc::Rc;

/// A day in milliseconds.
pub const DAY: i64 = 86_400_000;
const INVITATION: i64 = 7 * DAY;
const SESSION: i64 = 365 * DAY;
/// How often a session that is used gets longer.
const RENEW: i64 = 30 * DAY;
/// How long an old link can still say why it does not work.
const EXPLAIN: i64 = 30 * DAY;
const LONGEST_NAME: usize = 40;

const MEMBERS: &str = "club/member/";
const SESSIONS: &str = "club/session/";
const INVITATIONS: &str = "club/invitation/";
const KEYS: &str = "club/key/";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Problem {
    SignedOut,
    NotAllowed,
    /// The link or the person does not exist.
    Unknown,
    Expired,
    Used,
    BadName,
    NameTaken,
    Storage(StoreError),
}

impl From<StoreError> for Problem {
    fn from(error: StoreError) -> Self {
        Self::Storage(error)
    }
}

// These shapes are saved, so a field is never renamed or removed. New ones need a default.

#[derive(Serialize, Deserialize)]
struct MemberRecord {
    name: String,
    owner: bool,
    joined_ms: i64,
}

#[derive(Serialize, Deserialize)]
struct SessionRecord {
    member: String,
    until_ms: i64,
}

#[derive(Serialize, Deserialize)]
struct InvitationRecord {
    /// Name of the member who made it. `None` if it was made on the server itself.
    from: Option<String>,
    /// The member who gets a new session. Otherwise someone new joins.
    renews: Option<String>,
    until_ms: i64,
    used: bool,
}

#[derive(Serialize, Deserialize)]
struct KeyRecord {
    member: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Member {
    pub id: String,
    pub name: String,
    /// May invite and remove others. There is exactly one.
    pub owner: bool,
    /// Whether a scrobbler has a key.
    pub scrobbler: bool,
}

/// What someone sees before they accept.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Invitation {
    pub from: String,
    /// The name of the member who only gets a new session.
    pub renews: Option<String>,
}

/// Letters, numbers and signs that everyone can see. Hidden ones could imitate another name.
fn clean_name(name: &str) -> Result<String, Problem> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let fits = (1..=LONGEST_NAME).contains(&name.chars().count());
    if fits && !name.contains(hidden) {
        Ok(name)
    } else {
        Err(Problem::BadName)
    }
}

fn put(prefix: &str, id: &str, record: &impl Serialize) -> Change {
    let text = serde_json::to_string(record).expect("records always become JSON");
    Change::Put(format!("{prefix}{id}"), text)
}

fn parse<T: DeserializeOwned>(key: &str, text: &str) -> Result<T, StoreError> {
    // The key contains no secret, only its mark.
    serde_json::from_str(text).map_err(|_| StoreError::Damaged(key.into()))
}

/// Everyone in the league. Only one task at a time may change something.
#[derive(Clone)]
pub struct Club {
    engine: Rc<dyn Engine>,
}

impl Club {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self { engine }
    }

    async fn get<T: DeserializeOwned>(
        &self,
        prefix: &str,
        id: &str,
    ) -> Result<Option<T>, StoreError> {
        let key = format!("{prefix}{id}");
        let text = self.engine.read(vec![key.clone()]).await?.remove(0);
        text.map(|text| parse(&key, &text)).transpose()
    }

    /// Everything of one kind with its ID or mark.
    async fn all<T: DeserializeOwned>(&self, prefix: &str) -> Result<Vec<(String, T)>, StoreError> {
        let found = self.engine.scan(prefix.into()).await?;
        let found = found.into_iter();
        found
            .map(|(key, text)| Ok((key[prefix.len()..].into(), parse(&key, &text)?)))
            .collect()
    }

    async fn load(&self, id: &str) -> Result<Option<Member>, StoreError> {
        let Some(record) = self.get::<MemberRecord>(MEMBERS, id).await? else {
            return Ok(None);
        };
        let keys: Vec<(String, KeyRecord)> = self.all(KEYS).await?;
        Ok(Some(Member {
            id: id.into(),
            name: record.name,
            owner: record.owner,
            scrobbler: keys.iter().any(|(_, key)| key.member == id),
        }))
    }

    /// Who this session belongs to. Every use makes it last longer.
    pub async fn member(&self, session: &str, now: i64) -> Result<Member, Problem> {
        let id = mark(session);
        let record: Option<SessionRecord> = self.get(SESSIONS, &id).await?;
        let mut record = record
            .filter(|record| now < record.until_ms)
            .ok_or(Problem::SignedOut)?;
        let member = self.load(&record.member).await?.ok_or(Problem::SignedOut)?;
        if now + SESSION - record.until_ms >= RENEW {
            record.until_ms = now + SESSION;
            self.engine
                .commit(vec![put(SESSIONS, &id, &record)])
                .await?;
        }
        Ok(member)
    }

    async fn owner(&self, session: &str, now: i64) -> Result<Member, Problem> {
        let member = self.member(session, now).await?;
        if member.owner {
            Ok(member)
        } else {
            Err(Problem::NotAllowed)
        }
    }

    /// Everyone in the league by name.
    pub async fn members(&self, session: &str, now: i64) -> Result<Vec<Member>, Problem> {
        self.member(session, now).await?;
        let mut members = Vec::new();
        for (id, _) in self.all::<MemberRecord>(MEMBERS).await? {
            members.extend(self.load(&id).await?);
        }
        members.sort_by_key(|member| member.name.to_lowercase());
        Ok(members)
    }

    /// A link for the owner, made on the server itself. The first one makes the owner, later ones
    /// let the same owner in again.
    pub async fn first_link(&self, chance: [u8; 32], now: i64) -> Result<Secret, Problem> {
        let members: Vec<(String, MemberRecord)> = self.all(MEMBERS).await?;
        let owner = members.into_iter().find(|(_, member)| member.owner);
        let links: Vec<(String, InvitationRecord)> = self.all(INVITATIONS).await?;
        let old = links.into_iter().filter(|(_, link)| link.from.is_none());
        let old = old.map(|(id, _)| Change::Remove(format!("{INVITATIONS}{id}")));
        self.link(None, owner.map(|(id, _)| id), old.collect(), chance, now)
            .await
    }

    /// A link for someone new, or for a member who lost their device.
    pub async fn invite(
        &self,
        session: &str,
        renews: Option<&str>,
        chance: [u8; 32],
        now: i64,
    ) -> Result<Secret, Problem> {
        let owner = self.owner(session, now).await?;
        if let Some(id) = renews {
            self.load(id).await?.ok_or(Problem::Unknown)?;
        }
        let renews = renews.map(String::from);
        self.link(Some(owner.name), renews, Vec::new(), chance, now)
            .await
    }

    async fn link(
        &self,
        from: Option<String>,
        renews: Option<String>,
        mut changes: Vec<Change>,
        chance: [u8; 32],
        now: i64,
    ) -> Result<Secret, Problem> {
        let secret = Secret::new(chance);
        let record = InvitationRecord {
            from,
            renews,
            until_ms: now + INVITATION,
            used: false,
        };
        changes.push(put(INVITATIONS, &secret.mark(), &record));
        self.engine.commit(changes).await?;
        Ok(secret)
    }

    async fn open_link(&self, link: &str, now: i64) -> Result<InvitationRecord, Problem> {
        let record: Option<InvitationRecord> = self.get(INVITATIONS, &mark(link)).await?;
        let record = record.ok_or(Problem::Unknown)?;
        if record.used {
            return Err(Problem::Used);
        }
        if now >= record.until_ms {
            return Err(Problem::Expired);
        }
        Ok(record)
    }

    /// What a link is for. Looking does not use it up.
    pub async fn invitation(&self, link: &str, now: i64) -> Result<Invitation, Problem> {
        let record = self.open_link(link, now).await?;
        let renews = match &record.renews {
            Some(id) => Some(self.load(id).await?.ok_or(Problem::Unknown)?.name),
            None => None,
        };
        Ok(Invitation {
            from: record.from.unwrap_or_default(),
            renews,
        })
    }

    /// Accepts a link and hands back the session. The name only matters for someone new, and so does
    /// `id`, from which their permanent ID is made.
    pub async fn join(
        &self,
        link: &str,
        name: &str,
        session: Secret,
        id: Secret,
        now: i64,
    ) -> Result<Secret, Problem> {
        let mut invitation = self.open_link(link, now).await?;
        let mut changes = Vec::new();
        let member = match &invitation.renews {
            Some(member) => {
                changes.extend(self.sessions_of(member).await?);
                changes.extend(self.keys_of(member).await?);
                member.clone()
            }
            None => {
                let name = clean_name(name)?;
                let members: Vec<(String, MemberRecord)> = self.all(MEMBERS).await?;
                let same = |other: &str| other.to_lowercase() == name.to_lowercase();
                if members.iter().any(|(_, member)| same(&member.name)) {
                    return Err(Problem::NameTaken);
                }
                let record = MemberRecord {
                    name,
                    owner: invitation.from.is_none(),
                    joined_ms: now,
                };
                let id = id.text[..32].to_string();
                changes.push(put(MEMBERS, &id, &record));
                id
            }
        };
        invitation.used = true;
        changes.push(put(INVITATIONS, &mark(link), &invitation));
        let record = SessionRecord {
            member,
            until_ms: now + SESSION,
        };
        changes.push(put(SESSIONS, &session.mark(), &record));
        self.engine.commit(changes).await?;
        Ok(session)
    }

    async fn sessions_of(&self, id: &str) -> Result<Vec<Change>, StoreError> {
        let sessions: Vec<(String, SessionRecord)> = self.all(SESSIONS).await?;
        let theirs = sessions.into_iter().filter(|(_, s)| s.member == id);
        let gone = theirs.map(|(mark, _)| Change::Remove(format!("{SESSIONS}{mark}")));
        Ok(gone.collect())
    }

    async fn keys_of(&self, id: &str) -> Result<Vec<Change>, StoreError> {
        let keys: Vec<(String, KeyRecord)> = self.all(KEYS).await?;
        let theirs = keys.into_iter().filter(|(_, key)| key.member == id);
        let gone = theirs.map(|(mark, _)| Change::Remove(format!("{KEYS}{mark}")));
        Ok(gone.collect())
    }

    pub async fn sign_out(&self, session: &str) -> Result<(), Problem> {
        let key = format!("{SESSIONS}{}", mark(session));
        Ok(self.engine.commit(vec![Change::Remove(key)]).await?)
    }

    /// A key for the scrobbler of this member. The one before stops working.
    pub async fn new_key(
        &self,
        session: &str,
        chance: [u8; 32],
        now: i64,
    ) -> Result<Secret, Problem> {
        let member = self.member(session, now).await?.id;
        let mut changes = self.keys_of(&member).await?;
        let secret = Secret::new(chance);
        changes.push(put(KEYS, &secret.mark(), &KeyRecord { member }));
        self.engine.commit(changes).await?;
        Ok(secret)
    }

    pub async fn remove_key(&self, session: &str, now: i64) -> Result<(), Problem> {
        let member = self.member(session, now).await?.id;
        Ok(self.engine.commit(self.keys_of(&member).await?).await?)
    }

    /// Whose scrobbler this is.
    pub async fn by_key(&self, key: &str) -> Result<Option<Member>, Problem> {
        match self.get::<KeyRecord>(KEYS, &mark(key)).await? {
            Some(record) => Ok(self.load(&record.member).await?),
            None => Ok(None),
        }
    }

    /// Members may leave, and the owner may remove others. The owner has to stay, because nobody
    /// else could invite.
    pub async fn may_remove(&self, session: &str, id: &str, now: i64) -> Result<(), Problem> {
        let member = self.member(session, now).await?;
        if member.owner == (member.id == id) {
            return Err(Problem::NotAllowed);
        }
        self.load(id).await?.map(|_| ()).ok_or(Problem::Unknown)
    }

    /// Deletes a member with everything that lets them in. Their plays have to go first, because
    /// afterwards nobody knows any more whose they are.
    pub async fn remove(&self, id: &str) -> Result<(), Problem> {
        let mut changes = self.sessions_of(id).await?;
        changes.extend(self.keys_of(id).await?);
        let links: Vec<(String, InvitationRecord)> = self.all(INVITATIONS).await?;
        let theirs = links
            .into_iter()
            .filter(|(_, l)| l.renews.as_deref() == Some(id));
        changes.extend(theirs.map(|(mark, _)| Change::Remove(format!("{INVITATIONS}{mark}"))));
        changes.push(Change::Remove(format!("{MEMBERS}{id}")));
        self.engine.commit(changes).await?;
        Ok(self.engine.erase().await?)
    }

    /// The IDs of everyone, for work that the server does on its own.
    pub async fn ids(&self) -> Result<Vec<String>, Problem> {
        let members: Vec<(String, MemberRecord)> = self.all(MEMBERS).await?;
        Ok(members.into_iter().map(|(id, _)| id).collect())
    }

    /// Clears away what has run out. Call it when the server starts and once in a while.
    pub async fn tidy(&self, now: i64) -> Result<(), Problem> {
        let sessions: Vec<(String, SessionRecord)> = self.all(SESSIONS).await?;
        let sessions = sessions.into_iter().filter(|(_, s)| now >= s.until_ms);
        let mut gone: Vec<_> = sessions
            .map(|(mark, _)| Change::Remove(format!("{SESSIONS}{mark}")))
            .collect();
        let links: Vec<(String, InvitationRecord)> = self.all(INVITATIONS).await?;
        let links = links
            .into_iter()
            .filter(|(_, l)| now >= l.until_ms + EXPLAIN);
        gone.extend(links.map(|(mark, _)| Change::Remove(format!("{INVITATIONS}{mark}"))));
        Ok(self.engine.commit(gone).await?)
    }
}
