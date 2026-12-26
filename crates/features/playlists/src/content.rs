use analytify_core::{Album, ArtistRef, Date, PlaylistSong, Track};
use std::{collections::HashMap, rc::Rc};

/// Which songs of a playlist to look at, by the day they were added.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Added {
    #[default]
    All,
    Latest(usize),
    /// Both days are included.
    Between(Date, Date),
}

impl Added {
    /// A short text to pick the filter up again after leaving the app.
    pub fn to_text(self) -> String {
        match self {
            Self::All => String::new(),
            Self::Latest(count) => count.to_string(),
            Self::Between(from, to) => format!("{from} {to}"),
        }
    }

    /// Anything unknown shows the whole playlist.
    pub fn from_text(text: &str) -> Self {
        if let Ok(count) = text.parse() {
            return Self::Latest(count);
        }
        let days = text.split_once(' ');
        days.and_then(|(from, to)| Some(Self::Between(Date::parse(from)?, Date::parse(to)?)))
            .unwrap_or_default()
    }
}

pub fn tracks(songs: &[PlaylistSong]) -> Vec<Rc<Track>> {
    songs.iter().map(|song| song.track.clone()).collect()
}

/// Applies the filter and says how many songs were left out because their date is unknown.
pub fn recently_added(songs: &[PlaylistSong], added: Added) -> (Vec<PlaylistSong>, usize) {
    if added == Added::All {
        return (songs.to_vec(), 0);
    }
    let undated = songs.iter().filter(|s| s.added.is_none()).count();
    let keep: Vec<bool> = match added {
        Added::All => Vec::new(),
        Added::Between(from, to) => {
            let (from, to) = (from.min(to), from.max(to));
            songs
                .iter()
                .map(|s| s.added.is_some_and(|d| (from..=to).contains(&d)))
                .collect()
        }
        Added::Latest(limit) => {
            let mut dated: Vec<_> = (0..songs.len())
                .filter(|&i| songs[i].added.is_some())
                .collect();
            dated.sort_by_key(|&i| std::cmp::Reverse(songs[i].added));
            let mut keep = vec![false; songs.len()];
            for i in dated.into_iter().take(limit) {
                keep[i] = true;
            }
            keep
        }
    };
    let found = songs.iter().zip(keep).filter(|(_, keep)| *keep);
    (found.map(|(song, _)| song.clone()).collect(), undated)
}

