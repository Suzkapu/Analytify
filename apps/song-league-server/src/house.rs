use analytify_core::{Account, Moment, Play, PlayLog, Retention, Service, SourceId, StorageRules};
use analytify_members::{Club, DAY, Member, Problem};
use analytify_scrobbler::{answer, read};
use analytify_storage::{Engine, Library, Origin, StoreError};
use std::{rc::Rc, time::Duration};

/// A pick counts for up to four rounds, and each day looks back four weeks. After that nobody
/// needs a play any more.
const KEEP: Duration = Duration::from_millis(100 * DAY as u64);

/// Everything the server keeps, and what it does with it.
pub struct House {
    pub club: Club,
    engine: Rc<dyn Engine>,
}

impl House {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self {
            club: Club::new(engine.clone()),
            engine,
        }
    }

    async fn library(&self, member: &str) -> Result<Library, StoreError> {
        let account = Account {
            source: SourceId::Scrobbler,
            id: member.into(),
            former: None,
        };
        let rules = StorageRules {
            plays: Retention::Limited(KEEP),
            ..Default::default()
        };
        Library::open(self.engine.clone(), account, rules).await
    }

    /// Takes a delivery and says with which status and text to answer. `offset` is that of the clock
    /// on the wall at a time in UTC, in minutes.
    pub async fn receive(
        &self,
        key: &str,
        body: &str,
        now: i64,
        offset: impl Fn(i64) -> i16,
    ) -> (u16, String) {
        let member = match self.club.by_key(key).await {
            Ok(Some(member)) => member,
            Ok(None) => return refusal(401, "Invalid authorization token."),
            Err(_) => return later(),
        };
        let mut result = read(body, now, offset);
        if let Ok(delivery) = &mut result {
            // Spotify's data may not be saved, and a play of unknown origin could be from there.
            let allowed = |play: &Play| play.service.is_some_and(Service::allows_games);
            delivery.plays.retain(allowed);
            if !delivery.plays.is_empty() {
                let plays = delivery.plays.clone();
                if self.keep(&member.id, plays, now).await.is_err() {
                    return later();
                }
            }
        }
        answer(&result)
    }

    async fn keep(&self, member: &str, plays: Vec<Play>, now: i64) -> Result<(), StoreError> {
        let log = PlayLog::new(plays, Vec::new(), Moment::from_utc(now, 0));
        let library = self.library(member).await?;
        library.keep_plays(&log, Origin::Server).await.map(|_| ())
    }

    /// The member behind a session with their plays, newest first.
    pub async fn me(&self, session: &str, now: i64) -> Result<(Member, Vec<Play>), Problem> {
        let member = self.club.member(session, now).await?;
        let library = self.library(&member.id).await?;
        let log = library.plays(Moment::from_utc(now, 0)).await?;
        Ok((member, log.plays))
    }

    /// Deletes a member with everything they listened to.
    pub async fn remove(&self, session: &str, id: &str, now: i64) -> Result<(), Problem> {
        self.club.may_remove(session, id, now).await?;
        self.library(id).await?.clear().await?;
        self.club.remove(id).await
    }

    /// Deletes what nobody needs any more.
    pub async fn tidy(&self, now: i64) -> Result<(), Problem> {
        self.club.tidy(now).await?;
        for id in self.club.ids().await? {
            let library = self.library(&id).await?;
            library.forget_expired(Moment::from_utc(now, 0)).await?;
        }
        Ok(())
    }
}

fn refusal(code: u16, error: &str) -> (u16, String) {
    let text = serde_json::json!({ "code": code, "error": error });
    (code, text.to_string())
}

/// The scrobbler keeps its plays and sends them again.
fn later() -> (u16, String) {
    refusal(503, "Nothing could be saved. Please try again later.")
}
