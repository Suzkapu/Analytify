use crate::{DayList, Rejection, Score, check, last_scoring_day, places, round_start, score};
use analytify_core::{Date, Track};
use std::{collections::HashMap, rc::Rc};

pub const LIMITS: std::ops::RangeInclusive<usize> = 2..=50;

#[derive(Clone, PartialEq, Debug)]
pub struct Member {
    /// Never reused, so that old picks keep pointing at the right person.
    pub id: usize,
    pub name: String,
    pub is_me: bool,
    /// Points from picks that are already over.
    pub earlier_points: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Pick {
    pub member: usize,
    pub track: Rc<Track>,
    pub date: Date,
}

impl Pick {
    pub fn last_day(&self) -> Date {
        last_scoring_day(round_start(self.date))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JoinProblem {
    Full,
    Closed,
    Expired,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Standing {
    pub place: usize,
    pub member: Member,
    pub total: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct League {
    pub id: String,
    pub name: String,
    pub zone: String,
    pub limit: usize,
    pub owner: usize,
    pub members: Vec<Member>,
    pub picks: Vec<Pick>,
    /// Saved four-week rankings by member and day.
    pub lists: Rc<HashMap<(usize, Date), DayList>>,
    pub closed: bool,
    /// Set while this is only an invitation: the last day it can be accepted.
    pub invited_until: Option<Date>,
}

impl League {
    pub fn me(&self) -> Option<&Member> {
        self.members.iter().find(|m| m.is_me)
    }

    pub fn member(&self, id: usize) -> Option<&Member> {
        self.members.iter().find(|m| m.id == id)
    }

    pub fn i_own_it(&self) -> bool {
        self.me().is_some_and(|m| m.id == self.owner)
    }

    fn list(&self, member: usize, day: Date) -> Option<&DayList> {
        self.lists.get(&(member, day))
    }

    /// Picks that still collect points, newest round first.
    pub fn active_picks(&self, today: Date) -> Vec<Pick> {
        let mut picks: Vec<_> = self
            .picks
            .iter()
            .filter(|p| p.last_day() >= today && self.member(p.member).is_some())
            .cloned()
            .collect();
        picks.sort_by_key(|p| std::cmp::Reverse(p.date));
        picks
    }

    pub fn my_pick(&self, today: Date) -> Option<&Pick> {
        let me = self.me()?.id;
        let round = round_start(today);
        self.picks
            .iter()
            .find(|p| p.member == me && round_start(p.date) == round)
    }

    /// Checks a song for me against the lists of everyone else at the start of this round.
    pub fn check(&self, song: &str, today: Date) -> Result<(), Rejection> {
        let round = round_start(today);
        let others: Vec<_> = self
            .members
            .iter()
            .filter(|m| !m.is_me)
            .map(|m| self.list(m.id, round))
            .collect();
        check(song, &others)
    }

    /// Stores my pick. A second one in the same week is ignored.
    pub fn pick(&mut self, track: Rc<Track>, today: Date) -> bool {
        let Some(me) = self.me().map(|m| m.id) else {
            return false;
        };
        let allowed =
            !self.closed && self.my_pick(today).is_none() && self.check(&track.id, today).is_ok();
        if allowed {
            self.picks.push(Pick {
                member: me,
                track,
                date: today,
            });
        }
        allowed
    }

    pub fn score(&self, pick: &Pick, today: Date) -> Score {
        // Only current members count. IDs may have gaps after someone left.
        let highest = self.members.iter().map(|m| m.id).max().unwrap_or(0);
        let mut result = score(
            &pick.track.id,
            pick.date,
            pick.member,
            highest + 1,
            today,
            |member, day| self.list(member, day),
        );
        result
            .missing
            .retain(|(_, member)| self.member(*member).is_some());
        result
    }

    pub fn standings(&self, today: Date) -> Vec<Standing> {
        let mut totals: Vec<_> = self
            .members
            .iter()
            .map(|member| {
                let picks = self.picks.iter().filter(|p| p.member == member.id);
                let current: usize = picks.map(|p| self.score(p, today).total()).sum();
                (member.earlier_points + current, member.clone())
            })
            .collect();
        totals.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
        let places = places(&totals.iter().map(|t| t.0).collect::<Vec<_>>());
        totals
            .into_iter()
            .zip(places)
            .map(|((total, member), place)| Standing {
                place,
                member,
                total,
            })
            .collect()
    }

    pub fn join_problem(&self, today: Date) -> Option<JoinProblem> {
        if self.closed {
            Some(JoinProblem::Closed)
        } else if self.invited_until.is_some_and(|day| day < today) {
            Some(JoinProblem::Expired)
        } else if self.members.len() >= self.limit {
            Some(JoinProblem::Full)
        } else {
            None
        }
    }

    pub fn join(&mut self, today: Date) -> bool {
        if self.join_problem(today).is_some() || self.me().is_some() {
            return false;
        }
        let known = self.members.iter().map(|m| m.id);
        let used = known.chain(self.picks.iter().map(|p| p.member)).max();
        let id = used.map_or(0, |id| id + 1);
        self.members.push(Member {
            id,
            name: String::new(),
            is_me: true,
            earlier_points: 0,
        });
        self.invited_until = None;
        true
    }

    /// The limit never drops below the people who are already in.
    pub fn set_limit(&mut self, limit: usize) {
        let limit = limit.clamp(*LIMITS.start(), *LIMITS.end());
        self.limit = limit.max(self.members.len());
    }

    /// The owner can't be removed without handing the league over first.
    pub fn remove(&mut self, member: usize) -> bool {
        if member == self.owner {
            return false;
        }
        self.members.retain(|m| m.id != member);
        true
    }

    pub fn hand_over(&mut self, member: usize) {
        if self.member(member).is_some() {
            self.owner = member;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{Album, Art};

    fn track(id: &str) -> Rc<Track> {
        Rc::new(Track {
            id: id.into(),
            title: id.into(),
            artists: Vec::new(),
            album: Rc::new(Album {
                id: String::new(),
                title: String::new(),
                artist: String::new(),
                released: None,
                total: None,
                art: Art::default(),
                url: None,
            }),
            seconds: 0,
            explicit: false,
            url: None,
            isrc: None,
        })
    }
    const THURSDAY: (i32, u32, u32) = (2026, 5, 14);
    fn today() -> Date {
        Date::new(THURSDAY.0, THURSDAY.1, THURSDAY.2)
    }
    fn league() -> League {
        let member = |id, name: &str| Member {
            id,
            name: name.into(),
            is_me: id == 0,
            earlier_points: 10 * id,
        };
        let days = (0..40).map(|back| today().plus(20 - back));
        let lists = days
            .flat_map(|day| [1, 2].map(|m| ((m, day), DayList::new(["known", "later"]))))
            .collect();
        League {
            id: "l".into(),
            name: "L".into(),
            zone: "Europe/Vienna".into(),
            limit: 3,
            owner: 0,
            members: vec![member(0, "me"), member(1, "Lena"), member(2, "Jonas")],
            picks: Vec::new(),
            lists: Rc::new(lists),
            closed: false,
            invited_until: None,
        }
    }

    #[test]
    fn one_pick_a_week_and_a_new_one_on_friday() {
        let mut league = league();
        assert!(!league.pick(track("known"), today()));
        assert!(league.pick(track("fresh"), today()));
        assert!(!league.pick(track("other"), today()));
        assert!(league.pick(track("other"), today().plus(1)));
        assert_eq!(league.active_picks(today()).len(), 2);
    }

    #[test]
    fn points_stay_in_the_table() {
        let mut league = league();
        let pick = |member, id: &str| Pick {
            member,
            track: track(id),
            date: today(),
        };
        league.picks = vec![pick(0, "known")];
        // Two others with first place out of two, one day after the pick.
        let table = league.standings(today().plus(1));
        let row = |i: usize| {
            (
                table[i].place,
                table[i].member.name.as_str(),
                table[i].total,
            )
        };
        assert_eq!(row(0), (1, "Jonas", 20));
        assert_eq!(row(2), (3, "me", 4));
    }

    #[test]
    fn full_closed_and_expired_invitations_say_why() {
        let mut league = league();
        assert_eq!(league.join_problem(today()), Some(JoinProblem::Full));
        league.set_limit(10);
        league.invited_until = Some(today().plus(-1));
        assert_eq!(league.join_problem(today()), Some(JoinProblem::Expired));
        league.closed = true;
        assert_eq!(league.join_problem(today()), Some(JoinProblem::Closed));
    }

    #[test]
    fn the_limit_and_the_owner_are_protected() {
        let mut league = league();
        league.set_limit(1);
        assert_eq!(league.limit, 3);
        assert!(!league.remove(0));
        league.hand_over(1);
        assert!(league.remove(0));
        assert_eq!(league.members.len(), 2);
    }
}
