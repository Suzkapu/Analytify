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

/// Deletes the data of every account and source.
pub async fn wipe(engine: &dyn Engine) -> Result<(), StoreError> {
    let keys = engine.keys(String::new()).await?;
    engine
        .commit(keys.into_iter().map(Change::Remove).collect())
        .await?;
    engine.erase().await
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
    /// Makes sure that nothing of a removed record is left, such as an older line in a file.
    /// After a failure the records stay removed, and the next call tries again.
    fn erase(&self) -> Task<'_, ()> {
        Box::pin(std::future::ready(Ok(())))
    }
}