#[derive(Clone, PartialEq, Debug)]
pub struct ArtistGroup {
    pub artist: ArtistRef,
    pub songs: Vec<PlaylistSong>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct AlbumGroup {
    pub album: Rc<Album>,
    pub songs: Vec<PlaylistSong>,
}

/// Groups songs in the order in which each key first appears.
fn group<K: Clone>(
    songs: &[PlaylistSong],
    keys: impl Fn(&Track) -> Vec<(String, K)>,
) -> Vec<(K, Vec<PlaylistSong>)> {
    let mut places = HashMap::new();
    let mut groups: Vec<(K, Vec<PlaylistSong>)> = Vec::new();
    for song in songs {
        let mut seen = Vec::new();
        for (id, key) in keys(&song.track) {
            if seen.contains(&id) {
                continue;
            }
            let place = *places.entry(id.clone()).or_insert(groups.len());
            if place == groups.len() {
                groups.push((key, Vec::new()));
            }
            groups[place].1.push(song.clone());
            seen.push(id);
        }
    }
    groups
}

/// Artists with their songs. Without `features` only the main artist of a song counts.
pub fn artists(songs: &[PlaylistSong], features: bool) -> Vec<ArtistGroup> {
    let limit = if features { usize::MAX } else { 1 };
    let groups = group(songs, |track| {
        let credited = track.artists.iter().take(limit);
        credited.map(|a| (a.id.clone(), a.clone())).collect()
    });
    groups
        .into_iter()
        .map(|(artist, songs)| ArtistGroup { artist, songs })
        .collect()
}

pub fn albums(songs: &[PlaylistSong]) -> Vec<AlbumGroup> {
    let groups = group(songs, |track| {
        vec![(track.album.id.clone(), track.album.clone())]
    });
    groups
        .into_iter()
        .map(|(album, songs)| AlbumGroup { album, songs })
        .collect()
}

/// Everything the Analysis tab shows. `None` means there is nothing to say, not zero.
#[derive(Clone, PartialEq, Debug)]
pub struct Analysis {
    pub songs: usize,
    pub artists: usize,
    pub albums: usize,
    pub seconds: u32,
    pub explicit: usize,
    pub average_seconds: Option<u32>,
    pub top_artists: Vec<(String, usize)>,
    pub top_albums: Vec<(String, usize)>,
    pub oldest: Option<Rc<Track>>,
    pub newest: Option<Rc<Track>>,
    pub shortest: Option<Rc<Track>>,
    pub longest: Option<Rc<Track>>,
}

pub fn analyse(songs: &[PlaylistSong], features: bool) -> Analysis {
    const TOP: usize = 5;
    let artists = artists(songs, features);
    let albums = albums(songs);
    let top = |mut counts: Vec<(String, usize)>| {
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts.truncate(TOP);
        counts
    };
    let tracks = || songs.iter().map(|s| &s.track);
    let dated = || tracks().filter(|t| t.album.released.is_some());
    let timed = || tracks().filter(|t| t.seconds > 0);
    let seconds = tracks().map(|t| t.seconds).sum();
    Analysis {
        songs: songs.len(),
        artists: artists.len(),
        albums: albums.len(),
        seconds,
        explicit: tracks().filter(|t| t.explicit).count(),
        average_seconds: seconds.checked_div(timed().count() as u32),
        oldest: dated().min_by_key(|t| t.album.released).cloned(),
        newest: dated().rev().max_by_key(|t| t.album.released).cloned(),
        shortest: timed().min_by_key(|t| t.seconds).cloned(),
        longest: timed().rev().max_by_key(|t| t.seconds).cloned(),
        top_artists: top(artists
            .into_iter()
            .map(|a| (a.artist.name, a.songs.len()))
            .collect()),
        top_albums: top(albums
            .into_iter()
            .map(|a| (a.album.title.clone(), a.songs.len()))
            .collect()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use analytify_core::Art;

    pub fn song(id: &str, by: &[&str], album: &str, year: i32, added: Option<u32>) -> PlaylistSong {
        PlaylistSong {
            track: Rc::new(Track {
                id: id.into(),
                title: id.into(),
                artists: by
                    .iter()
                    .map(|name| ArtistRef {
                        id: name.to_string(),
                        name: name.to_string(),
                    })
                    .collect(),
                album: Rc::new(Album {
                    id: album.into(),
                    title: album.into(),
                    artist: by[0].into(),
                    released: (year > 0).then(|| Date::new(year, 1, 1)),
                    total: None,
                    art: Art::default(),
                    url: None,
                }),
                seconds: 100 + id.len() as u32 * 10,
                explicit: id.starts_with('x'),
                url: None,
                isrc: None,
            }),
            added: added.map(|day| Date::new(2026, 5, day)),
        }
    }
    fn songs() -> Vec<PlaylistSong> {
        vec![
            song("a", &["Mira", "Juno"], "One", 2020, Some(3)),
            song("xb", &["Juno"], "Two", 1999, None),
            song("ccc", &["Mira", "Mira"], "One", 0, Some(9)),
        ]
    }
    fn ids(songs: &[PlaylistSong]) -> Vec<&str> {
        songs.iter().map(|s| s.track.id.as_str()).collect()
    }

    #[test]
    fn features_change_count_and_songs_together() {
        let count = |features| -> Vec<_> {
            let groups = artists(&songs(), features);
            groups
                .iter()
                .map(|a| (a.artist.name.clone(), a.songs.len()))
                .collect()
        };
        assert_eq!(count(true), [("Mira".into(), 2), ("Juno".into(), 2)]);
        assert_eq!(count(false), [("Mira".into(), 2), ("Juno".into(), 1)]);
    }

    #[test]
    fn songs_without_a_date_are_counted_as_left_out() {
        let (latest, undated) = recently_added(&songs(), Added::Latest(1));
        assert_eq!((ids(&latest), undated), (vec!["ccc"], 1));
        let swapped = Added::Between(Date::new(2026, 5, 4), Date::new(2026, 5, 3));
        assert_eq!(ids(&recently_added(&songs(), swapped).0), ["a"]);
        assert_eq!(recently_added(&songs(), Added::All).0.len(), 3);
    }

    #[test]
    fn a_filter_survives_leaving_the_app() {
        let day = |day| Date::new(2026, 5, day);
        for added in [
            Added::All,
            Added::Latest(25),
            Added::Between(day(3), day(14)),
        ] {
            assert_eq!(Added::from_text(&added.to_text()), added);
        }
        for broken in ["x", "2026-05-03", "2026-05-03 x"] {
            assert_eq!(Added::from_text(broken), Added::All);
        }
    }

    #[test]
    fn a_copy_takes_the_songs_in_their_order() {
        let tracks = tracks(&songs());
        let ids: Vec<_> = tracks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["a", "xb", "ccc"]);
    }

    #[test]
    fn analysis_never_shows_missing_data_as_zero() {
        let full = analyse(&songs(), true);
        assert_eq!((full.songs, full.artists, full.albums), (3, 2, 2));
        assert_eq!((full.seconds, full.explicit), (360, 1));
        assert_eq!(full.average_seconds, Some(120));
        assert_eq!(full.oldest.unwrap().id, "xb");
        assert_eq!(full.newest.unwrap().id, "a");
        assert_eq!(full.top_artists[0], ("Juno".into(), 2));
        let empty = analyse(&[], true);
        assert_eq!((empty.average_seconds, empty.longest), (None, None));
    }
}
