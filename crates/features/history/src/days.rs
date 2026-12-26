use analytify_core::{Date, Play, PlayLog, matches};

/// One day in the list. A gap is a day without a recording, not a day without music.
#[derive(Clone, PartialEq, Debug)]
pub struct Day {
    pub date: Date,
    pub plays: Vec<Play>,
    pub gap: bool,
}

/// Groups matching plays by day, newest first.
///
/// Gaps only show up without a search, because a search asks for songs and not for days.
pub fn days(log: &PlayLog, query: &str, only: Option<Date>) -> Vec<Day> {
    let mut out: Vec<Day> = Vec::new();
    let wanted = |date: Date| only.is_none_or(|only| only == date);
    for play in log.plays.iter().filter(|p| wanted(p.at.date)) {
        let track = &play.track;
        if !matches(query, &[&track.title, &track.artist_names()]) {
            continue;
        }
        match out.last_mut() {
            Some(day) if day.date == play.at.date => day.plays.push(play.clone()),
            _ => out.push(Day {
                date: play.at.date,
                plays: vec![play.clone()],
                gap: false,
            }),
        }
    }
    if query.trim().is_empty() {
        out.extend(log.gap_days().filter(|d| wanted(*d)).map(|date| Day {
            date,
            plays: Vec::new(),
            gap: true,
        }));
        out.sort_by_key(|day| std::cmp::Reverse(day.date));
    }
    out
}

/// Days with something to show, a play or a gap. Oldest first.
pub(crate) fn recorded_days(log: &PlayLog) -> Vec<Date> {
    let mut days: Vec<_> = log
        .plays
        .iter()
        .map(|p| p.at.date)
        .chain(log.gap_days())
        .collect();
    days.sort_unstable();
    days.dedup();
    days
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{
        Album, Art, ArtistRef, Coverage, CoverageResult, Moment, PlayTime, SourceId, Track,
    };
    use std::rc::Rc;

    fn play(id: &str, title: &str, day: u32, hour: u16) -> Play {
        Play {
            source: SourceId::Sample,
            id: id.into(),
            at: Moment::new(Date::new(2026, 5, day), hour, 0),
            track: Rc::new(Track {
                id: title.into(),
                title: title.into(),
                artists: vec![ArtistRef {
                    id: "a".into(),
                    name: "Mira Vale".into(),
                }],
                album: Rc::new(Album {
                    id: "b".into(),
                    title: "Album".into(),
                    artist: "Mira Vale".into(),
                    released: None,
                    total: None,
                    art: Art::default(),
                    url: None,
                }),
                seconds: 200,
                explicit: false,
                url: None,
                isrc: None,
            }),
            time: PlayTime::Unknown,
            heard_ms: None,
            service: None,
        }
    }
    fn log() -> PlayLog {
        PlayLog {
            plays: vec![
                play("4", "Uferlicht", 14, 9),
                play("3", "Uferlicht", 14, 8),
                play("2", "Kein Netz", 14, 7),
                play("1", "Uferlicht", 11, 22),
            ],
            coverage: vec![Coverage {
                source: SourceId::Sample,
                start: Moment::new(Date::new(2026, 5, 12), 0, 0),
                end: Moment::new(Date::new(2026, 5, 13), 0, 0),
                result: CoverageResult::Gap,
            }],
            updated: Moment::new(Date::new(2026, 5, 14), 10, 0),
        }
    }

    #[test]
    fn a_day_can_be_picked_if_it_has_plays_or_a_gap() {
        let days = recorded_days(&log());
        let days: Vec<_> = days.iter().map(|date| date.day()).collect();
        assert_eq!(days, [11, 12, 14]);
    }

    #[test]
    fn repeated_plays_stay_separate() {
        let result = days(&log(), "uferlicht", None);
        let counts: Vec<_> = result
            .iter()
            .map(|d| (d.date.day(), d.plays.len()))
            .collect();
        assert_eq!(counts, [(14, 2), (11, 1)]);
    }

    #[test]
    fn a_retry_after_travel_keeps_the_first_id_and_separates_sources() {
        let first = play("first", "Uferlicht", 14, 9);
        let mut retry = first.clone();
        retry.id = "retry".into();
        retry.at = Moment::from_utc(first.at.utc_ms, -600);
        let mut other = first.clone();
        other.id = "other".into();
        other.source = SourceId::Spotify;
        let log = PlayLog::new(vec![first, retry, other], vec![], log().updated);
        let ids: Vec<_> = log.plays.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["first", "other"]);
    }

    #[test]
    fn a_gap_is_shown_between_the_recorded_days() {
        let result = days(&log(), "", None);
        let order: Vec<_> = result.iter().map(|d| (d.date.day(), d.gap)).collect();
        assert_eq!(order, [(14, false), (12, true), (11, false)]);
    }

    #[test]
    fn a_gap_of_a_few_hours_does_not_hide_plays_or_mark_the_whole_day_missing() {
        let mut log = log();
        let date = Date::new(2026, 5, 14);
        log.coverage[0].start = Moment::new(date, 1, 0);
        log.coverage[0].end = Moment::new(date, 4, 0);
        let shown = days(&log, "", Some(date));
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].plays.len(), 3);
        assert!(!shown[0].gap);
    }

    #[test]
    fn one_day_shows_only_that_day() {
        let result = days(&log(), "", Some(Date::new(2026, 5, 12)));
        assert_eq!(result.len(), 1);
        assert!(result[0].gap);
        assert!(days(&log(), "", Some(Date::new(2026, 5, 13))).is_empty());
    }
}
