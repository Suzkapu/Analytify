//! What is new in a list that was read before. Spotify counts every request, so only the new songs
//! are read, up to the ones that are known already.

use analytify_core::{Content, PlaylistSong, Since, SourceError};

/// How many known songs at the end of a playlist have to be in their old place.
const OVERLAP: usize = 5;

/// One page of a list.
pub struct Part {
    songs: Vec<PlaylistSong>,
    /// How many songs the whole list has.
    total: Option<usize>,
    /// No entry of the page is missing in `songs`.
    complete: bool,
}

impl Part {
    /// `from` is the place of the first entry, `limit` what a full page has.
    pub fn new(songs: Vec<PlaylistSong>, total: Option<usize>, from: usize, limit: usize) -> Self {
        let expected = total.map(|total| total.saturating_sub(from).min(limit));
        Self {
            complete: expected == Some(songs.len()),
            songs,
            total,
        }
    }

    /// The number of songs in the list, if the places of the entries can be trusted.
    fn count(&self) -> Option<usize> {
        self.total.filter(|_| self.complete)
    }
}

/// Whether these songs come one after the other at the beginning of `list`.
fn begins_with(list: &[PlaylistSong], songs: &[PlaylistSong]) -> bool {
    let same =
        |(a, b): (&PlaylistSong, &PlaylistSong)| a.track.id == b.track.id && a.added == b.added;
    songs.len() <= list.len() && list.iter().zip(songs).all(same)
}

/// Liked songs have no mark, but the new ones always come first. Whoever took one away changed the
/// number or the place of the others.
pub async fn liked(
    known: &Content,
    mut read: impl AsyncFnMut(usize) -> Result<Part, SourceError>,
) -> Result<Since, SourceError> {
    let known = &known.songs;
    let mut songs = Vec::new();
    loop {
        let part = read(songs.len()).await?;
        let Some(count) = part.count() else {
            return Ok(Since::Changed(None));
        };
        let Some(new) = count.checked_sub(known.len()) else {
            return Ok(Since::Changed(None));
        };
        let nothing_more = part.songs.is_empty();
        songs.extend(part.songs);
        if let Some(old) = songs
            .get(new..)
            .filter(|old| !old.is_empty() || new == count)
        {
            if !begins_with(known, old) {
                return Ok(Since::Changed(None));
            }
            if new == 0 {
                return Ok(Since::Same);
            }
            songs.truncate(new);
            songs.extend_from_slice(known);
            return Ok(Since::Grown(None, songs));
        }
        if nothing_more {
            return Ok(Since::Changed(None));
        }
    }
}

