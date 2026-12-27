//! Spotify's answers and how they become our own types. Missing and empty fields never fail a whole
//! list.

use analytify_core::{
    Album, Art, Artist, ArtistRef, Date, Moment, NewPlaylist, Obstacle, Owner, Play, PlayLog,
    PlayTime, Playlist, PlaylistSong, Service, SourceId, Track, UNVERIFIED, is_verified, isrc,
};
use serde::{Deserialize, Deserializer};
use std::rc::Rc;

/// `#[serde(default)]` alone only covers a missing field, not one that is `null`.
fn or_default<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(
    from: D,
) -> Result<T, D::Error> {
    Option::deserialize(from).map(Option::unwrap_or_default)
}

/// Leaves out entries that are `null`, but not the ones that nobody expected.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(from: D) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Option<T>>::deserialize(from)?;
    Ok(entries.into_iter().flatten().collect())
}

/// Like `present`, and the whole list can be `null` too.
fn any_present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    from: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Option::<Vec<Option<T>>>::deserialize(from)?;
    Ok(entries.into_iter().flatten().flatten().collect())
}

#[derive(Deserialize)]
#[serde(bound = "T: Deserialize<'de>")]
pub struct Page<T> {
    #[serde(deserialize_with = "present")]
    pub items: Vec<T>,
    pub next: Option<String>,
    pub total: Option<usize>,
}

#[derive(Deserialize, Default)]
struct Links {
    spotify: Option<String>,
}

#[derive(Deserialize)]
struct Codes {
    isrc: Option<String>,
}

#[derive(Deserialize)]
struct Image {
    #[serde(default, deserialize_with = "or_default")]
    url: String,
    width: Option<u32>,
}

#[derive(Deserialize)]
pub struct ArtistJson {
    id: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    name: String,
    #[serde(default, deserialize_with = "or_default")]
    external_urls: Links,
    #[serde(default, deserialize_with = "any_present")]
    images: Vec<Image>,
    /// Spotify still sends this for top artists, but no longer documents it.
    genres: Option<Vec<Option<String>>>,
}

#[derive(Deserialize)]
struct AlbumJson {
    id: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    name: String,
    #[serde(default, deserialize_with = "any_present")]
    artists: Vec<ArtistJson>,
    release_date: Option<String>,
    total_tracks: Option<u32>,
    #[serde(default, deserialize_with = "any_present")]
    images: Vec<Image>,
    #[serde(default, deserialize_with = "or_default")]
    external_urls: Links,
}

#[derive(Deserialize)]
pub struct TrackJson {
    id: Option<String>,
    uri: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    name: String,
    #[serde(default, deserialize_with = "any_present")]
    artists: Vec<ArtistJson>,
    album: Option<AlbumJson>,
    #[serde(default, deserialize_with = "or_default")]
    duration_ms: u32,
    #[serde(default, deserialize_with = "or_default")]
    explicit: bool,
    #[serde(default, deserialize_with = "or_default")]
    external_urls: Links,
    /// Deprecated, so it may disappear.
    external_ids: Option<Codes>,
}

#[derive(Deserialize)]
pub struct PlayJson {
    track: Option<TrackJson>,
    played_at: String,
}

#[derive(Deserialize)]
struct UserJson {
    id: Option<String>,
    display_name: Option<String>,
}

#[derive(Deserialize)]
struct Total {
    total: Option<u32>,
}

#[derive(Deserialize)]
pub struct PlaylistJson {
    id: String,
    #[serde(default, deserialize_with = "or_default")]
    name: String,
    owner: Option<UserJson>,
    /// Another one after every change to the songs.
    snapshot_id: Option<String>,
    items: Option<Total>,
    /// The name before February 2026. Spotify may send both, so this can't be an alias.
    tracks: Option<Total>,
    #[serde(default, deserialize_with = "any_present")]
    images: Vec<Image>,
    #[serde(default, deserialize_with = "or_default")]
    external_urls: Links,
}

