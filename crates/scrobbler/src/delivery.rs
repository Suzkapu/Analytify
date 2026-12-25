use crate::{service::service, song};
use analytify_core::{Album, Art, ArtistRef, Moment, Play, PlayTime, SourceId, Track, isrc};
use serde::Deserialize;
use serde_json::Value;
use std::rc::Rc;

/// The most listens in one delivery. ListenBrainz has the same limit.
const MOST: usize = 1000;
/// Before this second there were no scrobblers. ListenBrainz refuses anything older, too.
const FIRST: i64 = 1_033_410_600;
/// How far the clock of a phone may be ahead, in seconds.
const AHEAD: i64 = 300;

/// What arrived in one delivery.
#[derive(Clone, PartialEq, Debug)]
pub struct Delivery {
    pub plays: Vec<Play>,
    /// Entries without a name or with an impossible time.
    pub skipped: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    Unreadable,
    TooMany,
}

#[derive(Deserialize)]
struct Body {
    listen_type: String,
    payload: Vec<Value>,
}

/// Reads what a scrobbler sent. The offset is that of the listener's clock at a time in UTC, in
/// minutes, because scrobblers do not send it.
pub fn read(body: &str, now_ms: i64, offset: impl Fn(i64) -> i16) -> Result<Delivery, Refused> {
    let body: Body = serde_json::from_str(body).map_err(|_| Refused::Unreadable)?;
    let listens = match body.listen_type.as_str() {
        "single" | "import" => body.payload,
        // Nobody knows yet whether the song will be heard. It arrives again if it was.
        "playing_now" => Vec::new(),
        _ => return Err(Refused::Unreadable),
    };
    if listens.len() > MOST {
        return Err(Refused::TooMany);
    }
    let latest = now_ms.div_euclid(1000) + AHEAD;
    let plays: Vec<_> = listens
        .iter()
        .enumerate()
        .filter_map(|(index, listen)| {
            let seconds = listen["listened_at"].as_i64()?;
            if !(FIRST..=latest).contains(&seconds) {
                return None;
            }
            let utc_ms = seconds * 1000;
            let about = &listen["track_metadata"];
            Some(Play {
                source: SourceId::Scrobbler,
                id: format!("{seconds}-{index}"),
                track: Rc::new(track(about)?),
                at: Moment::from_utc(utc_ms, offset(utc_ms)),
                time: PlayTime::Started,
                heard_ms: length(&about["additional_info"], "duration_played"),
                service: service(&about["additional_info"]),
            })
        })
        .collect();
    Ok(Delivery {
        skipped: listens.len() - plays.len(),
        plays,
    })
}

fn word(value: &Value) -> &str {
    value.as_str().unwrap_or_default().trim()
}

/// A length in milliseconds. Some scrobblers only send whole seconds under the shorter name.
fn length(info: &Value, field: &str) -> Option<u32> {
    let exact = info[format!("{field}_ms")].as_u64();
    let ms = exact.or_else(|| info[field].as_u64()?.checked_mul(1000))?;
    ms.try_into().ok()
}

fn track(about: &Value) -> Option<Track> {
    let info = &about["additional_info"];
    let artist = word(&about["artist_name"]);
    let title = word(&about["track_name"]);
    let release = word(&about["release_name"]);
    let id = song::id(artist, title)?;
    Some(Track {
        artists: vec![ArtistRef {
            id: song::artist(artist),
            name: artist.into(),
        }],
        album: Rc::new(Album {
            id: song::id(artist, release).unwrap_or_default(),
            title: release.into(),
            artist: artist.into(),
            released: None,
            total: None,
            art: Art::from_text(if release.is_empty() { title } else { release }),
            url: None,
        }),
        id,
        title: title.into(),
        seconds: length(info, "duration").unwrap_or_default() / 1000,
        explicit: false,
        url: None,
        isrc: isrc(word(&info["isrc"])),
    })
}
