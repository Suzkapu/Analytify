//! Turns the answer of the server into the league that the screens and the rules know.

use crate::server::{self, Fault, Said, Song};
use analytify_core::{Album, Art, ArtistRef, Date, Track};
use analytify_league::{Candidate, DayList, League, Member, Pick, Rejection};
use std::{collections::HashMap, rc::Rc};

/// The league as I see it today.
#[derive(Clone, PartialEq, Debug)]
pub struct Board {
    pub league: League,
    pub today: Date,
    /// What I heard, and whether I can pick it now.
    pub songs: Vec<Candidate>,
}

pub async fn load() -> Result<Board, Fault> {
    read(server::league().await?).ok_or(Fault::TryLater)
}

fn track(song: Song) -> Rc<Track> {
    let artists = song.artists.into_iter();
    let artists = artists.map(|artist| ArtistRef {
        id: artist.id,
        name: artist.name,
    });
    let cover = if song.album.is_empty() {
        &song.title
    } else {
        &song.album
    };
    let album = Album {
        id: String::new(),
        art: Art::from_text(cover),
        title: song.album,
        artist: String::new(),
        released: None,
        total: None,
        url: None,
    };
    Rc::new(Track {
        id: song.id,
        title: song.title,
        artists: artists.collect(),
        album: Rc::new(album),
        seconds: 0,
        explicit: false,
        url: None,
        isrc: None,
    })
}

fn rejection(problem: server::Reason) -> Rejection {
    match problem {
        server::Reason::TooHigh { rank } => Rejection::TooHigh { rank },
        server::Reason::TooKnown {
            missing_from,
            needed,
        } => Rejection::TooKnown {
            missing_from,
            needed,
        },
        server::Reason::Unproven { without_ranking } => Rejection::Unproven { without_ranking },
    }
}

/// `None` if a day does not exist.
fn read(said: server::League) -> Option<Board> {
    let owner = said.members.iter().position(|member| member.owner);
    let members = said
        .members
        .into_iter()
        .enumerate()
        .map(|(id, seat)| Member {
            id,
            name: seat.name,
            is_me: seat.me,
            earlier_points: seat.points,
        });
    let members: Vec<_> = members.collect();
    let picks = said.picks.into_iter().map(|pick| {
        Some(Pick {
            member: pick.member,
            date: Date::parse(&pick.date)?,
            track: track(pick.song),
        })
    });
    let lists = said.lists.into_iter().map(|list| {
        let day = Date::parse(&list.date)?;
        let ranks = DayList {
            size: list.size,
            ranks: list.ranks,
        };
        Some(((list.member, day), ranks))
    });
    let lists: Option<HashMap<_, _>> = lists.collect();
    let songs = said
        .songs
        .into_iter()
        .map(|Said { song, problem }| Candidate {
            track: track(song),
            verdict: problem.map_or(Ok(()), |problem| Err(rejection(problem))),
        });
    Some(Board {
        today: Date::parse(&said.today)?,
        songs: songs.collect(),
        league: League {
            id: "league".into(),
            name: said.name,
            zone: said.zone,
            limit: members.len(),
            owner: owner.unwrap_or_default(),
            members,
            picks: picks.collect::<Option<_>>()?,
            lists: Rc::new(lists?),
            closed: false,
            invited_until: None,
        },
    })
}