#[derive(Deserialize)]
pub struct PlaylistItemJson {
    added_at: Option<String>,
    /// `null` if it is gone.
    item: Option<TrackJson>,
    /// The name before February 2026, and still the one in saved songs. Spotify may send both, so
    /// this can't be an alias.
    track: Option<TrackJson>,
}

/// Only links to Spotify itself are ever offered.
fn link(links: Links) -> Option<String> {
    links
        .spotify
        .filter(|url| url.starts_with("https://open.spotify.com/"))
}

/// Picks the smallest picture that still looks sharp in a tile.
fn art(images: Vec<Image>, name: &str) -> Art {
    let mut images: Vec<_> = images
        .into_iter()
        .filter(|i| i.url.starts_with("https://"))
        .collect();
    images.sort_by_key(|i| i.width.unwrap_or(u32::MAX));
    let at = images
        .iter()
        .position(|i| i.width.unwrap_or(u32::MAX) >= 300);
    let image = at
        .map(|at| images.swap_remove(at))
        .or_else(|| images.pop())
        .map(|i| i.url);
    Art {
        image,
        ..Art::from_text(name)
    }
}

pub fn artist(json: ArtistJson) -> Artist {
    Artist {
        id: json
            .id
            .unwrap_or_else(|| format!("{UNVERIFIED}{}", json.name)),
        art: art(json.images, &json.name),
        name: json.name,
        genres: json.genres.map(|all| all.into_iter().flatten().collect()),
        url: link(json.external_urls),
    }
}

#[derive(Deserialize)]
pub struct ArtistsJson {
    /// `null` for everyone Spotify does not know.
    #[serde(deserialize_with = "present")]
    artists: Vec<ArtistJson>,
}

pub fn artists(json: ArtistsJson) -> Vec<Artist> {
    json.artists.into_iter().map(artist).collect()
}

const LOCAL_FILE: &str = "spotify:local:";
const EPISODE: &str = "spotify:episode:";

/// Why Spotify does not take this into another playlist, see `song_id`.
pub fn obstacle(id: &str) -> Option<Obstacle> {
    if id.starts_with(LOCAL_FILE) {
        Some(Obstacle::LocalFile)
    } else if id.starts_with(EPISODE) {
        Some(Obstacle::Podcast)
    } else if !is_verified(id) || id.contains(':') {
        Some(Obstacle::Unidentified)
    } else {
        None
    }
}

/// The ID of a song, whichever way Spotify wrote it this time. Local files have no ID and keep
/// their address. Podcasts keep it too, because their ID alone looks like the one of a song.
fn song_id(json: &TrackJson) -> Option<String> {
    if let Some(uri) = json.uri.as_deref().filter(|uri| uri.starts_with(EPISODE)) {
        return Some(uri.into());
    }
    let from_uri = |uri: &str| match uri.strip_prefix("spotify:track:") {
        Some("") => None,
        Some(id) => Some(id.to_string()),
        None => Some(uri.to_string()),
    };
    let from_page = |url: &str| {
        let path = url.strip_prefix("https://open.spotify.com/")?;
        // A language can come first, as in `intl-de/track/…`.
        let (_, rest) = path.split_once("track/")?;
        let id = rest.split(['?', '/', '#']).next()?;
        (!id.is_empty()).then(|| id.to_string())
    };
    let id = json.id.clone().filter(|id| !id.is_empty());
    id.or_else(|| from_uri(json.uri.as_deref()?))
        .or_else(|| from_page(json.external_urls.spotify.as_deref()?))
}

