//! Picks and points over the weeks, without a network. Everything is invented.

use analytify_core::{Date, Moment};
use analytify_members::{DAY, Problem, Secret};
use analytify_rounds::Rejection;
use analytify_song_league_server::{Board, House};
use analytify_storage::{Engine, MemoryEngine, contract::now as wait};
use serde_json::json;
use std::rc::Rc;

/// Sunday, 3 May 2026. The round began on Friday and counts until 29 May.
const NOW: i64 = 1_777_788_000_000;

struct Friends {
    engine: Rc<MemoryEngine>,
    house: House,
    /// Session, key and ID of Mira, who is the owner, and of Jon and Lena.
    people: Vec<(String, String, String)>,
}

const MIRA: usize = 0;
const JON: usize = 1;
const LENA: usize = 2;

impl Friends {
    fn new() -> Self {
        let engine = Rc::<MemoryEngine>::default();
        let house = House::new(engine.clone());
        let mut friends = Self {
            engine,
            house,
            people: Vec::new(),
        };
        for (n, name) in ["Mira", "Jon", "Lena"].into_iter().enumerate() {
            let chance = |kind: u8| [10 * n as u8 + kind; 32];
            let club = &friends.house.club;
            let link = match friends.people.first() {
                None => wait(club.first_link(chance(1), NOW)),
                Some(owner) => wait(club.invite(&owner.0, None, chance(1), NOW)),
            };
            let link = link.unwrap().text;
            let (session, id) = (Secret::new(chance(2)), Secret::new(chance(3)));
            let joined = club.join(&link, name, session, id, NOW);
            let session = wait(joined).unwrap().text;
            let key = wait(club.new_key(&session, chance(4), NOW)).unwrap().text;
            let id = wait(club.member(&session, NOW)).unwrap().id;
            friends.people.push((session, key, id));
        }
        friends
    }

    /// Someone hears songs one after the other, and the last one ends up on top.
    fn hear(&self, who: usize, songs: &[&str], at: i64) {
        let listens = songs.iter().enumerate().map(|(n, song)| {
            json!({
                "listened_at": at / 1000 + n as i64 * 300,
                "track_metadata": {
                    "artist_name": "Mira Vale", "track_name": song, "release_name": "Ufer",
                    "additional_info": { "music_service_name": "Deezer" },
                },
            })
        });
        let listens: Vec<_> = listens.collect();
        let body = json!({ "listen_type": "import", "payload": listens }).to_string();
        let answer = wait(
            self.house
                .receive(&self.people[who].1, &body, at + DAY, |_| 0),
        );
        assert_eq!(answer.0, 200);
    }

    fn board(&self, who: usize, now: i64) -> Board {
        let now = Moment::from_utc(now, 0);
        wait(self.house.league(&self.people[who].0, now)).unwrap()
    }

    fn pick(&self, who: usize, song: &str, now: i64) -> Result<bool, Problem> {
        let song = format!("mira vale/{song}");
        let now = Moment::from_utc(now, 0);
        wait(self.house.pick(&self.people[who].0, &song, now))
    }

    /// Everyone's points by name.
    fn points(&self, now: i64) -> Vec<(String, usize)> {
        let league = self.board(MIRA, now).league;
        let table = league.standings(Moment::from_utc(now, 0).date);
        let mut table: Vec<_> = table
            .into_iter()
            .map(|s| (s.member.name, s.total))
            .collect();
        table.sort();
        table
    }

    fn saved(&self) -> String {
        format!("{:?}", wait(self.engine.scan(String::new())).unwrap())
    }
}

fn row(jon: usize, lena: usize, mira: usize) -> Vec<(String, usize)> {
    [("Jon", jon), ("Lena", lena), ("Mira", mira)]
        .map(|(name, points)| (name.into(), points))
        .into()
}

/// Mira picks a song that Jon hears from the next day on.
fn with_a_pick() -> Friends {
    let friends = Friends::new();
    friends.hear(MIRA, &["Uferlicht"], NOW - DAY);
    friends.hear(JON, &["Nordwind"], NOW - 3 * DAY);
    assert_eq!(friends.pick(MIRA, "uferlicht", NOW), Ok(true));
    friends.hear(JON, &["Uferlicht"], NOW + DAY);
    friends
}

#[test]
fn a_pick_collects_points_from_what_the_others_hear() {
    let friends = with_a_pick();
    assert_eq!(friends.points(NOW), row(0, 0, 0));
    // Two songs, heard once each. The later one is on top and gives two points a day.
    assert_eq!(friends.points(NOW + DAY), row(0, 0, 2));
    assert_eq!(friends.points(NOW + 3 * DAY), row(0, 0, 6));

    let board = friends.board(JON, NOW + DAY);
    let pick = &board.league.picks[0];
    assert_eq!(pick.track.title, "Uferlicht");
    assert_eq!(pick.track.artist_names(), "Mira Vale");
    assert_eq!(pick.track.album.title, "Ufer");
    assert_eq!(pick.date, Date::new(2026, 5, 3));
    let name = |id| board.league.member(id).unwrap().name.clone();
    assert_eq!(name(pick.member), "Mira");
    assert_eq!(name(board.league.owner), "Mira");
    assert_eq!(board.league.me().unwrap().name, "Jon");
}

