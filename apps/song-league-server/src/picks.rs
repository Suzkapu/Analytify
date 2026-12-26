use analytify_core::{Album, Art, ArtistRef, Date, Track};
use analytify_members::Member;
use analytify_rounds::{Pick, round_start};
use analytify_storage::{Change, Engine, StoreError};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::HashMap, rc::Rc};

const PICKS: &str = "league/pick/";
const POINTS: &str = "league/points/";

// These shapes are saved, so a field is never renamed or removed. New ones need a default.

#[derive(Serialize, Deserialize)]
struct PickRecord {
    member: String,
    /// The day on which it was picked, such as `2026-05-14`.
    date: String,
    song: String,
    title: String,
    artists: Vec<ArtistRecord>,
    album: String,
}

#[derive(Serialize, Deserialize)]
struct ArtistRecord {
    id: String,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct PointsRecord {
    points: usize,
}

impl PickRecord {
    fn new(member: &str, track: &Track, date: Date) -> Self {
        let artists = track.artists.iter().map(|artist| ArtistRecord {
            id: artist.id.clone(),
            name: artist.name.clone(),
        });
        Self {
            member: member.into(),
            date: date.to_string(),
            song: track.id.clone(),
            title: track.title.clone(),
            artists: artists.collect(),
            album: track.album.title.clone(),
        }
    }

    fn track(self) -> Track {
        let artists = self.artists.into_iter();
        let artists = artists.map(|ArtistRecord { id, name }| ArtistRef { id, name });
        Track {
            id: self.song,
            title: self.title,
            artists: artists.collect(),
            album: Rc::new(Album {
                id: String::new(),
                title: self.album,
                artist: String::new(),
                released: None,
                total: None,
                art: Art::default(),
                url: None,
            }),
            seconds: 0,
            explicit: false,
            url: None,
            isrc: None,
        }
    }
}

/// One pick for each member and round.
fn pick_key(member: &str, date: Date) -> String {
    format!("{PICKS}{}/{member}", round_start(date))
}

fn put(key: String, record: &impl Serialize) -> Change {
    let text = serde_json::to_string(record).expect("records always become JSON");
    Change::Put(key, text)
}

/// Remembers the picks that still count and the points of those that are over.
pub struct Picks {
    engine: Rc<dyn Engine>,
}

impl Picks {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self { engine }
    }

    async fn all<T: DeserializeOwned>(&self, prefix: &str) -> Result<Vec<(String, T)>, StoreError> {
        let found = self.engine.scan(prefix.into()).await?.into_iter();
        found
            .map(|(key, text)| match serde_json::from_str(&text) {
                Ok(record) => Ok((key[prefix.len()..].into(), record)),
                Err(_) => Err(StoreError::Damaged(key)),
            })
            .collect()
    }

    /// Every pick whose points are not settled yet. The member is the place in `everyone`.
    pub async fn open(&self, everyone: &[Member]) -> Result<Vec<Pick>, StoreError> {
        let mut picks = Vec::new();
        for (key, record) in self.all::<PickRecord>(PICKS).await? {
            let date = Date::parse(&record.date).ok_or(StoreError::Damaged(key))?;
            let member = everyone.iter().position(|m| m.id == record.member);
            picks.extend(member.map(|member| Pick {
                member,
                date,
                track: Rc::new(record.track()),
            }));
        }
        Ok(picks)
    }

    /// Settled points by member.
    pub async fn points(&self) -> Result<HashMap<String, usize>, StoreError> {
        let points: Vec<(String, PointsRecord)> = self.all(POINTS).await?;
        Ok(points.into_iter().map(|(id, r)| (id, r.points)).collect())
    }

    pub async fn add(&self, member: &str, track: &Track, date: Date) -> Result<(), StoreError> {
        let record = PickRecord::new(member, track, date);
        let change = put(pick_key(member, date), &record);
        self.engine.commit(vec![change]).await
    }

    /// Adds the points of a pick to those before and forgets the pick, both at once.
    pub async fn settle(&self, member: &str, date: Date, points: usize) -> Result<(), StoreError> {
        let before = self.points().await?.remove(member).unwrap_or_default();
        let points = PointsRecord {
            points: before + points,
        };
        let changes = vec![
            put(format!("{POINTS}{member}"), &points),
            Change::Remove(pick_key(member, date)),
        ];
        self.engine.commit(changes).await
    }

    pub async fn remove(&self, member: &str) -> Result<(), StoreError> {
        let picks: Vec<(String, PickRecord)> = self.all(PICKS).await?;
        let theirs = picks.into_iter().filter(|(_, pick)| pick.member == member);
        let mut gone: Vec<_> = theirs
            .map(|(key, _)| Change::Remove(format!("{PICKS}{key}")))
            .collect();
        gone.push(Change::Remove(format!("{POINTS}{member}")));
        self.engine.commit(gone).await
    }
}
