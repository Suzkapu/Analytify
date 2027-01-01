//! The widget for the home screen: what it shows and how that changes with its size.
//!
//! A system draws widgets without the app. So this crate only describes them, and each system has a
//! small part that draws the description. On Android that is `apps/client/android/widget`.

mod design;
mod poster;

pub use design::{Design, Frame, Kind, Music, Part, Picture, Widget, fitting, widget};
pub use poster::poster;
