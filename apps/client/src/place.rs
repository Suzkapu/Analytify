//! Where the app keeps music on this device. Nothing is created before someone opens a place.

use analytify_storage::{Engine, StoreError};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// Rankings and plays over time, see `saving.rs`.
    Music,
    /// The last answers of the source, see `cache.rs`.
    Answers,
}

pub use device::*;

/// The storage of a browser.
#[cfg(target_arch = "wasm32")]
mod device {
    use super::*;
    use analytify_storage::BrowserEngine;

    fn name(place: Place) -> &'static str {
        match place {
            Place::Music => "analytify",
            Place::Answers => "analytify-answers",
        }
    }
    pub async fn open(place: Place) -> Result<Rc<dyn Engine>, StoreError> {
        Ok(Rc::new(BrowserEngine::open(name(place)).await?))
    }
    pub async fn delete(place: Place) -> Result<(), StoreError> {
        BrowserEngine::delete(name(place)).await
    }
}

/// A file next to the settings of the app.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod device {
    use super::*;
    use analytify_platform as platform;
    use analytify_storage::FileEngine;

    fn file(place: Place) -> Result<std::path::PathBuf, StoreError> {
        let folder = platform::folder().ok_or(StoreError::Blocked)?;
        Ok(folder.join(match place {
            Place::Music => "music.log",
            Place::Answers => "answers.log",
        }))
    }
    pub async fn open(place: Place) -> Result<Rc<dyn Engine>, StoreError> {
        Ok(Rc::new(FileEngine::open(file(place)?)?))
    }
    pub async fn delete(place: Place) -> Result<(), StoreError> {
        FileEngine::delete(file(place)?)
    }
}

/// Tests can say that every place is damaged, closed or never answers. Deleting one repairs damage.
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
mod device {
    use super::*;
    use analytify_platform::{self as platform, Store};

    pub const DAMAGED: &str = "damaged";
    pub const CLOSED: &str = "closed";
    pub const SILENT: &str = "silent";

    pub async fn open(_: Place) -> Result<Rc<dyn Engine>, StoreError> {
        if platform::read(Store::Tab, SILENT).is_some() {
            std::future::pending::<()>().await;
        }
        if platform::read(Store::Tab, CLOSED).is_some() {
            return Err(StoreError::Blocked);
        }
        match platform::read(Store::Tab, DAMAGED) {
            Some(line) => Err(StoreError::Damaged(line)),
            None => Ok(Rc::<analytify_storage::MemoryEngine>::default()),
        }
    }
    pub async fn delete(_: Place) -> Result<(), StoreError> {
        platform::remove(Store::Tab, DAMAGED);
        Ok(())
    }
}