/// The mark tells whether anything changed. `present` asks for it if nobody knows it yet.
/// Most of the time someone added songs at the end. A song that only moved to another place at the
/// same time is noticed after a week at the latest.
pub async fn playlist(
    known: &Content,
    mark: Option<String>,
    present: impl AsyncFnOnce() -> Result<Option<String>, SourceError>,
    mut read: impl AsyncFnMut(usize) -> Result<Part, SourceError>,
) -> Result<Since, SourceError> {
    let mark = match mark {
        Some(mark) => Some(mark),
        None => present().await?,
    };
    if mark.is_some() && mark == known.mark {
        return Ok(Since::Same);
    }
    let known = &known.songs;
    if known.is_empty() {
        return Ok(Since::Changed(mark));
    }
    let start = known.len().saturating_sub(OVERLAP);
    let mut end = Vec::new();
    loop {
        let part = read(start + end.len()).await?;
        let Some(count) = part.count().filter(|count| *count > known.len()) else {
            return Ok(Since::Changed(mark));
        };
        let nothing_more = part.songs.is_empty();
        end.extend(part.songs);
        if nothing_more || !begins_with(&end, &known[start..]) {
            return Ok(Since::Changed(mark));
        }
        if start + end.len() >= count {
            let songs = known[..start].iter().cloned().chain(end).collect();
            return Ok(Since::Grown(mark, songs));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert;
    use serde_json::json;
    use std::task::{Context, Poll, Waker};

    fn at_once<T>(work: impl Future<Output = T>) -> T {
        let mut context = Context::from_waker(Waker::noop());
        match std::pin::pin!(work).poll(&mut context) {
            Poll::Ready(answer) => answer,
            Poll::Pending => panic!("nothing waits here"),
        }
    }

    fn songs(ids: impl IntoIterator<Item = usize>) -> Vec<PlaylistSong> {
        let song =
            |id| json!({"added_at": "2026-05-01T08:00:00Z", "item": {"id": format!("s{id}")}});
        let song = |id| convert::playlist_song(serde_json::from_value(song(id)).unwrap());
        ids.into_iter().filter_map(song).collect()
    }

    fn ids(songs: &[PlaylistSong]) -> Vec<&str> {
        songs.iter().map(|s| s.track.id.as_str()).collect()
    }

    fn known(ids: impl IntoIterator<Item = usize>) -> Content {
        Content {
            mark: Some("v1".into()),
            read: 0.0,
            songs: songs(ids),
        }
    }

    /// Hands out a list in pages like Spotify and counts them.
    fn pages(
        all: Vec<usize>,
        size: usize,
        asked: &mut usize,
    ) -> impl AsyncFnMut(usize) -> Result<Part, SourceError> {
        async move |from| {
            *asked += 1;
            let to = (from + size).min(all.len());
            let part = all.get(from..to).unwrap_or_default().to_vec();
            Ok(Part::new(songs(part), Some(all.len()), from, size))
        }
    }

    #[test]
    fn new_liked_songs_are_read_until_the_first_known_one() {
        let read = |now: Vec<usize>, before: Vec<usize>| {
            let mut asked = 0;
            let grown = at_once(liked(&known(before), pages(now.clone(), 5, &mut asked)));
            let grown = grown.unwrap();
            let all = songs(now);
            let state = match &grown {
                Since::Same => "same",
                Since::Changed(_) => "changed",
                Since::Grown(None, songs) if ids(songs) == ids(&all) => "grown",
                Since::Grown(..) => "wrong",
            };
            (state, asked)
        };
        let before = || (100..200).collect::<Vec<_>>();
        let with = |new: usize| (0..new).chain(100..200).collect::<Vec<_>>();
        assert_eq!(read(before(), before()), ("same", 1));
        assert_eq!(read(with(2), before()), ("grown", 1));
        // A page that ends with the last new song does not show yet what follows.
        assert_eq!(read(with(5), before()), ("grown", 2));
        assert_eq!(read(with(12), before()), ("grown", 3));
        assert_eq!(read(vec![], vec![]), ("same", 1));
        // One is gone, one is gone and another came, and two came while one went.
        assert_eq!(read((101..200).collect(), before()), ("changed", 1));
        assert_eq!(
            read(
                [1].into_iter().chain(100..150).chain(151..200).collect(),
                before()
            ),
            ("changed", 1)
        );
        assert_eq!(
            read(
                [1, 2].into_iter().chain(100..150).chain(151..200).collect(),
                before()
            ),
            ("changed", 1)
        );
        assert_eq!(read(vec![1], vec![]), ("grown", 1));
    }

    #[test]
    fn new_songs_at_the_end_of_a_playlist_are_read_from_the_last_known_ones() {
        let read = |now: Vec<usize>, before: Vec<usize>| {
            let mut asked = 0;
            let mark = Some("v2".to_string());
            let before = known(before);
            let nobody = async || panic!("the mark is known");
            let pages = pages(now.clone(), 10, &mut asked);
            let since = playlist(&before, mark.clone(), nobody, pages);
            let since = at_once(since).unwrap();
            let all = songs(now);
            let state = match &since {
                Since::Grown(m, songs) if *m == mark && ids(songs) == ids(&all) => "grown",
                Since::Changed(m) if *m == mark => "changed",
                _ => "wrong",
            };
            (state, asked)
        };
        let before = || (100..200).collect::<Vec<_>>();
        let with = |new: usize| (100..200).chain(0..new).collect::<Vec<_>>();
        assert_eq!(read(with(1), before()), ("grown", 1));
        assert_eq!(read(with(25), before()), ("grown", 3));
        // Moved or replaced songs, a removed one, and one that came for another.
        assert_eq!(read((100..200).rev().collect(), before()), ("changed", 1));
        assert_eq!(read((101..200).collect(), before()), ("changed", 1));
        assert_eq!(
            read((101..200).chain([1, 2]).collect(), before()),
            ("changed", 1)
        );
        // Only two in the middle changed places.
        let moved = [101, 100].into_iter().chain(102..200).collect();
        assert_eq!(read(moved, before()), ("changed", 1));
        // At the front instead of at the end.
        assert_eq!(
            read([1].into_iter().chain(100..200).collect(), before()),
            ("changed", 1)
        );
        // Nothing to compare with.
        assert_eq!(read(vec![1], vec![]), ("changed", 0));
    }

    /// Entries that are gone are left out here, so the places no longer fit.
    #[test]
    fn a_list_with_gaps_is_read_as_a_whole() {
        let gaps = |total| {
            async move |_| {
                Ok(Part {
                    complete: false,
                    songs: songs([1, 2]),
                    total,
                })
            }
        };
        let since = at_once(liked(&known([1, 2]), gaps(Some(2)))).unwrap();
        assert_eq!(since, Since::Changed(None));
        let since = at_once(playlist(
            &known([1]),
            None,
            async || Ok(None),
            gaps(Some(2)),
        ))
        .unwrap();
        assert_eq!(since, Since::Changed(None));
        // Without a number nobody knows whether something is missing.
        let since = at_once(liked(&known([1, 2]), gaps(None))).unwrap();
        assert_eq!(since, Since::Changed(None));
    }

    #[test]
    fn an_unknown_mark_is_asked_for_and_none_at_all_proves_nothing() {
        let ask = |known_mark: Option<&str>, present: Option<&str>| {
            let mut asked = 0;
            let known = Content {
                mark: known_mark.map(String::from),
                ..known([1])
            };
            let present = async || Ok(present.map(String::from));
            let since = playlist(&known, None, present, pages(vec![1, 2], 10, &mut asked));
            (at_once(since).unwrap(), asked)
        };
        let grown = |mark: Option<&str>| (Since::Grown(mark.map(String::from), songs([1, 2])), 1);
        assert_eq!(ask(Some("v1"), Some("v1")), (Since::Same, 0));
        assert_eq!(ask(Some("v1"), Some("v2")), grown(Some("v2")));
        assert_eq!(ask(None, Some("v2")), grown(Some("v2")));
        assert_eq!(ask(None, None), grown(None));
    }
}
