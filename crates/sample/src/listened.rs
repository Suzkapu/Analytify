//! The league of the app without Spotify. Its lists are counted from invented plays by the same rule
//! that real plays will go through.

use crate::{
    SampleSource,
    catalogue::{noise, pick},
    online::{Lists, leagues_with, member_salt},
    source::ranked,
};
use analytify_core::{
    Coverage, CoverageResult, Date, Moment, Period, Play, PlayTime, SourceId, Track,
};
use analytify_league::{Heard, League, Listening, Service};
use std::rc::Rc;

/// The days that the league looks at, and four weeks before them.
const DAYS: i32 = 42 + 28;

/// Listens to few songs, so the list is short and gives fewer points.
const SHORT: usize = 2;
/// Recommends songs but gives no points.
const SPOTIFY_ONLY: usize = 3;
/// The recording stopped for two days, and some plays do not say where they come from.
const GAP: usize = 4;

fn service(member: usize, n: u32) -> Option<Service> {
    match member {
        SHORT => Some(Service::Deezer),
        SPOTIFY_ONLY => Some(Service::Spotify),
        GAP => (noise(n, 91) > 0.1).then_some(Service::YoutubeMusic),
        _ => Some(Service::YoutubeMusic),
    }
}

fn listening(sample: &SampleSource, member: usize) -> Listening {
    let at = |back: i32| Moment::new(sample.today.plus(-back), 0, 0);
    let gap = Coverage {
        source: SourceId::Sample,
        start: at(5),
        end: at(3),
        result: CoverageResult::Gap,
    };
    let salt = member_salt(member);
    let known = if member == SHORT { 9 } else { 42 };
    let mut heard = Vec::new();
    for back in 0..DAYS {
        let date = sample.today.plus(-back);
        if member == GAP && (gap.start.date..gap.end.date).contains(&date) {
            continue;
        }
        let songs = ranked(&sample.catalogue.tracks, Period::FourWeeks, -back, salt);
        for n in 0..8 + pick(back as u32, salt + 90, 10) as u32 {
            let seed = back as u32 * 100 + n;
            // Favourites come up more often.
            let place = noise(seed, salt + 92).powf(1.8) * f64::from(known);
            heard.push(Heard {
                play: play(&songs[place as usize], date, n),
                service: service(member, seed),
            });
        }
    }
    let coverage = if member == GAP { vec![gap] } else { Vec::new() };
    let now = Moment::new(sample.today, 12, 24);
    Listening::new(SourceId::Sample, heard, coverage, now)
}

/// Every day begins at seven with one song after the other.
fn play(track: &Rc<Track>, date: Date, n: u32) -> Play {
    let minute = n as u16 * 5;
    Play {
        source: SourceId::Sample,
        id: format!("{date:?}-{n}"),
        track: track.clone(),
        at: Moment::new(date, 7 + minute / 60, minute % 60),
        time: PlayTime::Started,
        heard_ms: None,
    }
}

/// The same people and rounds as in the sample of the first app, with lists counted from plays.
pub fn listened_leagues() -> (Vec<League>, Vec<Rc<Track>>) {
    let sample = SampleSource::default();
    let mut lists = Lists::new();
    for member in 0..5 {
        let listening = listening(&sample, member);
        for back in 0..=42 {
            let day = sample.today.plus(-back);
            lists.extend(listening.day_list(day).map(|list| ((member, day), list)));
        }
    }
    leagues_with(&sample, lists)
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_league::Pick;

    fn friday() -> (League, Date) {
        let (leagues, _) = listened_leagues();
        (leagues[0].clone(), SampleSource::default().today)
    }

    #[test]
    fn the_league_only_counts_who_does_not_listen_on_spotify() {
        let (league, today) = friday();
        let size = |member, day| league.lists.get(&(member, day)).map(|list| list.size);
        for back in 0..=42 {
            let day = today.plus(-back);
            assert_eq!(size(SPOTIFY_ONLY, day), None, "{back}");
            assert!(size(0, day).is_some_and(|size| size > 40), "{back}");
        }
        assert!(league.member(SPOTIFY_ONLY).is_some());
    }

    #[test]
    fn a_short_list_and_a_gap_can_be_tried() {
        let (league, today) = friday();
        let days: Vec<_> = (0..=42).map(|back| today.plus(-back)).collect();
        let sizes = |member| -> Vec<usize> {
            let list = |day: &Date| league.lists.get(&(member, *day));
            days.iter().filter_map(list).map(|l| l.size).collect()
        };
        let short = sizes(SHORT);
        assert!(short.iter().all(|s| (1..=30).contains(s)), "{short:?}");
        assert_eq!(sizes(GAP).len(), days.len() - 2);
    }

    #[test]
    fn there_are_picks_with_points_and_more_songs_to_pick() {
        let (league, today) = friday();
        assert!(league.my_pick(today).is_none());
        let picks = league.active_picks(today);
        assert!(picks.len() >= 12, "{}", picks.len());
        // Someone who gives no points may still recommend a song and get some.
        let points = |p: &Pick| league.score(p, today).total();
        let theirs = picks.iter().filter(|p| p.member == SPOTIFY_ONLY);
        assert!(theirs.map(points).sum::<usize>() > 0);
        for pick in &picks {
            let score = league.score(pick, today);
            assert!(score.entries.iter().all(|e| e.member != SPOTIFY_ONLY));
        }
        let tracks = SampleSource::default().catalogue.tracks;
        let allowed = tracks.iter().filter(|t| league.check(&t.id, today).is_ok());
        let allowed = allowed.count();
        assert!(allowed > 20, "{allowed}");
    }
}
