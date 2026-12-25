use crate::DayList;
use analytify_core::{Date, Period, Play, PlayLog, Service, SourceId, counted_songs};

/// Spotify allows no games with its data, no matter which way a play took to get here.
fn allows_games(service: Service) -> bool {
    match service {
        Service::Spotify => false,
        Service::YoutubeMusic
        | Service::AppleMusic
        | Service::Deezer
        | Service::Tidal
        | Service::AmazonMusic
        | Service::Soundcloud
        | Service::Qobuz
        | Service::Bandcamp => true,
    }
}

/// A play that does not name its service could be from Spotify, so it does not count.
fn counts(play: &Play) -> bool {
    play.source != SourceId::Spotify && play.service.is_some_and(allows_games)
}

/// What one member listened to, reduced to the plays that may give points.
#[derive(Clone, PartialEq, Debug)]
pub struct Listening {
    source: SourceId,
    log: PlayLog,
}

impl Listening {
    /// The log ends with the last time the recording answered.
    pub fn new(source: SourceId, mut log: PlayLog) -> Self {
        log.plays.retain(counts);
        Self { source, log }
    }

    /// The top songs of the four weeks that end with this day. `None` means that nothing is known,
    /// so this member does not count on that day. That is not the same as zero points.
    pub fn day_list(&self, day: Date) -> Option<DayList> {
        if day > self.log.updated.date || self.log.gap_days().any(|gap| gap == day) {
            return None;
        }
        let songs = counted_songs(&self.log, self.source, Period::FourWeeks, day).entries;
        let list = DayList::new(songs.iter().map(|song| song.id.as_str()));
        (list.size > 0).then_some(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score;
    use analytify_core::{Album, Art, Coverage, CoverageResult, Moment, PlayTime, Track};
    use std::rc::Rc;

    const YOUTUBE: Option<Service> = Some(Service::YoutubeMusic);

    fn today() -> Date {
        Date::new(2026, 5, 14)
    }

    fn heard(song: &str, back: i32, service: Option<Service>) -> Play {
        let track = Track {
            id: song.into(),
            title: song.into(),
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
            seconds: 200,
            explicit: false,
            url: None,
            isrc: None,
        };
        Play {
            source: SourceId::Sample,
            id: String::new(),
            track: Rc::new(track),
            at: Moment::new(today().plus(-back), 9, 0),
            time: PlayTime::Started,
            heard_ms: None,
            service,
        }
    }

    fn listening(plays: Vec<Play>, coverage: Vec<Coverage>) -> Listening {
        let updated = Moment::new(today(), 12, 0);
        Listening::new(SourceId::Sample, PlayLog::new(plays, coverage, updated))
    }

    /// The points one listener gives for a song today, picked yesterday by someone else.
    fn points(listening: &Listening, song: &str) -> Option<usize> {
        let list = listening.day_list(today());
        let result = score(song, today().plus(-1), 0, 2, today(), |_, _| list.as_ref());
        result.missing.is_empty().then(|| result.total())
    }

    #[test]
    fn plays_from_spotify_give_no_points() {
        let mixed = listening(
            vec![
                heard("song", 1, Some(Service::Spotify)),
                heard("song", 2, Some(Service::Spotify)),
                heard("other", 1, YOUTUBE),
            ],
            vec![],
        );
        assert_eq!(points(&mixed, "song"), Some(0));
        assert_eq!(points(&mixed, "other"), Some(1));
    }

    #[test]
    fn plays_without_a_known_service_give_no_points() {
        let mixed = listening(
            vec![heard("song", 1, None), heard("other", 1, YOUTUBE)],
            vec![],
        );
        assert_eq!(points(&mixed, "song"), Some(0));
        assert_eq!(points(&mixed, "other"), Some(1));
    }

    /// Whatever a play says about itself, the Spotify connection stays Spotify.
    #[test]
    fn plays_from_the_spotify_connection_give_no_points() {
        let mut one = heard("song", 1, YOUTUBE);
        one.source = SourceId::Spotify;
        let updated = Moment::new(today(), 12, 0);
        let listening = Listening::new(SourceId::Spotify, PlayLog::new(vec![one], vec![], updated));
        assert_eq!(listening.day_list(today()), None);
    }

    #[test]
    fn someone_without_counting_plays_is_missing_and_not_zero() {
        assert_eq!(points(&listening(vec![], vec![]), "song"), None);
        let only_spotify = listening(vec![heard("song", 1, Some(Service::Spotify))], vec![]);
        assert_eq!(points(&only_spotify, "song"), None);
        let too_old = listening(vec![heard("song", 28, YOUTUBE)], vec![]);
        assert_eq!(points(&too_old, "song"), None);
    }

    #[test]
    fn a_list_of_80_songs_gives_at_most_80_points() {
        let songs = |count: usize| {
            let mut plays: Vec<_> = (1..count)
                .map(|n| heard(&format!("other-{n}"), 3, YOUTUBE))
                .collect();
            plays.extend([heard("song", 1, YOUTUBE), heard("song", 2, YOUTUBE)]);
            listening(plays, vec![])
        };
        assert_eq!(points(&songs(80), "song"), Some(80));
        assert_eq!(points(&songs(130), "song"), Some(100));
    }

    #[test]
    fn a_day_without_a_recording_is_missing() {
        let at = |back: i32| Moment::new(today().plus(-back), 0, 0);
        let gap = Coverage {
            source: SourceId::Sample,
            start: at(3),
            end: at(2),
            result: CoverageResult::Gap,
        };
        let listening = listening(vec![heard("song", 5, YOUTUBE)], vec![gap]);
        assert!(listening.day_list(today().plus(-4)).is_some());
        assert_eq!(listening.day_list(today().plus(-3)), None);
        assert!(listening.day_list(today().plus(-2)).is_some());
        // Nobody knows yet what happens after the last answer.
        assert_eq!(listening.day_list(today().plus(1)), None);
    }
}
