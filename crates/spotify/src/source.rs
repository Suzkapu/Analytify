use crate::{
    convert::{self, Page},
    http::{encode, get, post_json},
    session::{self, access_token, may_save},
    since::{self, Part},
};
use analytify_core::{
    Account, Arrived, Art, Artist, Basis, Capabilities, Completeness, Content, Date, Moment,
    MusicSource, NewPlaylist, Obstacle, Owner, Pending, Period, PlayLog, Playlist, PlaylistSong,
    Ranking, Since, SourceError, SourceId, Track, ready,
};
use analytify_platform as platform;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::rc::Rc;

const HOST: &str = "https://api.spotify.com";
const API: &str = "https://api.spotify.com/v1/me";
const FAVOURITES: &str = "favourites";
/// Spotify ranks at most this many entries.
const RANKING: usize = 100;

/// The current lists of the signed-in Spotify account.
#[derive(Default)]
pub struct SpotifySource;

async fn read<T: DeserializeOwned>(url: &str) -> Result<T, SourceError> {
    get(url, &access_token().await?).await
}

async fn write<T: DeserializeOwned>(url: &str, body: &Value) -> Result<T, SourceError> {
    post_json(url, &access_token().await?, body).await
}

fn items_address(id: &str) -> String {
    format!("https://api.spotify.com/v1/playlists/{}/items", encode(id))
}

/// The beginning has the same address as when the whole list is read.
fn part_address(list: &str, limit: usize, from: usize) -> String {
    match from {
        0 => format!("{list}?limit={limit}"),
        from => format!("{list}?limit={limit}&offset={from}"),
    }
}

/// A page of a list from this place on, to compare it with what is known.
async fn part(list: &str, limit: usize, from: usize) -> Result<Part, SourceError> {
    let page: Page<convert::PlaylistItemJson> = read(&part_address(list, limit, from)).await?;
    let songs = page.items.into_iter().filter_map(convert::playlist_song);
    Ok(Part::new(songs.collect(), page.total, from, limit))
}

/// Which version of a playlist there is now. Costs less than any page of it.
async fn present_mark(id: &str) -> Result<Option<String>, SourceError> {
    #[derive(Deserialize)]
    struct Version {
        snapshot_id: Option<String>,
    }
    let id = encode(id);
    let address = format!("https://api.spotify.com/v1/playlists/{id}?fields=snapshot_id");
    Ok(read::<Version>(&address).await?.snapshot_id)
}

/// After so many refusals and no answer nobody else is asked for.
const REFUSALS: usize = 3;
const ARTISTS: &str = "https://api.spotify.com/v1/artists";

/// Spotify answers about at most 50 artists at once, and not at all if one ID is wrong. It took this
/// request away from small apps in February 2026 and gave it back in December. Where it is still
/// refused, asking for one artist after the other has always worked.
async fn find_artists(
    ids: &[String],
    mut group: impl AsyncFnMut(String) -> Result<Vec<Artist>, SourceError>,
    mut single: impl AsyncFnMut(String) -> Result<Artist, SourceError>,
) -> Result<Vec<Artist>, SourceError> {
    let real = |id: &&String| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric());
    let ids: Vec<_> = ids.iter().filter(real).map(String::as_str).collect();
    let mut found = Vec::new();
    for ids in ids.chunks(50) {
        match group(format!("{ARTISTS}?ids={}", encode(&ids.join(",")))).await {
            Err(SourceError::Denied | SourceError::Failed | SourceError::Unreadable) => {}
            answer => {
                found.extend(answer?);
                continue;
            }
        }
        let (before, mut refused) = (found.len(), 0);
        for id in ids {
            match single(format!("{ARTISTS}/{id}")).await {
                // This one is gone, or Spotify refuses all of them.
                Err(SourceError::Denied) => refused += 1,
                answer => found.push(answer?),
            }
            if found.len() == before && refused == REFUSALS {
                break;
            }
        }
        if found.len() == before {
            return Err(SourceError::Denied);
        }
    }
    Ok(found)
}

/// Spotify makes a playlist public unless it is told not to.
fn new_playlist(name: &str) -> Value {
    json!({"name": name, "public": false, "collaborative": false})
}

fn new_songs(songs: &[Rc<Track>]) -> Value {
    let addresses = songs
        .iter()
        .map(|song| format!("spotify:track:{}", song.id));
    json!({"uris": addresses.collect::<Vec<_>>()})
}