pub fn track(json: TrackJson) -> Track {
    let id = song_id(&json);
    let artists: Vec<_> = json
        .artists
        .into_iter()
        .filter(|a| !a.name.is_empty())
        .map(|a| ArtistRef {
            // Without the mark a name could pass for an ID.
            id: a.id.unwrap_or_else(|| format!("{UNVERIFIED}{}", a.name)),
            name: a.name,
        })
        .collect();
    let album = json.album.map_or_else(
        || Album {
            id: String::new(),
            title: String::new(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::from_text(&json.name),
            url: None,
        },
        |album| Album {
            id: album.id.unwrap_or_else(|| album.name.clone()),
            art: art(album.images, &album.name),
            title: album.name,
            artist: album
                .artists
                .into_iter()
                .next()
                .map(|a| a.name)
                .unwrap_or_default(),
            released: album.release_date.as_deref().and_then(Date::parse),
            total: album.total_tracks,
            url: link(album.external_urls),
        },
    );
    Track {
        id: id.unwrap_or_else(|| format!("{UNVERIFIED}{}", json.name)),
        title: json.name,
        artists,
        album: Rc::new(album),
        seconds: json.duration_ms / 1000,
        explicit: json.explicit,
        url: link(json.external_urls),
        isrc: json.external_ids.and_then(|codes| isrc(&codes.isrc?)),
    }
}

/// `batch` names this delivery. The local IDs come from it, independently of the source timestamp.
pub fn play_log(
    items: Vec<PlayJson>,
    batch: &str,
    now: Moment,
    local: impl Fn(&str) -> Option<Moment>,
) -> PlayLog {
    let plays = items
        .into_iter()
        .enumerate()
        .filter_map(|(index, json)| {
            let id = format!("{batch}-{index}");
            let mut song = track(json.track?);
            if !is_verified(&song.id) {
                // A title alone cannot identify a recording across deliveries.
                song.id = format!("{UNVERIFIED}{id}");
            }
            Some(Play {
                source: SourceId::Spotify,
                at: local(&json.played_at)?,
                track: Rc::new(song),
                id,
                time: PlayTime::Unknown,
                heard_ms: None,
                service: Some(Service::Spotify),
            })
        })
        .collect();
    // A window of recent plays does not establish uninterrupted coverage.
    PlayLog::new(plays, Vec::new(), now)
}

pub fn playlist(json: PlaylistJson, me: &str) -> Playlist {
    let owner = match json.owner {
        Some(owner) if owner.id.as_deref() != Some(me) => Owner::Other(
            owner
                .display_name
                .or(owner.id)
                .unwrap_or_else(|| "Spotify".into()),
        ),
        _ => Owner::Me,
    };
    Playlist {
        art: art(json.images, &json.name),
        id: json.id,
        name: json.name,
        owner,
        count: json.items.or(json.tracks).and_then(|i| i.total),
        favourites: false,
        mark: json.snapshot_id,
        url: link(json.external_urls),
    }
}

#[derive(Deserialize)]
pub struct NewPlaylistJson {
    id: String,
    #[serde(default, deserialize_with = "or_default")]
    external_urls: Links,
}

pub fn new_playlist(json: NewPlaylistJson) -> NewPlaylist {
    NewPlaylist {
        id: json.id,
        url: link(json.external_urls),
    }
}

/// `None` for entries that are no longer available.
pub fn playlist_song(json: PlaylistItemJson) -> Option<PlaylistSong> {
    Some(PlaylistSong {
        track: Rc::new(track(json.item.or(json.track)?)),
        added: json.added_at.as_deref().and_then(Date::parse),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // All names and IDs are invented. Real Spotify content must not end up in this repository.
    const TRACK: &str = r#"{
        "id": "t1", "name": "Uferlicht", "duration_ms": 187900, "explicit": true,
        "artists": [{"id": "a1", "name": "Mira Vale"}, {"id": "a2", "name": "Juno Falk"}],
        "external_urls": {"spotify": "https://open.spotify.com/track/t1"},
        "album": {"id": "b1", "name": "Ufer", "release_date": "2024-03", "total_tracks": 9,
            "artists": [{"id": "a1", "name": "Mira Vale"}],
            "images": [{"url": "https://i.example/640", "width": 640},
                {"url": "https://i.example/300", "width": 300},
                {"url": "https://i.example/64", "width": 64}]}
    }"#;

    #[test]
    fn reads_a_complete_track() {
        let track = track(serde_json::from_str(TRACK).unwrap());
        assert_eq!(track.artist_names(), "Mira Vale, Juno Falk");
        assert_eq!((track.seconds, track.explicit), (187, true));
        assert_eq!(track.album.released, Date::parse("2024-03-01"));
        assert_eq!(
            track.album.art.image.as_deref(),
            Some("https://i.example/300")
        );
        assert_eq!(
            track.url.as_deref(),
            Some("https://open.spotify.com/track/t1")
        );
    }

    #[test]
    fn the_code_of_a_recording_is_read_if_there_is_a_usable_one() {
        let code = |field: &str| {
            let json = format!(r#"{{"name": "Demo"{field}}}"#);
            track(serde_json::from_str(&json).unwrap()).isrc
        };
        let sent = code(r#", "external_ids": {"isrc": "at-x01-26-00001", "ean": "1"}"#);
        assert_eq!(sent.as_deref(), Some("ATX012600001"));
        // Spotify calls the field deprecated, so it can be gone any day.
        for missing in ["", r#", "external_ids": null"#, r#", "external_ids": {}"#] {
            assert_eq!(code(missing), None, "{missing}");
        }
        assert_eq!(code(r#", "external_ids": {"isrc": "none"}"#), None);
    }

    #[test]
    fn foreign_links_and_missing_fields_are_tolerated() {
        let json = r#"{"name": "Demo", "uri": "spotify:local:demo",
            "external_urls": {"spotify": "https://evil.example/"}}"#;
        let track = track(serde_json::from_str(json).unwrap());
        assert_eq!(track.id, "spotify:local:demo");
        assert_eq!(track.url, None);
        assert_eq!(track.album.art.image, None);
    }

    #[test]
    fn playlists_read_the_old_and_the_new_field_names() {
        for (field, entry) in [("items", "item"), ("tracks", "track")] {
            let json = format!(
                r#"{{"id": "p", "name": "Mix", "owner": {{"id": "me"}}, "{field}": {{"total": 3}}}}"#
            );
            let list = playlist(serde_json::from_str(&json).unwrap(), "me");
            assert_eq!((list.count, list.owner), (Some(3), Owner::Me));
            let json = format!(r#"{{"added_at": "2026-05-01T08:00:00Z", "{entry}": {TRACK}}}"#);
            let song = playlist_song(serde_json::from_str(&json).unwrap()).unwrap();
            assert_eq!(song.added, Date::parse("2026-05-01"));
        }
        let gone = r#"{"added_at": null, "item": null}"#;
        assert!(playlist_song(serde_json::from_str(gone).unwrap()).is_none());
    }

    #[test]
    fn artists_that_spotify_does_not_know_are_left_out() {
        let json = r#"{"artists": [null, {"id": "a1", "name": "Mira Vale",
            "images": [{"url": "https://i.example/320", "width": 320, "height": 320}],
            "external_urls": {"spotify": "https://open.spotify.com/artist/a1"}}]}"#;
        let found = artists(serde_json::from_str(json).unwrap());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].art.image.as_deref(), Some("https://i.example/320"));
        assert!(found[0].url.is_some());
    }

    /// Spotify still sends genres but no longer documents them, so the field can be gone any day.
    #[test]
    fn genres_that_spotify_leaves_out_are_unknown_and_not_empty() {
        let genres = |field: &str| {
            let json = format!(r#"{{"id": "a1", "name": "Mira Vale"{field}}}"#);
            artist(serde_json::from_str(&json).unwrap()).genres
        };
        let sent = genres(r#", "genres": ["dream pop", null, "indie"]"#);
        assert_eq!(sent, Some(vec!["dream pop".into(), "indie".into()]));
        assert_eq!(genres(r#", "genres": []"#), Some(vec![]));
        for missing in ["", r#", "genres": null"#] {
            assert_eq!(genres(missing), None, "{missing}");
        }
    }

    #[test]
    fn playlists_open_while_spotify_sends_both_field_names() {
        let json = r#"{"id": "p", "name": "Mix", "snapshot_id": "v1", "items": {"total": 3},
            "tracks": {"total": 3}}"#;
        let list = playlist(serde_json::from_str(json).unwrap(), "me");
        assert_eq!(list.count, Some(3));
        assert_eq!(list.mark.as_deref(), Some("v1"));
        let songs = [
            format!(r#""item": {TRACK}, "track": {TRACK}"#),
            format!(r#""track": {TRACK}, "item": {TRACK}"#),
            format!(r#""item": null, "track": {TRACK}"#),
        ];
        for fields in songs {
            let song = playlist_song(serde_json::from_str(&format!("{{{fields}}}")).unwrap());
            assert_eq!(song.unwrap().track.id, "t1", "{fields}");
        }
    }

    /// Spotify documents which fields can be missing, not which ones can be `null`.
    #[test]
    fn an_empty_field_never_closes_a_whole_list() {
        let json = r#"{"items": [{"added_at": null, "item": {"id": null, "name": "Demo",
            "uri": "spotify:local:demo", "duration_ms": null, "explicit": null,
            "external_urls": null, "external_ids": null,
            "artists": [null, {"id": null, "name": null, "external_urls": null}],
            "album": {"id": null, "name": null, "artists": null, "release_date": null,
                "images": [null, {"url": null}], "external_urls": null}}}], "next": null}"#;
        let page: Page<PlaylistItemJson> = serde_json::from_str(json).unwrap();
        let song = playlist_song(page.items.into_iter().next().unwrap()).unwrap();
        assert_eq!(song.track.id, "spotify:local:demo");
        assert_eq!((song.track.seconds, song.track.explicit), (0, false));
        assert_eq!(
            (song.track.url.as_ref(), song.track.artists.len()),
            (None, 0)
        );

        let json = r#"{"id": "p", "name": null, "owner": null, "images": null,
            "external_urls": null, "items": null, "tracks": null}"#;
        let list = playlist(serde_json::from_str(json).unwrap(), "me");
        assert_eq!((list.name.as_str(), list.count), ("", None));
    }

    #[test]
    fn an_empty_entry_is_left_out_and_a_strange_one_is_not_hidden() {
        let read = |items: &str| {
            serde_json::from_str::<Page<PlaylistJson>>(&format!(r#"{{"items": {items}}}"#))
        };
        let page = read(r#"[null, {"id": "p", "name": "Mix"}, null]"#).unwrap();
        assert_eq!(page.items.len(), 1);
        for strange in ["null", r#"[{"name": "Mix"}]"#, "[3]"] {
            assert!(read(strange).is_err(), "{strange}");
        }
    }

    #[test]
    fn a_new_playlist_only_links_to_spotify() {
        let made = |url: &str| {
            let json = format!(r#"{{"id": "p", "external_urls": {{"spotify": "{url}"}}}}"#);
            new_playlist(serde_json::from_str(&json).unwrap())
        };
        let address = "https://open.spotify.com/playlist/p";
        assert_eq!(made(address).url.as_deref(), Some(address));
        assert_eq!(made("https://evil.example/").url, None);
        assert_eq!(made(address).id, "p");
    }

    #[test]
    fn two_plays_in_the_same_second_keep_distinct_instants() {
        let at = |stamp| analytify_platform::local_moment(stamp).unwrap();
        let first = at("2026-05-14T08:30:00.123Z");
        let second = at("2026-05-14T08:30:00.124Z");
        assert_eq!(first.clock(), second.clock());
        assert!(first < second);
    }

    #[test]
    fn a_song_keeps_its_id_however_spotify_writes_it() {
        let id = |fields: &str| {
            let json = format!(r#"{{"name": "Demo"{fields}}}"#);
            track(serde_json::from_str(&json).unwrap()).id
        };
        let page = |url: &str| format!(r#", "external_urls": {{"spotify": "{url}"}}"#);
        assert_eq!(id(r#", "id": "t1""#), "t1");
        assert_eq!(id(r#", "uri": "spotify:track:t1""#), "t1");
        assert_eq!(id(&page("https://open.spotify.com/track/t1")), "t1");
        assert_eq!(
            id(&page("https://open.spotify.com/intl-de/track/t1?si=x")),
            "t1"
        );
        // Files on someone's computer only have their address.
        assert_eq!(id(r#", "uri": "spotify:local:demo""#), "spotify:local:demo");
        for other in [
            "",
            r#", "uri": "spotify:track:""#,
            &page("https://open.spotify.com/album/t1"),
        ] {
            assert!(!analytify_core::is_verified(&id(other)), "{other}");
        }
    }

    #[test]
    fn only_songs_with_an_id_go_into_a_copy() {
        let obstacle = |fields: &str| {
            let json = format!(r#"{{"name": "Demo"{fields}}}"#);
            obstacle(&track(serde_json::from_str(&json).unwrap()).id)
        };
        assert_eq!(obstacle(r#", "id": "t1", "uri": "spotify:track:t1""#), None);
        let local = r#", "uri": "spotify:local:demo""#;
        assert_eq!(obstacle(local), Some(Obstacle::LocalFile));
        let episode = r#", "id": "e1", "uri": "spotify:episode:e1""#;
        assert_eq!(obstacle(episode), Some(Obstacle::Podcast));
        let other = r#", "uri": "spotify:something:x""#;
        assert_eq!(obstacle(other), Some(Obstacle::Unidentified));
        assert_eq!(obstacle(""), Some(Obstacle::Unidentified));
    }

    fn play_log(items: Vec<PlayJson>) -> PlayLog {
        let now = Moment::new(Date::new(2026, 5, 14), 12, 0);
        super::play_log(items, "batch", now, analytify_platform::local_moment)
    }

    #[test]
    fn a_retry_preserves_other_times_and_other_songs() {
        let item = |time: &str, id: &str| {
            let json = format!(
                r#"{{"played_at": "2026-05-14T08:30:00.{time}Z", "track": {{"id":"{id}","name":"Demo"}}}}"#
            );
            serde_json::from_str(&json).unwrap()
        };
        let log = play_log(vec![
            item("124", "a"),
            item("123", "a"),
            item("123", "b"),
            item("124", "a"),
        ]);
        assert_eq!(log.plays.len(), 3);
        assert_ne!(log.plays[0].id, log.plays[1].id);
        assert_eq!(log.plays[0].at.utc_ms - log.plays[1].at.utc_ms, 1);
        assert_eq!(log.plays[2].track.id, "b");
    }

    #[test]
    fn plays_without_an_id_keep_their_verified_link_and_never_merge_by_title() {
        let item = |links: &str| {
            let json = format!(
                r#"{{"played_at":"2026-05-14T08:30:00Z","track":{{"name":"Demo","external_urls":{links}}}}}"#
            );
            serde_json::from_str(&json).unwrap()
        };
        let address = r#"{"spotify":"https://open.spotify.com/track/t1"}"#;
        let log = play_log(vec![item(address), item(address), item("{}"), item("{}")]);
        assert_eq!(log.plays.len(), 3);
        let first = &log.plays[0].track;
        assert_eq!(first.id, "t1");
        let page = Some("https://open.spotify.com/track/t1");
        assert_eq!(first.url.as_deref(), page);
    }

    #[test]
    fn a_play_has_a_local_id_separate_from_its_source_timestamp() {
        let json = format!(r#"{{"played_at": "2026-05-14T08:30:00.123Z", "track": {TRACK}}}"#);
        let log = play_log(vec![serde_json::from_str(&json).unwrap()]);
        let play = &log.plays[0];
        assert_ne!(play.id, "2026-05-14T08:30:00.123Z");
        assert_eq!(play.at.utc_ms, 1_778_747_400_123);
        assert_eq!(play.source, SourceId::Spotify);
        assert!(log.coverage.is_empty());
    }
}
