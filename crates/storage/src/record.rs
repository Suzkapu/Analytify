//! What is written down. These shapes are saved on people's devices and in their exports, so a
//! field is never renamed or removed. New fields need `#[serde(default)]`.
//!
//! They are separate from the types in `core`, which can change with the screens.

use analytify_core::{
    Album, Art, Artist, ArtistRef, Basis, Completeness, CoverageResult, Date, Moment, Period,
    PlayTime, Service, SourceId, Track,
};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

/// Gives every value of a type its saved name.
macro_rules! names {
    ($to:ident, $from:ident, $type:ty, $($value:path => $name:literal),+ $(,)?) => {
        pub fn $to(value: $type) -> &'static str {
            match value { $($value => $name),+ }
        }
        pub fn $from(name: &str) -> Option<$type> {
            match name { $($name => Some($value),)+ _ => None }
        }
    };
}

names!(source_name, source_from, SourceId,
    SourceId::Sample => "sample", SourceId::Spotify => "spotify", SourceId::Scrobbler => "scrobbler");
names!(service_name, service_from, Service,
    Service::Spotify => "spotify", Service::YoutubeMusic => "youtube-music",
    Service::AppleMusic => "apple-music", Service::Deezer => "deezer",
    Service::Tidal => "tidal", Service::AmazonMusic => "amazon-music",
    Service::Soundcloud => "soundcloud", Service::Qobuz => "qobuz",
    Service::Bandcamp => "bandcamp");
names!(period_name, period_from, Period,
    Period::FourWeeks => "4-weeks", Period::SixMonths => "6-months", Period::OneYear => "1-year");
names!(basis_name, basis_from, Basis,
    Basis::Reported => "reported", Basis::Calculated => "calculated");
names!(completeness_name, completeness_from, Completeness,
    Completeness::Complete => "complete", Completeness::Partial => "partial",
    Completeness::Unknown => "unknown");
names!(coverage_name, coverage_from, CoverageResult,
    CoverageResult::Recorded => "recorded", CoverageResult::Gap => "gap");

names!(time_name, time_from, PlayTime,
    PlayTime::Unknown => "unknown", PlayTime::Started => "started", PlayTime::Ended => "ended");

/// The two lists that are saved as rankings.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum List {
    Songs,
    Artists,
}

names!(list_name, list_from, List, List::Songs => "songs", List::Artists => "artists");

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Precision {
    #[default]
    Exact,
    /// Only the day is known. The time in the stamp means nothing.
    Day,
}

/// Who wrote a record first.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    #[default]
    Device,
    /// Automatic collection while the app was closed.
    Server,
    File,
    PreviousApp,
}

/// An instant and the clock on the wall at that time.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Stamp {
    pub utc_ms: i64,
    pub offset_minutes: i16,
    #[serde(default)]
    pub precision: Precision,
}

impl Stamp {
    /// A day without a time. Noon keeps it on the same day everywhere it is shown.
    pub fn of_day(date: Date) -> Self {
        Self {
            precision: Precision::Day,
            ..Moment::new(date, 12, 0).into()
        }
    }
    pub fn moment(self) -> Moment {
        Moment::from_utc(self.utc_ms, self.offset_minutes)
    }
    pub fn day(self) -> Date {
        self.moment().date
    }
}