/// Follows the pages until the end or until there are enough entries. Also returns how many there
/// are in total, if Spotify says so.
async fn read_pages<T>(
    host: &str,
    first: String,
    limit: usize,
    mut fetch: impl AsyncFnMut(&str) -> Result<Page<T>, SourceError>,
) -> Result<(Vec<T>, Option<usize>), SourceError> {
    let mut items = Vec::new();
    let mut total = None;
    let mut next = Some(first);
    while let Some(url) = next.filter(|_| items.len() < limit) {
        // The token only ever goes to Spotify's own API.
        if !url
            .strip_prefix(host)
            .is_some_and(|path| path.starts_with('/'))
        {
            return Err(SourceError::Denied);
        }
        let page = fetch(&url).await?;
        if page.items.is_empty() && page.next.is_some() {
            return Err(SourceError::Unreadable);
        }
        total = total.max(page.total);
        items.extend(page.items);
        next = page.next;
    }
    items.truncate(limit);
    Ok((items, total))
}

/// The playlists still open if only the number of saved songs is missing.
fn favourites_count(answer: Result<Option<u32>, SourceError>) -> Result<Option<u32>, SourceError> {
    match answer {
        Err(SourceError::Denied | SourceError::Failed | SourceError::Unreadable) => Ok(None),
        answer => answer,
    }
}

fn ranking_completeness(count: usize, total: Option<usize>) -> Completeness {
    match total {
        Some(total) if count < total.min(RANKING) => Completeness::Partial,
        None if count < RANKING => Completeness::Unknown,
        _ => Completeness::Complete,
    }
}

async fn ranking<T: DeserializeOwned, U>(
    kind: &str,
    period: Period,
    convert: fn(T) -> U,
) -> Result<Ranking<U>, SourceError> {
    ranking_from(HOST, kind, period, convert, platform::now, read).await
}

pub(crate) async fn ranking_from<T, U>(
    host: &str,
    kind: &str,
    period: Period,
    convert: fn(T) -> U,
    now: impl Fn() -> Moment,
    fetch: impl AsyncFnMut(&str) -> Result<Page<T>, SourceError>,
) -> Result<Ranking<U>, SourceError> {
    let first = top_address(host, kind, period);
    let (items, total) = read_pages(host, first, RANKING, fetch).await?;
    Ok(Ranking {
        period,
        captured: now(),
        source: SourceId::Spotify,
        completeness: ranking_completeness(items.len(), total),
        basis: Basis::Reported,
        entries: items.into_iter().map(convert).map(Rc::new).collect(),
    })
}

fn top_address(host: &str, kind: &str, period: Period) -> String {
    let range = match period {
        Period::FourWeeks => "short_term",
        Period::SixMonths => "medium_term",
        Period::OneYear => "long_term",
    };
    format!("{host}/v1/me/top/{kind}?time_range={range}&limit=50")
}

impl SpotifySource {
    /// Spotify only knows the current list. An earlier day would be a lie.
    fn check_day<T: 'static>(&self, date: Date) -> Result<(), Pending<T>> {
        if date == self.today() {
            Ok(())
        } else {
            Err(ready(Err(SourceError::Unsupported)))
        }
    }
}

