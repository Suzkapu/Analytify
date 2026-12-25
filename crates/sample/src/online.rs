//! People, shares, a league and service jobs. Later all of this comes from the server.

use crate::{SampleSource, catalogue::noise, source::ranked};
use analytify_compare::{Member as Guest, MemberState};
use analytify_core::{Date, Moment, Period, Track};
use analytify_league::{
    DayList, League, Member, Pick, check, last_scoring_day, round_start, score,
};
use analytify_settings::{Job, JobState, Report};
use analytify_social::{Direction, Item, Person, Share, Social, Status};
use analytify_ui::Language;
use std::{collections::HashMap, rc::Rc};

fn person(name: &str) -> Person {
    Person {
        id: name.to_lowercase(),
        name: name.into(),
    }
}

/// Two people for a shared comparison. They like about half of the catalogue each.
pub fn guests() -> Vec<Guest> {
    let sample = SampleSource::default();
    let guest = |name: &str, salt: u32| Guest {
        name: name.into(),
        state: MemberState::Choosing,
        songs: (0..)
            .zip(&sample.catalogue.tracks)
            .filter(|(i, _)| noise(*i, salt) > 0.45)
            .map(|(_, track)| track.clone())
            .collect(),
    };
    vec![guest("Lena", 301), guest("Jonas", 302)]
}

pub fn social() -> Social {
    let sample = SampleSource::default();
    let today = sample.today;
    let share = |id, name: &str, item, direction, status, until| Share {
        id,
        person: person(name),
        item,
        direction,
        status,
        until,
        ranking: Vec::new(),
    };
    let night = Item::Playlist {
        id: "night".into(),
        name: "Night Drive".into(),
    };
    let roadtrip = Item::Playlist {
        id: "shared-lena".into(),
        name: "Lenas Roadtrip".into(),
    };
    let mut from_jonas = share(
        4,
        "Jonas",
        Item::Stats(Period::FourWeeks),
        Direction::Theirs,
        Status::Active,
        Some(today.plus(47)),
    );
    from_jonas.ranking = ranked(
        &sample.catalogue.tracks,
        Period::FourWeeks,
        0,
        member_salt(2),
    );
    from_jonas.ranking.truncate(20);
    Social {
        friends: ["Aylin", "Jonas", "Lena", "Teo"].map(person).to_vec(),
        incoming: vec![person("Mika")],
        sent: vec![person("Frida")],
        blocked: Vec::new(),
        shares: vec![
            share(
                1,
                "Aylin",
                Item::Stats(Period::SixMonths),
                Direction::Mine,
                Status::Requested,
                None,
            ),
            share(2, "Lena", roadtrip, Direction::Theirs, Status::Active, None),
            share(3, "Teo", night, Direction::Mine, Status::Offered, None),
            from_jonas,
            share(
                5,
                "Lena",
                Item::Stats(Period::FourWeeks),
                Direction::Mine,
                Status::Active,
                None,
            ),
        ],
    }
}

pub(crate) fn member_salt(member: usize) -> u32 {
    400 + member as u32 * 60
}

pub(crate) type Lists = HashMap<(usize, Date), DayList>;

/// Daily rankings of five people, long enough for every pick that still counts.
fn lists(sample: &SampleSource) -> Lists {
    let mut lists = HashMap::new();
    for member in 0..5 {
        for back in 0..=42 {
            let day = sample.today.plus(-back);
            // Two days are missing for one person, so that the table has something to explain.
            if member == 3 && [4, 5].contains(&back) {
                continue;
            }
            let songs = if member == 0 {
                sample.songs(Period::FourWeeks, day)
            } else {
                let tracks = &sample.catalogue.tracks;
                ranked(tracks, Period::FourWeeks, -back, member_salt(member))
            };
            let size = if member == 2 { 50 } else { 100 };
            let list = DayList::new(songs.iter().take(size).map(|t| t.id.as_str()));
            lists.insert((member, day), list);
        }
    }
    lists
}

