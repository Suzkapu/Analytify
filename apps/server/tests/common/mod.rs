//! A made-up provider that forgets like the real one. Every person and song is invented.
#![allow(dead_code, reason = "each test program uses a part of it")]

use analytify_core::*;
use analytify_server::{Keep, Provider};
use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::{Arc, Mutex},
};

/// 2026-05-09, noon on the clock of someone two hours ahead of UTC.
pub const NOON: i64 = 1_778_320_800_000;
pub const MINUTE: i64 = 60_000;
pub const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;

pub struct World {
    pub now: i64,
    /// What someone hears about, oldest first, as song and minutes before noon.
    pub plays: Vec<(&'static str, i64)>,
    pub songs: Vec<&'static str>,
    pub error: Option<SourceError>,
    /// Answers only come when this is false.
    pub paused: bool,
    /// The only key of each person that still works.
    pub keys: BTreeMap<String, String>,
    pub asked: usize,
    /// The older ID that someone has by now.
    pub renamed: Option<&'static str>,
}

#[derive(Clone)]
pub struct Fake(pub Arc<Mutex<World>>);

impl Default for Fake {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(World {
            now: NOON,
            plays: vec![("a", 60), ("b", 30)],
            songs: vec!["a", "b", "c"],
            error: None,
            paused: false,
            keys: BTreeMap::new(),
            asked: 0,
            renamed: None,
        })))
    }
}

pub fn account(name: &str) -> Account {
    Account {
        source: SourceId::Spotify,
        id: format!("id-{name}"),
        former: Some(format!("old-{name}")),
    }
}

pub fn track(id: &str) -> Rc<Track> {
    Rc::new(Track {
        id: id.into(),
        title: format!("Song {id}"),
        artists: vec![],
        album: Rc::new(Album {
            id: "n".into(),
            title: "Nordwind".into(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::from_text("Nordwind"),
            url: None,
        }),
        seconds: 200,
        explicit: false,
        url: None,
        isrc: None,
    })
}

impl Fake {
    pub fn with<T>(&self, change: impl FnOnce(&mut World) -> T) -> T {
        change(&mut self.0.lock().unwrap())
    }
    pub fn moment(&self) -> Moment {
        Moment::from_utc(self.with(|w| w.now), 120)
    }
    pub fn later(&self, by: i64) {
        self.with(|w| w.now += by);
    }
    /// The permission of someone for the server.
    pub fn grant(&self, name: &str) -> String {
        let grant = format!("{name}/first");
        self.with(|w| w.keys.insert(name.into(), grant.clone()));
        grant
    }
}

async fn answer<T>(fake: &Fake, value: impl FnOnce(&World) -> T) -> Result<T, SourceError> {
    while fake.with(|w| w.paused) {
        tokio::task::yield_now().await;
    }
    fake.with(|w| {
        w.asked += 1;
        w.error.map_or_else(|| Ok(value(w)), Err)
    })
}

impl Provider for Fake {
    fn whose(&self, access: String) -> Pending<Account> {
        let fake = self.clone();
        Box::pin(async move {
            let found = access.strip_prefix("access-").map(account);
            let renamed = answer(&fake, |w| w.renamed).await?;
            let found = found.map(|own| Account {
                former: renamed.map(String::from).or(own.former),
                ..own
            });
            found.ok_or(SourceError::Reconnect)
        })
    }

    fn source(&self, grant: String, keep: Keep) -> Option<Rc<dyn MusicSource>> {
        let (name, _) = grant.split_once('/')?;
        Some(Rc::new(Person {
            fake: self.clone(),
            name: name.into(),
            grant: Rc::new(std::cell::RefCell::new(grant.clone())),
            keep,
        }))
    }
}

struct Person {
    fake: Fake,
    name: String,
    grant: Rc<std::cell::RefCell<String>>,
    keep: Keep,
}

impl Person {
    /// Every question replaces the key, and the one before stops working at once.
    fn ask<T: 'static>(&self, value: impl FnOnce(&World) -> T + 'static) -> Pending<T> {
        let (fake, name, keep) = (self.fake.clone(), self.name.clone(), self.keep.clone());
        let grant = self.grant.clone();
        Box::pin(async move {
            let own = grant.borrow().clone();
            if fake.with(|w| w.keys.get(&name) != Some(&own)) {
                return Err(SourceError::Reconnect);
            }
            let next = format!("{own}+");
            fake.with(|w| w.keys.insert(name, next.clone()));
            *grant.borrow_mut() = next.clone();
            keep(next).await;
            answer(&fake, value).await
        })
    }
}

impl MusicSource for Person {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            history: true,
            ..Default::default()
        }
    }
    fn account(&self) -> Pending<Account> {
        let account = account(&self.name);
        self.ask(|_| account)
    }
    fn today(&self) -> Date {
        self.fake.moment().date
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }
    fn top_songs(&self, period: Period, _: Date) -> Pending<Ranking<Track>> {
        let captured = self.fake.moment();
        self.ask(move |w| Ranking {
            period,
            captured,
            source: SourceId::Spotify,
            completeness: Completeness::Complete,
            basis: Basis::Reported,
            entries: w.songs.iter().map(|id| track(id)).collect(),
        })
    }
    fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn plays(&self) -> Pending<PlayLog> {
        let now = self.fake.moment();
        self.ask(move |w| {
            let plays = w.plays.iter().map(|(song, minutes)| Play {
                track: track(song),
                at: Moment::from_utc(NOON - minutes * MINUTE, 120),
                source: SourceId::Spotify,
                service: Some(Service::Spotify),
                time: PlayTime::Unknown,
                id: format!("{song}-{minutes}"),
                heard_ms: None,
            });
            PlayLog::new(plays.collect(), vec![], now)
        })
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
        ready(Err(SourceError::Unsupported))
    }
}

/// What the old service has for these people: three plays and a list each.
pub fn old_data(names: &[&str]) -> String {
    let mut text = String::new();
    for name in names {
        text += &format!(
            r#"{{"row":"account","account":"old-{name}","today":"2026-05-09"}}
{{"row":"snapshot","account":"old-{name}","list":"songs","range":"short_term","day":"2026-05-07","entries":[[1,"b"],[2,"a"]]}}
{{"row":"play","account":"old-{name}","song":"a","utc_ms":{},"offset":120}}
{{"row":"play","account":"old-{name}","song":"b","utc_ms":{},"offset":120}}
{{"row":"play","account":"old-{name}","song":"c","utc_ms":{},"offset":120}}
"#,
            NOON - 60 * MINUTE,
            NOON - 2 * DAY,
            NOON - 40 * DAY,
        );
    }
    for id in ["a", "b", "c"] {
        text += &format!(
            r#"{{"row":"item","item":{{"kind":"song","id":"{id}","title":"Song {id}","album":null,"seconds":1,"explicit":false,"url":null,"isrc":null,"artists":[]}}}}
"#
        );
    }
    text
}

/// What a device of this person sees, with a key of its own.
pub fn person(fake: &Fake, name: &str) -> Rc<dyn MusicSource> {
    let own = Fake(Arc::new(Mutex::new(World {
        now: 0,
        plays: vec![],
        songs: vec![],
        error: None,
        paused: false,
        keys: BTreeMap::new(),
        asked: 0,
        renamed: None,
    })));
    fake.with(|w| {
        own.with(|o| {
            (o.now, o.plays, o.songs) = (w.now, w.plays.clone(), w.songs.clone());
        });
    });
    let grant = own.grant(name);
    let keep: Keep = Rc::new(|_| Box::pin(std::future::ready(())));
    own.source(grant, keep).unwrap()
}