impl MusicSource for SpotifySource {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            history: true,
            playlists: true,
            copies: true,
            saved_rankings: false,
            genres: true,
            analysis: false,
            online: false,
            games: false,
            storage: Default::default(),
        }
    }

    fn account(&self) -> Pending<Account> {
        Box::pin(session::account())
    }

    fn today(&self) -> Date {
        platform::now().date
    }

    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        if let Err(answer) = self.check_day(date) {
            return answer;
        }
        Box::pin(ranking("tracks", period, convert::track))
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        if let Err(answer) = self.check_day(date) {
            return answer;
        }
        Box::pin(ranking("artists", period, convert::artist))
    }

    fn plays(&self) -> Pending<PlayLog> {
        Box::pin(async {
            // Spotify returns the last 50 plays and nothing before that.
            let page: Page<convert::PlayJson> =
                read(&format!("{API}/player/recently-played?limit=50")).await?;
            let batch = URL_SAFE_NO_PAD.encode(&platform::random_bytes()[..16]);
            let now = platform::now();
            Ok(convert::play_log(
                page.items,
                &batch,
                now,
                platform::local_moment,
            ))
        })
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        #[derive(Deserialize)]
        struct Saved {
            total: Option<u32>,
        }
        Box::pin(async {
            let me = session::me().await?;
            let saved: Result<Saved, _> = read(&format!("{API}/tracks?limit=1")).await;
            let mut lists = vec![Playlist {
                id: FAVOURITES.into(),
                name: "Lieblingssongs".into(),
                owner: Owner::Me,
                count: favourites_count(saved.map(|saved| saved.total))?,
                favourites: true,
                mark: None,
                art: Art::from_text(FAVOURITES),
                url: Some("https://open.spotify.com/collection/tracks".into()),
            }];
            let (items, _) =
                read_pages(HOST, format!("{API}/playlists?limit=50"), usize::MAX, read).await?;
            lists.extend(items.into_iter().map(|p| convert::playlist(p, &me.id)));
            Ok(lists)
        })
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.playlist_songs_arriving(id, Rc::new(|_| ()))
    }

    fn playlist_songs_arriving(&self, id: &str, arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        let url = if id == FAVOURITES {
            format!("{API}/tracks?limit=50")
        } else {
            format!("{}?limit=100", items_address(id))
        };
        Box::pin(async move {
            let mut songs = Vec::new();
            read_pages(HOST, url, usize::MAX, async |url| {
                let page: Page<convert::PlaylistItemJson> = read(url).await?;
                let items = vec![(); page.items.len()];
                songs.extend(page.items.into_iter().filter_map(convert::playlist_song));
                arrived(&songs);
                let Page { next, total, .. } = page;
                Ok(Page { items, next, total })
            })
            .await?;
            Ok(songs)
        })
    }

    fn playlist_since(&self, id: &str, known: &Content, mark: Option<String>) -> Pending<Since> {
        let (id, known) = (id.to_string(), known.clone());
        Box::pin(async move {
            if id == FAVOURITES {
                let first = format!("{API}/tracks");
                return since::liked(&known, async |from| part(&first, 50, from).await).await;
            }
            let first = items_address(&id);
            let present = async || present_mark(&id).await;
            let part = async |from| part(&first, 100, from).await;
            since::playlist(&known, mark, present, part).await
        })
    }

    fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
        let ids = ids.to_vec();
        Box::pin(async move {
            let group = async |url: String| read(&url).await.map(convert::artists);
            let single = async |url: String| read(&url).await.map(convert::artist);
            find_artists(&ids, group, single).await
        })
    }

    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        convert::obstacle(&song.id)
    }

    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        if !may_save() {
            return ready(Err(SourceError::Permission));
        }
        let body = new_playlist(name);
        Box::pin(async move {
            let made = write(&format!("{API}/playlists"), &body).await?;
            Ok(convert::new_playlist(made))
        })
    }

    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        let (url, body) = (items_address(id), new_songs(songs));
        Box::pin(async move { write::<Value>(&url, &body).await.map(drop) })
    }

    fn playlist_length(&self, id: &str) -> Pending<usize> {
        let url = format!("{}?limit=1", items_address(id));
        Box::pin(async move {
            let page: Page<Value> = read(&url).await?;
            page.total.ok_or(SourceError::Unreadable)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::{Context, Poll, Waker};

    #[test]
    fn a_missing_second_page_fails_the_whole_request() {
        let mut calls = 0;
        let mut request = std::pin::pin!(read_pages(HOST, API.into(), RANKING, async |_| {
            calls += 1;
            if calls == 1 {
                Ok(Page {
                    items: vec![1],
                    next: Some(format!("{API}/next")),
                    total: Some(2),
                })
            } else {
                Err(SourceError::Offline)
            }
        }));
        let mut context = Context::from_waker(Waker::noop());
        assert!(matches!(
            request.as_mut().poll(&mut context),
            Poll::Ready(Err(SourceError::Offline))
        ));
    }

    #[test]
    fn an_empty_page_in_the_middle_never_loops_or_hides_the_rest() {
        let mut request = std::pin::pin!(read_pages(HOST, API.into(), RANKING, async |_| {
            Ok(Page::<u32> {
                items: Vec::new(),
                next: Some(format!("{API}/next")),
                total: Some(2),
            })
        }));
        let mut context = Context::from_waker(Waker::noop());
        assert_eq!(
            request.as_mut().poll(&mut context),
            Poll::Ready(Err(SourceError::Unreadable))
        );
    }

    #[test]
    fn pages_are_joined_until_the_end_or_the_limit() {
        let read = |limit, last: Vec<u32>| {
            let mut calls = 0;
            let mut request = std::pin::pin!(read_pages(HOST, API.into(), limit, async |_| {
                calls += 1;
                let items = if calls == 1 { vec![1, 2] } else { last.clone() };
                Ok(Page {
                    items,
                    next: (calls == 1).then(|| format!("{API}/next")),
                    total: (calls == 1).then_some(4),
                })
            }));
            let mut context = Context::from_waker(Waker::noop());
            match request.as_mut().poll(&mut context) {
                Poll::Ready(answer) => answer,
                Poll::Pending => panic!("nothing waits here"),
            }
        };
        assert_eq!(read(10, vec![3, 4]), Ok((vec![1, 2, 3, 4], Some(4))));
        assert_eq!(read(3, vec![3, 4]), Ok((vec![1, 2, 3], Some(4))));
        // The last page may be empty, for example after something was removed.
        assert_eq!(read(10, vec![]), Ok((vec![1, 2], Some(4))));
    }

    #[test]
    fn playlists_open_without_the_number_of_saved_songs() {
        assert_eq!(favourites_count(Ok(Some(3))), Ok(Some(3)));
        for error in [
            SourceError::Denied,
            SourceError::Failed,
            SourceError::Unreadable,
        ] {
            assert_eq!(favourites_count(Err(error)), Ok(None));
        }
        // These concern the playlists as well.
        for error in [
            SourceError::Reconnect,
            SourceError::Offline,
            SourceError::Busy,
        ] {
            assert_eq!(favourites_count(Err(error)), Err(error));
        }
    }

    #[test]
    fn genres_are_the_only_numbers_made_from_spotify_data() {
        let can = SpotifySource.capabilities();
        assert!(can.genres);
        assert!(!can.analysis && !can.games && !can.online);
    }

    #[test]
    fn a_copy_is_private_and_keeps_the_order_of_the_songs() {
        let body = new_playlist("Mix \"2\"");
        assert_eq!(body["public"], false);
        assert_eq!(body["name"], "Mix \"2\"");
        let song = |id: &str| {
            let json = json!({"id": id, "name": "Demo"});
            Rc::new(convert::track(serde_json::from_value(json).unwrap()))
        };
        assert_eq!(
            new_songs(&[song("b"), song("a")]),
            json!({"uris": ["spotify:track:b", "spotify:track:a"]})
        );
        let items = items_address("a/b");
        assert_eq!(items, "https://api.spotify.com/v1/playlists/a%2Fb/items");
    }

    #[test]
    fn a_local_file_stays_out_of_a_copy_and_a_song_does_not() {
        let obstacle = |song: Value| {
            let song = convert::track(serde_json::from_value(song).unwrap());
            SpotifySource.obstacle(&song)
        };
        let song = json!({"id": "t1", "uri": "spotify:track:t1", "name": "Invented"});
        assert_eq!(obstacle(song), None);
        let file = json!({"uri": "spotify:local:a:b:c:1", "name": "Invented"});
        assert_eq!(obstacle(file), Some(Obstacle::LocalFile));
    }

    #[test]
    fn nothing_is_created_before_the_person_allowed_it() {
        let _alone = session::alone();
        let mut answer = SpotifySource.create_playlist("Mix");
        let mut context = Context::from_waker(Waker::noop());
        let Poll::Ready(answer) = answer.as_mut().poll(&mut context) else {
            panic!("nothing waits here")
        };
        assert_eq!(answer, Err(SourceError::Permission));
        assert!(SpotifySource.capabilities().copies);
    }

    /// Asks for these artists and lists the addresses. Some groups and artists are refused.
    fn ask(ids: &[String], refuses: fn(&str) -> bool) -> (Vec<String>, Result<usize, SourceError>) {
        let asked = std::cell::RefCell::new(Vec::new());
        let answer = |url: String| {
            let refused = refuses(&url);
            asked.borrow_mut().push(url);
            let json = json!({"id": "a1", "name": "Mira Vale"});
            let artist = convert::artist(serde_json::from_value(json).unwrap());
            (!refused).then_some(artist).ok_or(SourceError::Denied)
        };
        let group = async |url| answer(url).map(|artist| vec![artist]);
        let single = async |url| answer(url);
        let found = {
            let mut work = std::pin::pin!(find_artists(ids, group, single));
            let mut context = Context::from_waker(Waker::noop());
            match work.as_mut().poll(&mut context) {
                Poll::Ready(answer) => answer.map(|found| found.len()),
                Poll::Pending => panic!("nothing waits here"),
            }
        };
        (asked.into_inner(), found)
    }

    #[test]
    fn artists_are_asked_for_in_groups_and_only_with_real_ids() {
        let ids: Vec<_> = (0..120).map(|n| format!("a{n}")).collect();
        let (addresses, _) = ask(&ids, |_| false);
        let lengths = addresses.iter().map(|url| url.split("%2C").count());
        assert_eq!(lengths.collect::<Vec<_>>(), [50, 50, 20]);
        // One ID that Spotify does not know the form of would fail its whole group.
        let mixed = ["b1", "", "Mira Vale", "unverified-x", "b2"].map(String::from);
        let expected = "https://api.spotify.com/v1/artists?ids=b1%2Cb2";
        assert_eq!(ask(&mixed, |_| false), (vec![expected.into()], Ok(1)));
        assert_eq!(ask(&mixed[1..4], |_| false), (vec![], Ok(0)));
    }

    #[test]
    fn artists_come_one_by_one_if_spotify_refuses_groups() {
        let ids = ["b1", "b2", "b3"].map(String::from);
        let (asked, found) = ask(&ids, |url| url.contains('?') || url.ends_with("b2"));
        assert_eq!(found, Ok(2));
        assert_eq!(asked.len(), 4);
        assert_eq!(asked[1], "https://api.spotify.com/v1/artists/b1");
        // Nothing at all is a refusal and not three unknown artists.
        assert_eq!(ask(&ids, |_| true).1, Err(SourceError::Denied));
        // Then it stops early, because every question counts.
        let many: Vec<_> = (0..20).map(|n| format!("a{n}")).collect();
        let (asked, found) = ask(&many, |_| true);
        assert_eq!((asked.len(), found), (1 + 3, Err(SourceError::Denied)));
        // Two unknown artists at the top say nothing about the others.
        let late = |url: &str| url.contains('?') || url.ends_with("/a0") || url.ends_with("/a1");
        assert_eq!(ask(&many, late).1, Ok(18));
    }

    #[test]
    fn an_early_end_does_not_make_a_complete_ranking() {
        assert_eq!(ranking_completeness(50, Some(100)), Completeness::Partial);
        assert_eq!(ranking_completeness(50, None), Completeness::Unknown);
        assert_eq!(ranking_completeness(100, None), Completeness::Complete);
        assert_eq!(ranking_completeness(50, Some(50)), Completeness::Complete);
        assert_eq!(ranking_completeness(100, Some(120)), Completeness::Complete);
    }

    #[test]
    fn reading_permission_does_not_grant_storage() {
        let can = SpotifySource.capabilities();
        assert!(can.history);
        assert_eq!(can.storage, analytify_core::StorageRules::default());
        assert_eq!(can.storage.plays, analytify_core::Retention::Denied);
    }

    #[test]
    fn a_part_of_a_list_begins_where_the_known_one_ends() {
        assert_eq!(part_address("a", 50, 0), "a?limit=50");
        assert_eq!(part_address("a", 100, 95), "a?limit=100&offset=95");
    }

    /// Liked songs have no mark, so only a playlist can be the same without a question.
    #[test]
    fn a_mark_that_is_known_saves_every_question() {
        let _alone = session::alone();
        let known = Content {
            mark: Some("v1".into()),
            read: 0.0,
            songs: vec![],
        };
        let ask = |id: &str, mark: Option<&str>| {
            let mut since = SpotifySource.playlist_since(id, &known, mark.map(String::from));
            match since.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                Poll::Ready(since) => since,
                Poll::Pending => panic!("nothing waits here"),
            }
        };
        // Nobody is signed in, so every real question fails.
        let asked = || Err(SourceError::Reconnect);
        assert_eq!(ask("mix", Some("v1")), Ok(Since::Same));
        assert_eq!(ask("mix", None), asked());
        assert_eq!(ask(FAVOURITES, Some("v1")), asked());
    }
}
