use analytify_core::{
    Art, Artist, Date, Pending, Period, Ranked, Ranking, Source, SourceError, Track,
};
use std::rc::Rc;

/// A song or an artist in a ranking. Both look and behave the same on this screen.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub key: String,
    pub title: String,
    /// The artists of a song. Empty for an artist.
    pub subtitle: String,
    pub album: Option<String>,
    pub art: Art,
    pub url: Option<String>,
}

impl Ranked for Entry {
    fn key(&self) -> &str {
        &self.key
    }
}

impl From<&Track> for Entry {
    fn from(track: &Track) -> Self {
        Self {
            key: track.id.clone(),
            title: track.title.clone(),
            subtitle: track.artist_names(),
            album: Some(track.album.title.clone()),
            art: track.album.art.clone(),
            url: track.url.clone(),
        }
    }
}

impl From<&Artist> for Entry {
    fn from(artist: &Artist) -> Self {
        Self {
            key: artist.id.clone(),
            title: artist.name.clone(),
            subtitle: String::new(),
            album: None,
            art: artist.art.clone(),
            url: artist.url.clone(),
        }
    }
}

fn convert<T>(ranking: Ranking<T>) -> Ranking<Entry>
where
    for<'a> Entry: From<&'a T>,
{
    Ranking {
        period: ranking.period,
        captured: ranking.captured,
        source: ranking.source,
        completeness: ranking.completeness,
        basis: ranking.basis,
        entries: ranking
            .entries
            .iter()
            .map(|entry| Rc::new(Entry::from(&**entry)))
            .collect(),
    }
}

/// Loads the rankings of several days in the given order.
pub fn load(
    source: &Source,
    artists: bool,
    period: Period,
    dates: Vec<Date>,
) -> Pending<Vec<Ranking<Entry>>> {
    let source = source.clone();
    Box::pin(async move {
        let mut rankings = Vec::with_capacity(dates.len());
        for date in dates {
            rankings.push(if artists {
                convert(source.top_artists(period, date).await?)
            } else {
                convert(source.top_songs(period, date).await?)
            });
        }
        Ok::<_, SourceError>(rankings)
    })
}