impl From<Moment> for Stamp {
    fn from(at: Moment) -> Self {
        Self {
            utc_ms: at.utc_ms,
            offset_minutes: at.offset_minutes,
            precision: Precision::Exact,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RankingRecord {
    /// `songs` or `artists`
    pub list: String,
    pub period: String,
    pub at: Stamp,
    pub completeness: String,
    pub basis: String,
    #[serde(default)]
    pub origin: Origin,
    /// IDs from first place to last.
    pub entries: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlayRecord {
    pub at: Stamp,
    pub song: String,
    #[serde(default)]
    pub origin: Origin,
    /// `unknown`, `started` or `ended`. Says what `at` means.
    #[serde(default = "unknown")]
    pub time: String,
    /// How long the song was heard.
    #[serde(default)]
    pub heard_ms: Option<u32>,
    /// The time that another delivery gave this same play. Each play has at most one.
    #[serde(default)]
    pub twin_ms: Option<i64>,
    /// The music service it was played with, if that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
}

fn unknown() -> String {
    time_name(PlayTime::Unknown).into()
}

impl Default for PlayRecord {
    fn default() -> Self {
        Self {
            at: Moment::from_utc(0, 0).into(),
            song: String::new(),
            origin: Origin::default(),
            time: unknown(),
            heard_ms: None,
            twin_ms: None,
            service: None,
        }
    }
}

/// A time range with a start and without its end. Nothing is known outside of all ranges.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CoverageRecord {
    pub from: Stamp,
    pub to: Stamp,
    pub result: String,
}

/// Stops an older device or export from bringing a removed record back.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DeletionRecord {
    pub record: String,
    pub at_ms: i64,
    /// The removed play, to recognise it if it arrives with another time.
    #[serde(default)]
    pub play: Option<PlayRecord>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Name {
    pub id: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SongRecord {
    pub id: String,
    pub title: String,
    /// The main artist comes first.
    pub artists: Vec<Name>,
    /// ID of the album.
    #[serde(default)]
    pub album: Option<String>,
    #[serde(default)]
    pub seconds: u32,
    #[serde(default)]
    pub explicit: bool,
    #[serde(default)]
    pub url: Option<String>,
    /// Names the recording across sources.
    #[serde(default)]
    pub isrc: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct AlbumRecord {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub released: Option<String>,
    #[serde(default)]
    pub total: Option<u32>,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ArtistRecord {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub genres: Option<Vec<String>>,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

/// Describes a song, album or artist once for all rankings and plays.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Item {
    Song(SongRecord),
    Album(AlbumRecord),
    Artist(ArtistRecord),
}

impl Item {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Song(_) => "song",
            Self::Album(_) => "album",
            Self::Artist(_) => "artist",
        }
    }
    pub fn id(&self) -> &str {
        match self {
            Self::Song(song) => &song.id,
            Self::Album(album) => &album.id,
            Self::Artist(artist) => &artist.id,
        }
    }

    /// Takes the newer description, but never loses a detail that only the older one knows.
    pub fn over(self, older: Self) -> Self {
        match (self, older) {
            (Self::Song(new), Self::Song(old)) => Self::Song(SongRecord {
                album: new.album.or(old.album),
                url: new.url.or(old.url),
                isrc: new.isrc.or(old.isrc),
                ..new
            }),
            (Self::Album(new), Self::Album(old)) => Self::Album(AlbumRecord {
                released: new.released.or(old.released),
                total: new.total.or(old.total),
                picture: new.picture.or(old.picture),
                url: new.url.or(old.url),
                ..new
            }),
            (Self::Artist(new), Self::Artist(old)) => Self::Artist(ArtistRecord {
                genres: new.genres.or(old.genres),
                picture: new.picture.or(old.picture),
                url: new.url.or(old.url),
                ..new
            }),
            (new, _) => new,
        }
    }
}

fn art(picture: Option<String>, name: &str) -> Art {
    Art {
        image: picture,
        ..Art::from_text(name)
    }
}

/// The song and its album as they are saved.
pub fn describe_song(track: &Track) -> Vec<Item> {
    let album = &track.album;
    let known = !album.id.is_empty();
    let mut items = vec![Item::Song(SongRecord {
        id: track.id.clone(),
        title: track.title.clone(),
        artists: track
            .artists
            .iter()
            .map(|a| Name {
                id: a.id.clone(),
                name: a.name.clone(),
            })
            .collect(),
        album: known.then(|| album.id.clone()),
        seconds: track.seconds,
        explicit: track.explicit,
        url: track.url.clone(),
        isrc: track.isrc.clone(),
    })];
    if known {
        items.push(Item::Album(AlbumRecord {
            id: album.id.clone(),
            title: album.title.clone(),
            artist: album.artist.clone(),
            released: album.released.map(|date| date.to_string()),
            total: album.total,
            picture: album.art.image.clone(),
            url: album.url.clone(),
        }));
    }
    items
}

/// Stands for a song or an artist whose description got lost.
pub(crate) fn nameless(kind: &str, id: &str) -> Item {
    let (id, name) = (id.to_string(), id.to_string());
    if kind == "song" {
        let title = name;
        Item::Song(SongRecord {
            id,
            title,
            ..Default::default()
        })
    } else {
        Item::Artist(ArtistRecord {
            id,
            name,
            ..Default::default()
        })
    }
}

pub fn describe_artist(artist: &Artist) -> Item {
    Item::Artist(ArtistRecord {
        id: artist.id.clone(),
        name: artist.name.clone(),
        genres: artist.genres.clone(),
        picture: artist.art.image.clone(),
        url: artist.url.clone(),
    })
}

pub fn track(song: SongRecord, album: Option<AlbumRecord>) -> Track {
    let album = album.unwrap_or_default();
    // Without an album the placeholder follows the title.
    let name = [&album.title, &song.title]
        .into_iter()
        .find(|name| !name.is_empty())
        .cloned()
        .unwrap_or_default();
    Track {
        id: song.id,
        title: song.title,
        artists: song
            .artists
            .into_iter()
            .map(|a| ArtistRef {
                id: a.id,
                name: a.name,
            })
            .collect(),
        album: Rc::new(Album {
            art: art(album.picture, &name),
            released: album.released.as_deref().and_then(Date::parse),
            id: album.id,
            title: album.title,
            artist: album.artist,
            total: album.total,
            url: album.url,
        }),
        seconds: song.seconds,
        explicit: song.explicit,
        url: song.url,
        isrc: song.isrc,
    }
}

pub fn artist(record: ArtistRecord) -> Artist {
    Artist {
        art: art(record.picture, &record.name),
        id: record.id,
        name: record.name,
        genres: record.genres,
        url: record.url,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_without_a_time_stays_that_day() {
        let day = Date::new(2026, 6, 4);
        assert_eq!(Stamp::of_day(day).day(), day);
        assert_eq!(Stamp::of_day(day).precision, Precision::Day);
    }

    #[test]
    fn a_newer_description_never_erases_a_known_detail() {
        let old = Item::Song(SongRecord {
            title: "Old title".into(),
            isrc: Some("ATX012600001".into()),
            url: Some("old".into()),
            album: Some("a1".into()),
            ..Default::default()
        });
        let new = Item::Song(SongRecord {
            title: "New title".into(),
            url: Some("new".into()),
            ..Default::default()
        });
        let Item::Song(song) = new.over(old) else {
            panic!("a song stays a song")
        };
        assert_eq!(song.title, "New title");
        assert_eq!(song.url.as_deref(), Some("new"));
        assert_eq!(song.isrc.as_deref(), Some("ATX012600001"));
        assert_eq!(song.album.as_deref(), Some("a1"));

        // Everything the older one knows stays if the newer one has nothing to say.
        let known = || Some("known".to_string());
        let album = AlbumRecord {
            released: known(),
            total: Some(8),
            picture: known(),
            url: known(),
            ..Default::default()
        };
        let artist = ArtistRecord {
            genres: Some(vec!["pop".into()]),
            picture: known(),
            url: known(),
            ..Default::default()
        };
        let song = SongRecord {
            album: known(),
            url: known(),
            isrc: known(),
            ..Default::default()
        };
        for (old, empty) in [
            (Item::Album(album), Item::Album(Default::default())),
            (Item::Artist(artist), Item::Artist(Default::default())),
            (Item::Song(song), Item::Song(Default::default())),
        ] {
            assert_eq!(empty.clone().over(old.clone()), old);
            assert_eq!(old.clone().over(empty), old);
        }
        // An empty list of genres is an answer.
        let none = Item::Artist(ArtistRecord {
            genres: Some(vec![]),
            ..Default::default()
        });
        let some = Item::Artist(ArtistRecord {
            genres: Some(vec!["pop".into()]),
            ..Default::default()
        });
        assert_eq!(none.clone().over(some), none);
    }
}
