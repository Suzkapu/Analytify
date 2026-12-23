use crate::{Date, Moment};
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
}

impl Track {
    pub fn artist_names(&self) -> String {
        let names: Vec<_> = self.artists.iter().map(|a| a.name.as_str()).collect();
        names.join(", ")
    }
}

/// One recorded play. Two plays of the same song are two entries.
#[derive(Clone, PartialEq, Debug)]
pub struct Play {
    pub id: String,
    pub track: Rc<Track>,
    pub at: Moment,
}

/// Recorded plays, newest first, together with what is known to be missing.
#[derive(Clone, PartialEq, Debug)]
pub struct PlayLog {
    pub plays: Vec<Play>,
    /// First day the log covers. Nothing is known about earlier days.
    pub since: Option<Date>,
    /// Days without a recording. They are not days without music.
    pub gaps: Vec<Date>,
    pub updated: Moment,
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
    fn search_ignores_case_and_word_order() {
        assert!(matches("vale ufer", &["Uferlicht", "Mira Vale"]));
        assert!(matches("ÜBER", &["Über den Dächern"]));
        assert!(matches("  ", &["anything"]));
        assert!(!matches("ufer nacht", &["Uferlicht", "Mira Vale"]));
    }
}
