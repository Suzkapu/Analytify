use crate::picks::Picks;
use analytify_core::{
    Account, Moment, Play, PlayLog, Retention, Service, SourceId, StorageRules, Track,
};
use analytify_members::{Club, DAY, Member, Problem};
use analytify_rounds::{LIMITS, League, Listening, Member as Seat, Pick, Rejection, round_start};
use analytify_scrobbler::{answer, read};
use analytify_storage::{Engine, Held, Library, Origin, StoreError, inspect};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Duration,
};

/// A pick counts for up to four rounds, and each day looks back four weeks. After that nobody
/// needs a play any more.
const KEEP: Duration = Duration::from_millis(100 * DAY as u64);

/// How long after its last day a round still waits for plays from phones without a connection.
const LATE: i32 = 2;

/// The league as one member sees it.
pub struct Board {
    /// Its lists only contain the songs that someone picked.
    pub league: League,
    /// What this member heard, latest first, and whether it can be picked now.
    pub songs: Vec<(Rc<Track>, Result<(), Rejection>)>,
}

/// Everything the server keeps, and what it does with it.
pub struct House {
    pub club: Club,
    picks: Picks,
    engine: Rc<dyn Engine>,
}

impl House {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self {
            club: Club::new(engine.clone()),
            picks: Picks::new(engine.clone()),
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
        let log = self.heard(&member.id, Moment::from_utc(now, 0)).await?;
        Ok((member, log.plays))
    }

    async fn heard(&self, member: &str, now: Moment) -> Result<PlayLog, StoreError> {
        self.library(member).await?.plays(now).await
    }

    /// The league with the whole lists of everyone. Members have their place in `everyone` as ID.
    async fn whole_league(
        &self,
        everyone: &[Member],
        me: Option<&str>,
        now: Moment,
    ) -> Result<League, Problem> {
        let picks = self.picks.open(everyone).await?;
        let days = picks.iter().map(|pick| pick.date.plus(1));
        let first = days.chain([round_start(now.date)]).min();
        let first = first.unwrap_or(now.date);
        let mut lists = HashMap::new();
        for (number, member) in everyone.iter().enumerate() {
            let log = self.heard(&member.id, now).await?;
            let listening = Listening::new(SourceId::Scrobbler, log);
            for day in (0..=now.date.days_since(first)).map(|days| first.plus(days)) {
                let list = listening.day_list(day);
                lists.extend(list.map(|list| ((number, day), list)));
            }
        }
        let points = self.picks.points().await?;
        let members = everyone.iter().enumerate().map(|(id, member)| Seat {
            id,
            name: member.name.clone(),
            is_me: me == Some(&member.id),
            earlier_points: points.get(&member.id).copied().unwrap_or_default(),
        });
        Ok(League {
            id: "league".into(),
            name: "Song League".into(),
            zone: zone(now.offset_minutes),
            limit: *LIMITS.end(),
            owner: everyone.iter().position(|m| m.owner).unwrap_or_default(),
            members: members.collect(),
            picks,
            lists: Rc::new(lists),
            closed: false,
            invited_until: None,
        })
    }

    /// The league for the member behind a session, and the songs they could pick.
    pub async fn league(&self, session: &str, now: Moment) -> Result<Board, Problem> {
        let me = self.club.member(session, now.utc_ms).await?;
        let everyone = self.club.everyone().await?;
        let mut league = self.whole_league(&everyone, Some(&me.id), now).await?;
        let mut seen = HashSet::new();
        let plays = self.heard(&me.id, now).await?.plays.into_iter();
        let songs = plays
            .map(|play| play.track)
            .filter(|track| seen.insert(track.id.clone()))
            .map(|track| {
                let verdict = league.check(&track.id, now.date);
                (track, verdict)
            })
            .collect();
        // What else someone listens to is nobody's business.
        let picked: HashSet<_> = league.picks.iter().map(|p| p.track.id.clone()).collect();
        for list in Rc::make_mut(&mut league.lists).values_mut() {
            list.ranks.retain(|song, _| picked.contains(song));
        }
        Ok(Board { league, songs })
    }

    /// Picks a song that this member has heard. `false` if the rules do not allow it now.
    pub async fn pick(&self, session: &str, song: &str, now: Moment) -> Result<bool, Problem> {
        let me = self.club.member(session, now.utc_ms).await?;
        let heard = self.heard(&me.id, now).await?.plays.into_iter();
        let track = heard.map(|play| play.track).find(|track| track.id == song);
        let track = track.ok_or(Problem::Unknown)?;
        let everyone = self.club.everyone().await?;
        let mut league = self.whole_league(&everyone, Some(&me.id), now).await?;
        let allowed = league.pick(track.clone(), now.date);
        if allowed {
            self.picks.add(&me.id, &track, now.date).await?;
        }
        Ok(allowed)
    }

    /// Writes down the points of rounds that are over, because their plays will be deleted.
    async fn settle(&self, now: Moment) -> Result<(), Problem> {
        let everyone = self.club.everyone().await?;
        let league = self.whole_league(&everyone, None, now).await?;
        let over = |pick: &&Pick| pick.last_day().plus(LATE) < now.date;
        for pick in league.picks.iter().filter(over) {
            let points = league.score(pick, now.date).total();
            let member = &everyone[pick.member].id;
            self.picks.settle(member, pick.date, points).await?;
        }
        Ok(())
    }

    /// Deletes a member with everything they listened to.
    pub async fn remove(&self, session: &str, id: &str, now: i64) -> Result<(), Problem> {
        self.club.may_remove(session, id, now).await?;
        self.library(id).await?.clear().await?;
        self.picks.remove(id).await?;
        self.club.remove(id).await
    }

    /// Reads everything once, to find out whether a copy of the data could take its place.
    pub async fn check(&self) -> Result<Held, Problem> {
        let everyone = self.club.everyone().await?;
        self.picks.open(&everyone).await?;
        self.picks.points().await?;
        Ok(inspect(&*self.engine).await?)
    }

    /// Deletes what nobody needs any more.
    pub async fn tidy(&self, now: i64) -> Result<(), Problem> {
        let now = Moment::from_utc(now, 0);
        self.club.tidy(now.utc_ms).await?;
        self.settle(now).await?;
        for member in self.club.everyone().await? {
            let library = self.library(&member.id).await?;
            library.forget_expired(now).await?;
        }
        Ok(())
    }
}

/// Names the time on the clock of the server, such as `UTC+2` or `UTC+5:30`.
fn zone(offset: i16) -> String {
    let sign = if offset.is_negative() { '-' } else { '+' };
    let (hours, minutes) = (offset.abs() / 60, offset.abs() % 60);
    match (hours, minutes) {
        (0, 0) => "UTC".into(),
        (_, 0) => format!("UTC{sign}{hours}"),
        _ => format!("UTC{sign}{hours}:{minutes:02}"),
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

#[cfg(test)]
mod tests {
    use super::zone;

    #[test]
    fn a_zone_says_how_far_its_clock_is_ahead() {
        let names = [0, 120, -300, 330, -30].map(zone);
        assert_eq!(names, ["UTC", "UTC+2", "UTC-5", "UTC+5:30", "UTC-0:30"]);
    }
}
