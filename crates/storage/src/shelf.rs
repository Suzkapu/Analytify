//! The last answers of a source, so that the app can show them at once the next time. Each new answer
//! takes the place of the one before, so no history grows here. That is the task of `Library`.
//!
//! Nobody misses anything if this is gone. So whatever can't be read or saved is simply not there.

use crate::{
    AlbumRecord, ArtistRecord, Change, CoverageRecord, Engine, Item, List, PlayRecord,
    RankingRecord, SongRecord, Stamp, StoreError, key, record,
};
use analytify_core::{
    Account, Album, Answer, Art, Artist, Content, Coverage, Date, Finding, Owner, Play, PlayLog,
    Playlist, PlaylistSong, Putting, Question, Ranking, Shelf, SourceId, Track,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, rc::Rc};

/// Songs in their order. Each album is written once.
#[derive(Default, Serialize, Deserialize)]
struct Songs {
    songs: Vec<SongRecord>,
    /// For every song the place of its album in `albums`.
    places: Vec<Option<usize>>,
    albums: Vec<AlbumRecord>,
}

impl Songs {
    fn of<'a>(tracks: impl Iterator<Item = &'a Rc<Track>>) -> Self {
        let mut all = Self::default();
        let mut known: HashMap<String, Vec<usize>> = HashMap::new();
        for track in tracks {
            let mut place = None;
            for item in record::describe_song(track) {
                match item {
                    Item::Song(song) => all.songs.push(song),
                    Item::Album(album) => {
                        // Without a real ID two albums can share one.
                        let places = known.entry(album.id.clone()).or_default();
                        let same = places.iter().find(|&&at| all.albums[at] == album);
                        place = Some(*same.unwrap_or(&all.albums.len()));
                        if place == Some(all.albums.len()) {
                            places.push(all.albums.len());
                            all.albums.push(album);
                        }
                    }
                    Item::Artist(_) => {}
                }
            }
            all.places.push(place);
        }
        all
    }

    fn tracks(self) -> Option<Vec<Rc<Track>>> {
        let shared: Vec<Rc<Album>> = self
            .albums
            .into_iter()
            .map(|album| record::track(SongRecord::default(), Some(album)).album)
            .collect();
        if self.songs.len() != self.places.len() {
            return None;
        }
        let track = |(song, place): (SongRecord, Option<usize>)| {
            let mut track = record::track(song, None);
            if let Some(place) = place {
                track.album = shared.get(place)?.clone();
            }
            Some(Rc::new(track))
        };
        self.songs.into_iter().zip(self.places).map(track).collect()
    }
}

#[derive(Serialize, Deserialize)]
struct PlaylistRecord {
    id: String,
    name: String,
    /// `None` for the own ones.
    owner: Option<String>,
    shared: bool,
    count: Option<u32>,
    favourites: bool,
    mark: Option<String>,
    picture: Option<String>,
    /// The number of the placeholder.
    seed: u32,
    url: Option<String>,
}

impl From<&Playlist> for PlaylistRecord {
    fn from(list: &Playlist) -> Self {
        Self {
            id: list.id.clone(),
            name: list.name.clone(),
            owner: match &list.owner {
                Owner::Me => None,
                Owner::Other(name) | Owner::SharedBy(name) => Some(name.clone()),
            },
            shared: matches!(list.owner, Owner::SharedBy(_)),
            count: list.count,
            favourites: list.favourites,
            mark: list.mark.clone(),
            picture: list.art.image.clone(),
            seed: list.art.seed,
            url: list.url.clone(),
        }
    }
}