/// Picks for the running rounds. They follow the same rules as everyone else's.
fn picks(sample: &SampleSource, lists: &Lists, members: &[Member]) -> Vec<Pick> {
    let mut picks: Vec<Pick> = Vec::new();
    let this_week = round_start(sample.today);
    let weeks = (0..4).map(|week| this_week.plus(-7 * week));
    for (week, round) in weeks.enumerate() {
        for member in members {
            // My pick for this week is still open, and two people skipped a week.
            if (week == 0 && member.is_me) || matches!((week, member.id), (1, 4) | (2, 3)) {
                continue;
            }
            let others: Vec<_> = members
                .iter()
                .filter(|m| m.id != member.id)
                .map(|m| lists.get(&(m.id, round)))
                .collect();
            let date = round.plus((member.id as i32 * 2 + week as i32) % 5);
            let points = |track: &Track| {
                let list = |m, day| lists.get(&(m, day));
                score(&track.id, date, member.id, 5, sample.today, list).total()
            };
            let start = (week * 47 + member.id * 61) % sample.catalogue.tracks.len();
            let songs = sample.catalogue.tracks.iter().cycle().skip(start);
            let found = songs
                .take(sample.catalogue.tracks.len())
                .filter(|t| picks.iter().all(|p| p.track.id != t.id))
                .filter(|t| check(&t.id, &others).is_ok())
                .take(8)
                .max_by_key(|t| points(t));
            if let Some(track) = found {
                picks.push(Pick {
                    member: member.id,
                    track: track.clone(),
                    date,
                });
            }
        }
    }
    debug_assert!(
        picks
            .iter()
            .all(|p| last_scoring_day(round_start(p.date)) >= sample.today)
    );
    picks
}

/// One league to play in, one invitation, and the songs that can be found for a pick.
pub fn leagues() -> (Vec<League>, Vec<Rc<Track>>) {
    let sample = SampleSource::default();
    let lists = lists(&sample);
    leagues_with(&sample, lists)
}

pub(crate) fn leagues_with(sample: &SampleSource, lists: Lists) -> (Vec<League>, Vec<Rc<Track>>) {
    let lists = Rc::new(lists);
    let member = |(id, (name, earlier_points)): (usize, (&str, usize))| Member {
        id,
        name: name.into(),
        is_me: id == 0,
        earlier_points,
    };
    let everyone = [
        ("", 812),
        ("Lena", 1040),
        ("Jonas", 655),
        ("Aylin", 930),
        ("Teo", 410),
    ];
    let members: Vec<_> = everyone.into_iter().enumerate().map(member).collect();
    let picks = picks(sample, &lists, &members);
    let friday = League {
        id: "friday".into(),
        name: "Freitagsrunde".into(),
        zone: "Europe/Vienna".into(),
        limit: 8,
        owner: 0,
        members,
        picks,
        lists,
        closed: false,
        invited_until: None,
    };
    let office = League {
        id: "office".into(),
        name: "Bürofunk".into(),
        zone: "Europe/Vienna".into(),
        limit: 12,
        owner: 1,
        members: (1..)
            .zip([("Mika", 0), ("Frida", 0), ("Teo", 0)])
            .map(member)
            .collect(),
        picks: Vec::new(),
        lists: Rc::default(),
        closed: false,
        invited_until: Some(sample.today.plus(6)),
    };
    (vec![friday, office], sample.catalogue.tracks.clone())
}

pub fn jobs(l: Language) -> Vec<Job> {
    let today = SampleSource::default().today;
    let job = |name: &str, state, back: i32, hour| Job {
        name: name.into(),
        state,
        last_success: Moment::new(today.plus(-back), hour, 0),
    };
    vec![
        job(
            l.t("Tägliche Rankings", "Daily rankings"),
            JobState::Done,
            0,
            4,
        ),
        job(
            l.t("Wertung der Song League", "Song League scoring"),
            JobState::Failed,
            1,
            5,
        ),
        job(
            l.t("Erfassung für ein Konto", "Collection for one account"),
            JobState::Stopped,
            3,
            4,
        ),
    ]
}

pub fn reports(l: Language) -> Vec<Report> {
    vec![Report {
        about: "Konto 4711".into(),
        text: l
            .t(
                "Schickt immer wieder Anfragen, obwohl ich ablehne.",
                "Keeps sending requests although I decline.",
            )
            .into(),
        decision: None,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_picks_follow_the_rules() {
        let (leagues, _) = leagues();
        let today = SampleSource::default().today;
        let league = &leagues[0];
        assert!(league.my_pick(today).is_none());
        assert_eq!(league.active_picks(today).len(), 17);
        let points: Vec<_> = league
            .active_picks(today)
            .iter()
            .map(|p| league.score(p, today).total())
            .collect();
        assert!(points.iter().any(|p| *p > 0), "{points:?}");
        let table = league.standings(today);
        assert!(table.is_sorted_by_key(|s| s.place));
        // Some song can still be picked, otherwise the form would be a dead end.
        let sample = SampleSource::default();
        let tracks = &sample.catalogue.tracks;
        let allowed = tracks.iter().filter(|t| league.check(&t.id, today).is_ok());
        assert!(allowed.count() > 20);
    }

    #[test]
    fn someone_waits_for_an_answer() {
        assert_eq!(social().open_decisions(), 1);
        assert!(
            leagues().0[1]
                .join_problem(SampleSource::default().today)
                .is_none()
        );
    }
}
