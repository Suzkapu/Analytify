//! Spotify's answers and how they become our own types. Missing fields never fail a whole list.

use analytify_core::{
    Album, Art, Artist, ArtistRef, Date, Moment, Owner, Play, Playlist, PlaylistSong, Track,
};
use serde::Deserialize;
use std::rc::Rc;

#[derive(Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

#[derive(Deserialize, Default)]
struct Links {
    spotify: Option<String>,
}

#[derive(Deserialize)]
struct Image {
    url: String,
    width: Option<u32>,
}

#[derive(Deserialize)]
pub struct ArtistJson {
    id: Option<String>,
    name: String,
    #[serde(default)]
    external_urls: Links,
    images: Option<Vec<Image>>,
}

#[derive(Deserialize)]
struct AlbumJson {
    id: Option<String>,
    name: String,
    #[serde(default)]
    artists: Vec<ArtistJson>,
    release_date: Option<String>,
    total_tracks: Option<u32>,
    images: Option<Vec<Image>>,
    #[serde(default)]
    external_urls: Links,
}

#[derive(Deserialize)]
pub struct TrackJson {
    id: Option<String>,
    uri: Option<String>,
    name: String,
    #[serde(default)]
    artists: Vec<ArtistJson>,
    album: Option<AlbumJson>,
    #[serde(default)]
    duration_ms: u32,
    #[serde(default)]
    explicit: bool,
    #[serde(default)]
    external_urls: Links,
}

#[derive(Deserialize)]
pub struct PlayJson {
    track: TrackJson,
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
    name: String,
    owner: Option<UserJson>,
    /// Called `tracks` before February 2026.
    #[serde(alias = "tracks")]
    items: Option<Total>,
    images: Option<Vec<Image>>,
    #[serde(default)]
    external_urls: Links,
}

#[derive(Deserialize)]
pub struct PlaylistItemJson {
    added_at: Option<String>,
    /// Called `track` before February 2026, and still in saved songs. `null` if it is gone.
    #[serde(alias = "track")]
    item: Option<TrackJson>,
}

/// Only links to Spotify itself are ever offered.
fn link(links: Links) -> Option<String> {
    links
        .spotify
        .filter(|url| url.starts_with("https://open.spotify.com/"))
}

/// Picks the smallest picture that still looks sharp in a tile.
fn art(images: Option<Vec<Image>>, name: &str) -> Art {
    let mut images: Vec<_> = images
        .unwrap_or_default()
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
        id: json.id.unwrap_or_else(|| json.name.clone()),
        art: art(json.images, &json.name),
        name: json.name,
        // Spotify no longer returns genres.
        genres: None,
        url: link(json.external_urls),
    }
}

pub fn track(json: TrackJson) -> Track {
    let artists: Vec<_> = json
        .artists
        .into_iter()
        .map(|a| ArtistRef {
            id: a.id.unwrap_or_else(|| a.name.clone()),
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
        // Local files have no ID, but every entry has an address.
        id: json.id.or(json.uri).unwrap_or_else(|| json.name.clone()),
        title: json.name,
        artists,
        album: Rc::new(album),
        seconds: json.duration_ms / 1000,
        explicit: json.explicit,
        url: link(json.external_urls),
    }
}

pub fn play(json: PlayJson, local: impl Fn(&str) -> Option<Moment>) -> Option<Play> {
    Some(Play {
        at: local(&json.played_at)?,
        track: Rc::new(track(json.track)),
        id: json.played_at,
    })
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
        count: json.items.and_then(|i| i.total),
        favourites: false,
        url: link(json.external_urls),
    }
}

/// `None` for entries that are no longer available.
pub fn playlist_song(json: PlaylistItemJson) -> Option<PlaylistSong> {
    Some(PlaylistSong {
        track: Rc::new(track(json.item?)),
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
    fn a_play_keeps_its_own_time_as_identity() {
        let json = format!(r#"{{"played_at": "2026-05-14T08:30:00.123Z", "track": {TRACK}}}"#);
        let play = play(
            serde_json::from_str(&json).unwrap(),
            analytify_platform::local_moment,
        )
        .unwrap();
        assert_eq!(play.id, "2026-05-14T08:30:00.123Z");
        assert_eq!(play.at.clock(), "08:30");
    }
}