impl From<PlaylistRecord> for Playlist {
    fn from(list: PlaylistRecord) -> Self {
        Self {
            art: Art {
                image: list.picture,
                seed: list.seed,
            },
            id: list.id,
            name: list.name,
            owner: match list.owner {
                None => Owner::Me,
                Some(name) if list.shared => Owner::SharedBy(name),
                Some(name) => Owner::Other(name),
            },
            count: list.count,
            favourites: list.favourites,
            mark: list.mark,
            url: list.url,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum AnswerRecord {
    TopSongs {
        ranking: RankingRecord,
        songs: Songs,
    },
    TopArtists {
        ranking: RankingRecord,
        artists: Vec<ArtistRecord>,
    },
    Plays {
        /// The local ID of every play.
        ids: Vec<String>,
        plays: Vec<PlayRecord>,
        songs: Songs,
        coverage: Vec<CoverageRecord>,
        updated: Stamp,
    },
    Playlists {
        lists: Vec<PlaylistRecord>,
    },
    Content {
        mark: Option<String>,
        read: f64,
        added: Vec<Option<String>>,
        songs: Songs,
    },
    Artist {
        artist: Option<ArtistRecord>,
    },
}

#[derive(Serialize, Deserialize)]
struct Kept {
    at: f64,
    answer: AnswerRecord,
}

fn artist_record(artist: &Artist) -> Option<ArtistRecord> {
    match record::describe_artist(artist) {
        Item::Artist(artist) => Some(artist),
        _ => None,
    }
}

fn ranking_record<T>(list: List, ranking: &Ranking<T>) -> RankingRecord {
    RankingRecord {
        list: record::list_name(list).into(),
        period: record::period_name(ranking.period).into(),
        at: ranking.captured.into(),
        completeness: record::completeness_name(ranking.completeness).into(),
        basis: record::basis_name(ranking.basis).into(),
        origin: Default::default(),
        // The entries stand next to this with everything there is to show.
        entries: Vec::new(),
    }
}

fn ranking<T>(from: &RankingRecord, source: SourceId, entries: Vec<Rc<T>>) -> Option<Ranking<T>> {
    Some(Ranking {
        period: record::period_from(&from.period)?,
        captured: from.at.moment(),
        source,
        completeness: record::completeness_from(&from.completeness)?,
        basis: record::basis_from(&from.basis)?,
        entries,
    })
}

fn describe(answer: &Answer) -> AnswerRecord {
    match answer {
        Answer::TopSongs(top) => AnswerRecord::TopSongs {
            ranking: ranking_record(List::Songs, top),
            songs: Songs::of(top.entries.iter()),
        },
        Answer::TopArtists(top) => AnswerRecord::TopArtists {
            ranking: ranking_record(List::Artists, top),
            artists: top
                .entries
                .iter()
                .filter_map(|a| artist_record(a))
                .collect(),
        },
        Answer::Plays(log) => AnswerRecord::Plays {
            ids: log.plays.iter().map(|play| play.id.clone()).collect(),
            plays: log.plays.iter().map(play_record).collect(),
            songs: Songs::of(log.plays.iter().map(|play| &play.track)),
            coverage: log.coverage.iter().map(coverage_record).collect(),
            updated: log.updated.into(),
        },
        Answer::Playlists(lists) => AnswerRecord::Playlists {
            lists: lists.iter().map(Into::into).collect(),
        },
        Answer::Content(content) => AnswerRecord::Content {
            mark: content.mark.clone(),
            read: content.read,
            added: content
                .songs
                .iter()
                .map(|song| song.added.map(|day| day.to_string()))
                .collect(),
            songs: Songs::of(content.songs.iter().map(|song| &song.track)),
        },
        Answer::Artist(artist) => AnswerRecord::Artist {
            artist: artist.as_ref().and_then(artist_record),
        },
    }
}

fn play_record(play: &Play) -> PlayRecord {
    PlayRecord {
        at: play.at.into(),
        song: play.track.id.clone(),
        time: record::time_name(play.time).into(),
        heard_ms: play.heard_ms,
        service: play.service.map(|s| record::service_name(s).into()),
        ..Default::default()
    }
}

fn coverage_record(range: &Coverage) -> CoverageRecord {
    CoverageRecord {
        from: range.start.into(),
        to: range.end.into(),
        result: record::coverage_name(range.result).into(),
    }
}

/// `None` if a newer version of the app wrote something that this one does not know.
fn answer(record: AnswerRecord, source: SourceId) -> Option<Answer> {
    Some(match record {
        AnswerRecord::TopSongs {
            ranking: top,
            songs,
        } => Answer::TopSongs(ranking(&top, source, songs.tracks()?)?),
        AnswerRecord::TopArtists {
            ranking: top,
            artists,
        } => {
            let artists = artists.into_iter().map(|a| Rc::new(record::artist(a)));
            Answer::TopArtists(ranking(&top, source, artists.collect())?)
        }
        AnswerRecord::Plays {
            ids,
            plays,
            songs,
            coverage,
            updated,
        } => {
            let entries = ids.into_iter().zip(plays).zip(songs.tracks()?);
            let play = |((id, play), track): ((String, PlayRecord), Rc<Track>)| {
                Some(Play {
                    source,
                    id,
                    track,
                    at: play.at.moment(),
                    time: record::time_from(&play.time)?,
                    heard_ms: play.heard_ms,
                    service: play.service.as_deref().and_then(record::service_from),
                })
            };
            let range = |range: CoverageRecord| {
                Some(Coverage {
                    source,
                    start: range.from.moment(),
                    end: range.to.moment(),
                    result: record::coverage_from(&range.result)?,
                })
            };
            Answer::Plays(PlayLog::new(
                entries.map(play).collect::<Option<_>>()?,
                coverage.into_iter().map(range).collect::<Option<_>>()?,
                updated.moment(),
            ))
        }
        AnswerRecord::Playlists { lists } => {
            Answer::Playlists(lists.into_iter().map(Into::into).collect())
        }
        AnswerRecord::Content {
            mark,
            read,
            added,
            songs,
        } => {
            let songs = songs.tracks()?.into_iter().zip(added);
            let songs = songs.map(|(track, added)| PlaylistSong {
                track,
                added: added.as_deref().and_then(Date::parse),
            });
            Answer::Content(Content {
                mark,
                read,
                songs: songs.collect(),
            })
        }
        AnswerRecord::Artist { artist } => Answer::Artist(artist.map(record::artist)),
    })
}

const CONTENT: &str = "content/";

/// Keeps the answers for one account in any place that keeps text.
pub struct EngineShelf {
    engine: Rc<dyn Engine>,
    source: SourceId,
    /// What every key of this account starts with.
    account: String,
}

impl EngineShelf {
    /// Removes what another account left here.
    pub async fn open(engine: Rc<dyn Engine>, account: &Account) -> Result<Self, StoreError> {
        let prefix = key::account(record::source_name(account.source), &account.id);
        let mut foreign = engine.keys(String::new()).await?;
        foreign.retain(|key| !key.starts_with(&prefix));
        if !foreign.is_empty() {
            let foreign = foreign.into_iter().map(Change::Remove);
            engine.commit(foreign.collect()).await?;
            engine.erase().await?;
        }
        Ok(Self {
            engine,
            source: account.source,
            account: prefix,
        })
    }

    fn key(&self, question: &Question) -> String {
        let account = &self.account;
        match question {
            Question::TopSongs(period) => {
                format!("{account}top-songs/{}", record::period_name(*period))
            }
            Question::TopArtists(period) => {
                format!("{account}top-artists/{}", record::period_name(*period))
            }
            Question::Plays => format!("{account}plays"),
            Question::Playlists => format!("{account}playlists"),
            Question::Content(id) => format!("{account}{CONTENT}{}", key::part(id)),
            Question::Artist(id) => format!("{account}artist/{}", key::part(id)),
        }
    }
}

impl Shelf for EngineShelf {
    fn find(&self, questions: Vec<Question>) -> Finding {
        let keys: Vec<_> = questions.iter().map(|q| self.key(q)).collect();
        let (engine, source) = (self.engine.clone(), self.source);
        Box::pin(async move {
            let nothing = vec![None; keys.len()];
            let Ok(found) = engine.read(keys).await else {
                return nothing;
            };
            let read = |text: Option<String>| {
                let kept: Kept = serde_json::from_str(&text?).ok()?;
                Some((kept.at, answer(kept.answer, source)?))
            };
            found.into_iter().map(read).collect()
        })
    }

    fn put(&self, answers: Vec<(Question, f64, Answer)>) -> Putting {
        let engine = self.engine.clone();
        let content = format!("{}{CONTENT}", self.account);
        let mut changes = Vec::new();
        let mut lists = None;
        for (question, at, answer) in &answers {
            if let Answer::Playlists(all) = answer {
                let contents = all
                    .iter()
                    .map(|l| self.key(&Question::Content(l.id.clone())));
                lists = Some(contents.collect::<Vec<_>>());
            }
            let answer = describe(answer);
            if let Ok(text) = serde_json::to_string(&Kept { at: *at, answer }) {
                changes.push(Change::Put(self.key(question), text));
            }
        }
        Box::pin(async move {
            if let Some(lists) = lists {
                let mut gone = engine.keys(content).await.unwrap_or_default();
                gone.retain(|key| !lists.contains(key));
                changes.extend(gone.into_iter().map(Change::Remove));
            }
            // A full disk only means that the next start takes longer.
            let _ = engine.commit(changes).await;
        })
    }

    fn forget(&self, question: Question) -> Putting {
        let (engine, key) = (self.engine.clone(), self.key(&question));
        Box::pin(async move {
            let _ = engine.commit(vec![Change::Remove(key)]).await;
        })
    }
}
