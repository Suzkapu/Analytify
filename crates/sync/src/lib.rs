//! Brings the music of one account to the same state on several devices.
//!
//! Devices never talk to each other, they all meet in the middle. A device compares its marks with
//! those of the middle and exchanges every part that differs. An interruption leaves a part done or
//! not done, and the next run finds the rest on its own. So there is no list of changes and no
//! position in one that could be wrong.

use analytify_core::{Retention, StorageRules};
use analytify_storage::{Archive, Library, Marks, StoreError, differing};
use serde::{Deserialize, Serialize};
use std::{future::Future, pin::Pin};

/// What someone allows to be saved, on their device and in the middle, by switching this on.
pub const AGREED: StorageRules = StorageRules {
    song_rankings: Retention::Unlimited,
    artist_rankings: Retention::Unlimited,
    plays: Retention::Unlimited,
    playlists: Retention::Denied,
};

/// Why the exchange ended early. What arrived before that stays.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Problem {
    Offline,
    /// The middle does not know this device any more.
    SignedOut,
    /// Everything in the middle was deleted since this device was there last.
    StartedOver,
    /// The middle has trouble of its own.
    TryLater,
    Storage(StoreError),
}

impl From<StoreError> for Problem {
    fn from(error: StoreError) -> Self {
        Self::Storage(error)
    }
}

pub type Pending<'a, T> = Pin<Box<dyn Future<Output = Result<T, Problem>> + 'a>>;

/// What the middle has.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Centre {
    /// Changes when everything is deleted there.
    pub generation: String,
    pub marks: Marks,
}

/// The way to the middle.
pub trait Remote {
    fn centre(&self) -> Pending<'_, Centre>;
    /// Sends one part and gets the same part back, as it is in the middle afterwards.
    fn exchange(
        &self,
        generation: String,
        part: String,
        sent: Option<String>,
    ) -> Pending<'_, String>;
}

/// What a device takes part in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Both,
    /// Only takes what is in the middle. Nothing of this device leaves it.
    Take,
}

/// What is new on this device.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Done {
    pub generation: String,
    pub rankings: usize,
    pub plays: usize,
}

/// One round from the side of a device. `known` is the generation it met last time.
pub async fn run(
    library: &Library,
    remote: &dyn Remote,
    known: Option<String>,
    side: Side,
) -> Result<Done, Problem> {
    let centre = remote.centre().await?;
    if known.is_some_and(|known| known != centre.generation) {
        return Err(Problem::StartedOver);
    }
    let mut parts = differing(&library.marks().await?, &centre.marks);
    if side == Side::Take {
        parts.retain(|part| centre.marks.contains_key(part));
    }
    let mut done = Done {
        generation: centre.generation,
        ..Done::default()
    };
    for part in parts {
        let sent = match side {
            Side::Both => Some(library.part(&part).await?.to_text()),
            Side::Take => None,
        };
        let answer = remote.exchange(done.generation.clone(), part, sent).await?;
        let added = library.import(Archive::parse(&answer)?).await?;
        done.rankings += added.rankings;
        done.plays += added.plays;
    }
    Ok(done)
}

/// The same from the side of the middle: takes a part and answers with everything it has of it.
pub async fn exchange(
    library: &Library,
    part: &str,
    sent: Option<&str>,
) -> Result<String, StoreError> {
    if let Some(sent) = sent {
        library.import(Archive::parse(sent)?).await?;
    }
    Ok(library.part(part).await?.to_text())
}