#[test]
fn others_only_learn_the_rank_of_a_picked_song() {
    let friends = with_a_pick();
    let board = friends.board(LENA, NOW + DAY);
    let songs = board.league.lists.values().flat_map(|l| l.ranks.keys());
    let songs: Vec<_> = songs.collect();
    assert!(!songs.is_empty());
    assert!(songs.iter().all(|song| *song == "mira vale/uferlicht"));
    let sizes = board.league.lists.values().map(|list| list.size);
    assert_eq!(sizes.max(), Some(2));
    assert!(board.songs.is_empty());
}

#[test]
fn one_song_a_week_and_only_one_that_the_others_do_not_know() {
    let friends = Friends::new();
    friends.hear(
        MIRA,
        &["Uferlicht", "Nordwind", "Kiesel", "Nordwind"],
        NOW - 3 * DAY,
    );
    friends.hear(JON, &["Nordwind"], NOW - 3 * DAY);
    let songs = friends.board(MIRA, NOW).songs;
    let songs: Vec<_> = songs
        .iter()
        .map(|(track, verdict)| (track.title.as_str(), *verdict))
        .collect();
    // The song heard last comes first.
    let known = Err(Rejection::TooHigh { rank: 1 });
    assert_eq!(
        songs,
        [
            ("Nordwind", known),
            ("Kiesel", Ok(())),
            ("Uferlicht", Ok(()))
        ]
    );
    assert_eq!(friends.pick(MIRA, "nordwind", NOW), Ok(false));
    assert_eq!(friends.pick(MIRA, "made up", NOW), Err(Problem::Unknown));
    assert_eq!(friends.pick(MIRA, "kiesel", NOW), Ok(true));
    assert_eq!(friends.pick(MIRA, "uferlicht", NOW + 4 * DAY), Ok(false));
    // Friday
    assert_eq!(friends.pick(MIRA, "uferlicht", NOW + 5 * DAY), Ok(true));
    assert_eq!(friends.board(JON, NOW + 5 * DAY).league.picks.len(), 2);
}

#[test]
fn nobody_without_a_session_sees_or_picks_anything() {
    let friends = with_a_pick();
    let now = Moment::from_utc(NOW, 0);
    let seen = wait(friends.house.league("made up", now));
    assert_eq!(seen.err(), Some(Problem::SignedOut));
    let picked = wait(friends.house.pick("made up", "mira vale/uferlicht", now));
    assert_eq!(picked, Err(Problem::SignedOut));
}

#[test]
fn points_stay_when_the_plays_behind_them_are_gone() {
    let friends = with_a_pick();
    // The last day is 29 May. A phone without a connection has two more days to deliver.
    let last = NOW + 26 * DAY;
    let end = friends.points(last);
    // On the last two days the song before is no longer in the four weeks, so one point less each.
    assert_eq!(end, row(0, 0, 2 * 24 + 2));
    for days in [1, 2, 3, 4, 200] {
        wait(friends.house.tidy(last + days * DAY)).unwrap();
        assert_eq!(friends.points(last + days * DAY), end, "{days}");
        let open = friends.board(MIRA, last + days * DAY).league.picks.len();
        assert_eq!(open, usize::from(days < 3), "{days}");
    }
    assert!(!friends.saved().contains("Uferlicht"));
}

#[test]
fn points_of_several_rounds_add_up() {
    let friends = with_a_pick();
    friends.hear(MIRA, &["Kiesel"], NOW + 5 * DAY);
    assert_eq!(friends.pick(MIRA, "kiesel", NOW + 6 * DAY), Ok(true));
    friends.hear(JON, &["Kiesel"], NOW + 7 * DAY);
    // One round is over and settled, the other one a week later.
    wait(friends.house.tidy(NOW + 29 * DAY)).unwrap();
    assert_eq!(friends.board(MIRA, NOW + 29 * DAY).league.picks.len(), 1);
    let before = friends.points(NOW + 40 * DAY);
    wait(friends.house.tidy(NOW + 40 * DAY)).unwrap();
    assert!(friends.board(MIRA, NOW + 40 * DAY).league.picks.is_empty());
    assert_eq!(friends.points(NOW + 40 * DAY), before);
    assert!(before[2].1 > 50, "{before:?}");
}

#[test]
fn whoever_leaves_takes_picks_along_but_no_settled_points_of_others() {
    let friends = with_a_pick();
    let settled = NOW + 29 * DAY;
    wait(friends.house.tidy(settled)).unwrap();
    friends.hear(JON, &["Laterne"], settled);
    assert_eq!(friends.pick(JON, "laterne", settled), Ok(true));
    let (session, _, id) = &friends.people[JON];
    wait(friends.house.remove(session, id, settled)).unwrap();
    assert!(!friends.saved().contains(id.as_str()));
    let league = friends.board(MIRA, settled).league;
    assert!(league.picks.is_empty());
    let points = friends.points(settled);
    assert_eq!(points, [("Lena".into(), 0), ("Mira".into(), 50)]);
}
