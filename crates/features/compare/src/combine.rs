use analytify_core::{PlaylistSong, Track};
use std::{collections::HashMap, rc::Rc};

/// A part of the diagram with two overlapping playlists.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Region {
    #[default]
    Both,
    OnlyFirst,
    OnlySecond,
    All,
}

impl Region {
    pub const ALL: [Self; 4] = [Self::OnlyFirst, Self::Both, Self::OnlySecond, Self::All];
}

/// One song and which of the two playlists contain it.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub track: Rc<Track>,
    pub first: bool,
    pub second: bool,
}

impl Entry {
    fn is_in(&self, region: Region) -> bool {
        match region {
            Region::Both => self.first && self.second,
            Region::OnlyFirst => !self.second,
            Region::OnlySecond => !self.first,
            Region::All => true,
        }
    }
}

/// Every song of two playlists once, in the order of the first and then the second.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Combined {
    pub entries: Vec<Entry>,
}

impl Combined {
    pub fn count(&self, region: Region) -> usize {
        self.entries.iter().filter(|e| e.is_in(region)).count()
    }

    pub fn select(&self, region: Region) -> Vec<Entry> {
        let found = self.entries.iter().filter(|e| e.is_in(region));
        found.cloned().collect()
    }
}

/// A song counts once per playlist, no matter how often it was added.
pub fn combine(first: &[PlaylistSong], second: &[PlaylistSong]) -> Combined {
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut entries: Vec<Entry> = Vec::new();
    for (songs, is_first) in [(first, true), (second, false)] {
        for song in songs {
            let place = *places.entry(&song.track.id).or_insert(entries.len());
            if place == entries.len() {
                entries.push(Entry {
                    track: song.track.clone(),
                    first: false,
                    second: false,
                });
            }
            if is_first {
                entries[place].first = true;
            } else {
                entries[place].second = true;
            }
        }
    }
    Combined { entries }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use analytify_core::{Album, Art};

    pub fn track(id: char) -> Rc<Track> {
        Rc::new(Track {
            id: id.to_string(),
            title: id.to_string(),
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
    fn songs(ids: &str) -> Vec<PlaylistSong> {
        ids.chars()
            .map(|id| PlaylistSong {
                track: track(id),
                added: None,
            })
            .collect()
    }

    #[test]
    fn matches_the_example_from_the_docs() {
        let result = combine(&songs("ABBC"), &songs("BCD"));
        let ids = |region| -> String {
            let found = result.select(region);
            found.iter().map(|e| e.track.id.as_str()).collect()
        };
        assert_eq!(ids(Region::Both), "BC");
        assert_eq!(ids(Region::OnlyFirst), "A");
        assert_eq!(ids(Region::OnlySecond), "D");
        assert_eq!(ids(Region::All), "ABCD");
        assert_eq!(result.count(Region::All), 4);
    }

    #[test]
    fn an_empty_playlist_shares_nothing() {
        let result = combine(&songs("AB"), &[]);
        assert_eq!(result.count(Region::Both), 0);
        assert_eq!(result.count(Region::OnlyFirst), 2);
    }
}
