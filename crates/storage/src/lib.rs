//! Keeps every ranking and every play, separately for each account and source.
//!
//! An `Engine` only stores text under keys, so a new place such as a browser database or a server
//! needs very little code and passes the same `contract`. All rules about music data live in
//! `Library` and exist once.

mod archive;
#[cfg(target_arch = "wasm32")]
mod browser;
pub mod contract;
mod coverage;
mod engine;
#[cfg(not(target_arch = "wasm32"))]
mod file;
mod forget;
mod gate;
mod inspect;
mod key;
mod library;
mod memory;
mod parts;
mod plays;
mod record;
mod shelf;
mod table;

pub use archive::{Archive, Imported};
#[cfg(target_arch = "wasm32")]
pub use browser::BrowserEngine;
pub use coverage::merged;
pub use engine::{Change, Engine, StoreError, Task, Turn, wipe};
#[cfg(not(target_arch = "wasm32"))]
pub use file::FileEngine;
pub use gate::Gate;
pub use inspect::{Held, inspect};
pub use library::{Kept, Library, PlaysKept};
pub use memory::MemoryEngine;
pub use parts::{Marks, differing};
pub use record::{
    AlbumRecord, ArtistRecord, CoverageRecord, DeletionRecord, Item, List, Name, Origin,
    PlayRecord, Precision, RankingRecord, SongRecord, Stamp, list_name, period_from, period_name,
};
pub use shelf::EngineShelf;
pub use table::Table;
