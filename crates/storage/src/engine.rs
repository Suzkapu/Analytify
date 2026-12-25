use crate::key;
use analytify_core::SourceId;
use std::{future::Future, pin::Pin};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StoreError {
    /// The device does not let us save, or there is no space left.
    Blocked,
    /// Saved data cannot be read. It is left as it is, so that it can still be rescued.
    Damaged(String),
    /// Saved by a newer version of the app. Writing now could lose something.
    Newer,
    /// The archive belongs to another account or source.
    OtherAccount,
}

pub type Task<'a, T> = Pin<Box<dyn Future<Output = Result<T, StoreError>> + 'a>>;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Change {
    Put(String, String),
    Remove(String),
}

/// Deletes the data of every account of this source, or of all sources.
pub async fn wipe(engine: &dyn Engine, source: Option<SourceId>) -> Result<(), StoreError> {
    let _turn = engine.turn().await?;
    let prefix = source.map_or(String::new(), key::source);
    let keys = engine.keys(prefix).await?;
    engine
        .commit(keys.into_iter().map(Change::Remove).collect())
        .await?;
    engine.erase().await
}

/// The right to read and then save without anyone else saving in between. It ends when this is
/// dropped, so it never outlives a page that closes or a request that nobody waits for any more.
#[must_use = "the turn ends as soon as this is dropped"]
#[derive(Default)]
pub struct Turn(Option<Box<dyn FnOnce()>>);

impl Turn {
    pub fn new(end: impl FnOnce() + 'static) -> Self {
        Self(Some(Box::new(end)))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Some(end) = self.0.take() {
            end();
        }
    }
}

/// A place that keeps text under keys. `contract::check` describes what each one has to do.
pub trait Engine {
    /// The values in the order of the keys. `None` where nothing is saved.
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>>;
    /// Every key with this beginning, in ascending order.
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>>;
    /// Every key and value with this beginning, in ascending order of the keys.
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>>;
    /// Saves all changes in their order or none of them, even if the device stops in between.
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()>;
    /// Waits until nobody else is saving. Whoever saves something that depends on what is there
    /// takes a turn before reading. One turn inside another waits forever.
    /// Engines that belong to one window and answer at once need nothing for this.
    fn turn(&self) -> Task<'_, Turn> {
        Box::pin(std::future::ready(Ok(Turn::default())))
    }
    /// Makes sure that nothing of a removed record is left, such as an older line in a file.
    /// After a failure the records stay removed, and the next call tries again.
    fn erase(&self) -> Task<'_, ()> {
        Box::pin(std::future::ready(Ok(())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemoryEngine, contract::now};

    #[test]
    fn deleting_one_source_leaves_the_others() {
        let engine = MemoryEngine::default();
        let mine = format!("{}play", key::account("spotify", "me"));
        let keys = [&mine, "format", "sample/me/play", "spotify2/me/play"];
        let put = keys.map(|key| Change::Put(key.into(), "x".into()));
        now(engine.commit(put.to_vec())).unwrap();
        now(wipe(&engine, Some(SourceId::Spotify))).unwrap();
        assert_eq!(now(engine.keys("".into())).unwrap(), keys[1..]);
        now(wipe(&engine, None)).unwrap();
        assert!(now(engine.keys("".into())).unwrap().is_empty());
    }
}
