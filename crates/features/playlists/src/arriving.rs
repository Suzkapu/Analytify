//! A long list takes a while, so its beginning shows before the end is there.

use analytify_core::PlaylistSong;
use analytify_ui::{Language, Loaded, use_load};
use dioxus::prelude::*;
use std::rc::Rc;

/// The songs that are there already, and the playlist they belong to.
#[derive(Default)]
pub struct Beginning(String, Vec<PlaylistSong>);

impl Beginning {
    pub fn of(&self, id: &str) -> Option<&Vec<PlaylistSong>> {
        (self.0 == id && !self.1.is_empty()).then_some(&self.1)
    }

    /// A second try begins again, but what is on the screen stays until there is more.
    fn is_behind(&self, id: &str, songs: usize) -> bool {
        self.of(id).map_or(0, Vec::len) < songs
    }
}

#[derive(Clone, Copy)]
pub struct Arriving {
    /// The whole list.
    pub songs: Loaded<Vec<PlaylistSong>>,
    /// Stays if the rest never comes.
    pub beginning: Signal<Beginning>,
}

pub fn use_arriving(id: Signal<String>) -> Arriving {
    let beginning = use_signal(Beginning::default);
    let songs = use_load(
        move || id.read().clone(),
        move |source, id: &String| {
            let playlist = id.clone();
            let arrived = move |songs: &[PlaylistSong]| {
                let mut beginning = beginning;
                if beginning.peek().is_behind(&playlist, songs.len()) {
                    beginning.set(Beginning(playlist.clone(), songs.to_vec()));
                }
            };
            source.playlist_songs_arriving(id, Rc::new(arrived))
        },
    );
    Arriving { songs, beginning }
}

/// How many songs there are, and how many of them are here while the rest is on its way.
pub fn count(
    complete: Option<usize>,
    begun: Option<usize>,
    announced: Option<usize>,
    l: Language,
) -> Option<String> {
    match (complete, begun, announced) {
        (None, Some(begun), Some(all)) if begun < all => {
            let (begun, all) = (l.number(begun), l.songs(all));
            Some(match l {
                Language::De => format!("{begun} von {all}"),
                Language::En => format!("{begun} of {all}"),
            })
        }
        _ => complete.or(begun).or(announced).map(|n| l.songs(n)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::tests::song;

    #[test]
    fn the_number_says_whether_songs_are_still_missing() {
        let count = |complete, begun, announced| {
            count(complete, begun, announced, Language::En).unwrap_or_default()
        };
        assert_eq!(count(None, None, None), "");
        assert_eq!(count(None, None, Some(220)), "220 songs");
        assert_eq!(count(None, Some(50), Some(1220)), "50 of 1,220 songs");
        assert_eq!(count(None, Some(50), None), "50 songs");
        assert_eq!(count(None, Some(220), Some(220)), "220 songs");
        assert_eq!(count(None, Some(221), Some(220)), "221 songs");
        // What really arrived counts more than what was announced.
        assert_eq!(count(Some(219), Some(219), Some(220)), "219 songs");
    }

    #[test]
    fn a_second_try_never_takes_songs_away() {
        let song = || song("x", &["Mira Vale"], "Ufer", 2024, None);
        let beginning = Beginning("a".into(), vec![song(), song()]);
        assert!(!beginning.is_behind("a", 1));
        assert!(!beginning.is_behind("a", 2));
        assert!(beginning.is_behind("a", 3));
        // Another playlist starts from nothing.
        assert!(beginning.is_behind("b", 1));
        assert!(beginning.of("b").is_none());
    }
}
