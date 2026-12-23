use crate::{
    convert::{self, Page},
    http::{encode, get},
    session::access_token,
};
use analytify_core::{
    Art, Artist, Capabilities, Date, MusicSource, Owner, Pending, Period, PlayLog, Playlist,
    PlaylistSong, Ranking, SourceError, Track, ready,
};
use analytify_platform as platform;
use serde::{Deserialize, de::DeserializeOwned};
use std::rc::Rc;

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

/// Follows the pages until the end or until there are enough entries.
async fn read_all<T: DeserializeOwned>(first: String, limit: usize) -> Result<Vec<T>, SourceError> {
    let mut items = Vec::new();
    let mut next = Some(first);
    while let Some(url) = next.filter(|_| items.len() < limit) {
        // The token only ever goes to Spotify's own API.
        if !url.starts_with("https://api.spotify.com/") {
            return Err(SourceError::Denied);
        }
        let page: Page<T> = read(&url).await?;
        items.extend(page.items);
        next = page.next;
    }
    items.truncate(limit);
    Ok(items)
}

fn top_address(kind: &str, period: Period) -> String {
    let range = match period {
        Period::FourWeeks => "short_term",
        Period::SixMonths => "medium_term",
        Period::OneYear => "long_term",
    };
    format!("{API}/top/{kind}?time_range={range}&limit=50")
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
            saved_rankings: false,
            analysis: false,
            online: false,
        }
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
        Box::pin(async move {
            let items = read_all(top_address("tracks", period), RANKING).await?;
            let entries = items.into_iter().map(convert::track).map(Rc::new).collect();
            Ok(Ranking {
                period,
                date,
                entries,
            })
        })
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        if let Err(answer) = self.check_day(date) {
            return answer;
        }
        Box::pin(async move {
            let items = read_all(top_address("artists", period), RANKING).await?;
            let entries = items
                .into_iter()
                .map(convert::artist)
                .map(Rc::new)
                .collect();
            Ok(Ranking {
                period,
                date,
                entries,
            })
        })
    }

    fn plays(&self) -> Pending<PlayLog> {
        Box::pin(async {
            // Spotify returns the last 50 plays and nothing before that.
            let page: Page<convert::PlayJson> =
                read(&format!("{API}/player/recently-played?limit=50")).await?;
            let plays: Vec<_> = page
                .items
                .into_iter()
                .filter_map(|p| convert::play(p, platform::local_moment))
                .collect();
            Ok(PlayLog {
                since: plays.last().map(|p| p.at.date),
                plays,
                gaps: Vec::new(),
                updated: platform::now(),
            })
        })
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        #[derive(Deserialize)]
        struct Me {
            id: String,
        }
        #[derive(Deserialize)]
        struct Saved {
            total: Option<u32>,
        }
        Box::pin(async {
            let me: Me = read(API).await?;
            let saved: Saved = read(&format!("{API}/tracks?limit=1")).await?;
            let mut lists = vec![Playlist {
                id: FAVOURITES.into(),
                name: "Lieblingssongs".into(),
                owner: Owner::Me,
                count: saved.total,
                favourites: true,
                art: Art::from_text(FAVOURITES),
                url: Some("https://open.spotify.com/collection/tracks".into()),
            }];
            let items = read_all(format!("{API}/playlists?limit=50"), usize::MAX).await?;
            lists.extend(items.into_iter().map(|p| convert::playlist(p, &me.id)));
            Ok(lists)
        })
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        let url = if id == FAVOURITES {
            format!("{API}/tracks?limit=50")
        } else {
            let id = encode(id);
            format!("https://api.spotify.com/v1/playlists/{id}/items?limit=100")
        };
        Box::pin(async move {
            let items = read_all(url, usize::MAX).await?;
            Ok(items
                .into_iter()
                .filter_map(convert::playlist_song)
                .collect())
        })
    }
}
