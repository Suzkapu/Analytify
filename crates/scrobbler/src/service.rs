use analytify_core::Service;
use serde_json::Value;

/// Only exact names count. A guess could give points for a play from Spotify.
fn named(name: &str) -> Option<Service> {
    Some(match name {
        "youtube music" | "yt music" | "music.youtube.com" => Service::YoutubeMusic,
        "apple music" | "music.apple.com" => Service::AppleMusic,
        "deezer" | "deezer.com" => Service::Deezer,
        "tidal" | "tidal.com" => Service::Tidal,
        "amazon music" | "music.amazon.com" => Service::AmazonMusic,
        "soundcloud" | "soundcloud.com" => Service::Soundcloud,
        "qobuz" | "qobuz.com" => Service::Qobuz,
        "bandcamp" | "bandcamp.com" => Service::Bandcamp,
        _ => return None,
    })
}

/// The service that a listen came from, or `None` if that is not certain.
///
/// The links that ListenBrainz adds to a listen say where a song exists and not where it was
/// played, so they are not read.
pub fn service(info: &Value) -> Option<Service> {
    let word = |field: &str| {
        let text = info[field].as_str().unwrap_or_default();
        text.trim().to_lowercase()
    };
    const TRACES: [&str; 5] = [
        "music_service",
        "music_service_name",
        "media_player",
        "submission_client",
        "origin_url",
    ];
    if TRACES.iter().any(|field| word(field).contains("spotify")) || !word("spotify_id").is_empty()
    {
        return Some(Service::Spotify);
    }
    let mut found = Vec::new();
    for field in ["music_service", "music_service_name"] {
        let name = word(field);
        if !name.is_empty() {
            found.push(named(&name)?);
        }
    }
    // A player can also be a browser, which says nothing about the service.
    found.extend(named(&word("media_player")));
    let first = *found.first()?;
    found.iter().all(|other| *other == first).then_some(first)
}
