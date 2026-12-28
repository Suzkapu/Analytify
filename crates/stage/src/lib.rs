//! A stage for one screen: tests open it without a browser, read it, press its buttons and fill its
//! fields. Nothing here ships.
//!
//! ```
//! use analytify_stage::{Shelf, Stage};
//! use analytify_ui::use_ui;
//! use dioxus::prelude::*;
//!
//! fn screen() -> Element {
//!     rsx! {
//!         button { onclick: move |_| use_ui().say("Hello"), "Greet" }
//!     }
//! }
//! let mut page = Stage::new(screen, &Shelf::default()).open();
//! page.press("Greet");
//! assert_eq!(page.message(), "Hello");
//! ```

mod event;
mod node;
mod page;
mod shelf;

pub use dioxus::html::Key;
pub use node::{Node, picture};
pub use page::{Page, Stage, note, open_app};
pub use shelf::{Shelf, artist, everything, play, playlist, ranking, song};
