use crate::{Date, Moment, SourceId};
use std::rc::Rc;

/// A picture from the source, or a stable number to draw a placeholder from.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Art {
    pub image: Option<String>,
    pub seed: u32,
}

impl Art {
    /// The same text always gives the same placeholder.
    pub fn from_text(text: &str) -> Self {
        let seed = text.bytes().fold(2_166_136_261_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
        });
        Self { image: None, seed }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct ArtistRef {
    pub id: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Artist {
    pub id: String,
    pub name: String,
    /// `None` means the source did not answer. An empty list means it confirmed that there are none.
    pub genres: Option<Vec<String>>,
    pub art: Art,
    /// The matching page at the provider. Only set for verified links.
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub released: Option<Date>,
    pub total: Option<u32>,
    pub art: Art,
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Track {
    pub id: String,
    pub title: String,
    /// The main artist comes first. Everyone after that is a guest.
    pub artists: Vec<ArtistRef>,
    pub album: Rc<Album>,
    pub seconds: u32,
    pub explicit: bool,
    pub url: Option<String>,
    /// Names the recording at every source, written as `isrc` returns it.
    pub isrc: Option<String>,
}

/// The code of a recording in the one way it is saved. Some write it with dashes or in lower case.
pub fn isrc(text: &str) -> Option<String> {
    let code: String = text
        .chars()
        .filter(|c| !matches!(c, '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let bytes = code.as_bytes();
    let fits = bytes.len() == 12
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..5].iter().all(u8::is_ascii_alphanumeric)
        && bytes[5..].iter().all(u8::is_ascii_digit);
    fits.then_some(code)
}

impl Track {
    pub fn artist_names(&self) -> String {
        let names: Vec<_> = self.artists.iter().map(|a| a.name.as_str()).collect();
        names.join(", ")
    }
}

/// Starts the ID of a song that the source did not identify. It is only good for showing it.
pub const UNVERIFIED: &str = "unverified-";

/// Whether the ID means the same song the next time the source answers.
pub fn is_verified(id: &str) -> bool {
    !id.is_empty() && !id.starts_with(UNVERIFIED)
}

/// What the time of a play means.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum PlayTime {
    /// The source does not say it.
    #[default]
    Unknown,
    Started,
    Ended,
}

/// The music service a song was played with. A scrobbler listens to many of them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Service {
    Spotify,
    YoutubeMusic,
    AppleMusic,
    Deezer,
    Tidal,
    AmazonMusic,
    Soundcloud,
    Qobuz,
    Bandcamp,
}

impl Service {
    /// Spotify allows no games with its data, no matter which way a play took to get here.
    pub fn allows_games(self) -> bool {
        match self {
            Self::Spotify => false,
            Self::YoutubeMusic
            | Self::AppleMusic
            | Self::Deezer
            | Self::Tidal
            | Self::AmazonMusic
            | Self::Soundcloud
            | Self::Qobuz
            | Self::Bandcamp => true,
        }
    }
}

/// One recorded play. Two plays of the same song are two entries.
#[derive(Clone, PartialEq, Debug)]
pub struct Play {
    pub source: SourceId,
    /// Local occurrence ID. A retry can carry a different ID.
    pub id: String,
    pub track: Rc<Track>,
    pub at: Moment,
    pub time: PlayTime,
    /// How long the song was heard, if the source knows it.
    pub heard_ms: Option<u32>,
    /// `None` if the source does not say it or names something unknown.
    pub service: Option<Service>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoverageResult {
    Recorded,
    Gap,
}

/// Half-open interval [start, end). Outside known intervals the coverage is unknown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Coverage {
    pub source: SourceId,
    pub start: Moment,
    pub end: Moment,
    pub result: CoverageResult,
}

/// One profile's recorded plays, newest first.
#[derive(Clone, PartialEq, Debug)]
pub struct PlayLog {
    pub plays: Vec<Play>,
    pub coverage: Vec<Coverage>,
    pub updated: Moment,
}

impl PlayLog {
    pub fn new(mut plays: Vec<Play>, coverage: Vec<Coverage>, updated: Moment) -> Self {
        // Keep the first local ID on redelivery, even if the device has changed time zone.
        let mut seen = std::collections::HashSet::new();
        plays.retain(|p| seen.insert((p.source, p.track.id.clone(), p.at.utc_ms, p.time)));
        plays.sort_by_key(|p| std::cmp::Reverse(p.at.utc_ms));
        Self {
            plays,
            coverage,
            updated,
        }
    }

    pub fn since(&self) -> Option<Date> {
        self.coverage
            .iter()
            .filter(|range| range.result == CoverageResult::Recorded)
            .map(|range| range.start.date)
            .chain(self.plays.last().map(|p| p.at.date))
            .min()
    }

    /// The history screen only labels a day as missing if the entire day is a gap.
    pub fn gap_days(&self) -> impl Iterator<Item = Date> + '_ {
        self.coverage
            .iter()
            .filter(|range| range.result == CoverageResult::Gap)
            .flat_map(|range| {
                let first = range.start.date.plus(i32::from(
                    range.start.minute != 0 || range.start.utc_ms.rem_euclid(60_000) != 0,
                ));
                (0..range.end.date.days_since(first)).map(move |d| first.plus(d))
            })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Owner {
    Me,
    /// Saved from someone else's public list.
    Other(String),
    /// Privately shared with me.
    SharedBy(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub owner: Owner,
    /// `None` when the source does not say.
    pub count: Option<u32>,
    pub favourites: bool,
    /// Stays the same as long as the songs do. `None` if the source has nothing like that.
    pub mark: Option<String>,
    pub art: Art,
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlaylistSong {
    pub track: Rc<Track>,
    pub added: Option<Date>,
}

/// Case-insensitive search over several fields. Every word has to appear somewhere.
pub fn matches(query: &str, fields: &[&str]) -> bool {
    let haystack = fields.join("\n").to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| haystack.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_id_is_verified() {
        assert!(is_verified("t1"));
        assert!(!is_verified(""));
        assert!(!is_verified("unverified-Demo"));
    }

    fn range(start: Moment, end: Moment, result: CoverageResult) -> Coverage {
        Coverage {
            source: SourceId::Sample,
            start,
            end,
            result,
        }
    }

    fn gaps(start: Moment, end: Moment) -> Vec<Date> {
        let now = Moment::new(Date::new(2026, 5, 20), 0, 0);
        let gap = range(start, end, CoverageResult::Gap);
        let recorded = range(end, now, CoverageResult::Recorded);
        PlayLog::new(vec![], vec![gap, recorded], now)
            .gap_days()
            .collect()
    }

    #[test]
    fn only_whole_days_count_as_missing() {
        let day = |day| Date::new(2026, 5, day);
        let at = |d, hour, minute| Moment::new(day(d), hour, minute);
        assert_eq!(gaps(at(3, 0, 0), at(5, 0, 0)), [day(3), day(4)]);
        assert_eq!(gaps(at(3, 0, 1), at(5, 23, 0)), [day(4)]);
        let half_a_minute = Moment::from_utc(at(3, 0, 0).utc_ms + 30_000, 0);
        assert_eq!(gaps(half_a_minute, at(5, 0, 0)), [day(4)]);
        assert_eq!(gaps(at(3, 8, 0), at(3, 9, 0)), []);
    }

    #[test]
    fn a_history_begins_with_the_first_recorded_time() {
        let at = |day| Moment::new(Date::new(2026, 5, day), 0, 0);
        let coverage = vec![
            range(at(1), at(3), CoverageResult::Gap),
            range(at(3), at(5), CoverageResult::Recorded),
        ];
        let log = PlayLog::new(vec![], coverage, at(5));
        assert_eq!(log.since(), Some(Date::new(2026, 5, 3)));
        assert_eq!(PlayLog::new(vec![], vec![], at(5)).since(), None);
    }

    #[test]
    fn search_ignores_case_and_word_order() {
        assert!(matches("vale ufer", &["Uferlicht", "Mira Vale"]));
        assert!(matches("ÜBER", &["Über den Dächern"]));
        assert!(matches("  ", &["anything"]));
        assert!(!matches("ufer nacht", &["Uferlicht", "Mira Vale"]));
    }

    #[test]
    fn only_spotify_allows_no_games() {
        use Service::*;
        assert!(!Spotify.allows_games());
        let others = [
            YoutubeMusic,
            AppleMusic,
            Deezer,
            Tidal,
            AmazonMusic,
            Soundcloud,
            Qobuz,
            Bandcamp,
        ];
        assert!(others.into_iter().all(Service::allows_games));
    }
}
