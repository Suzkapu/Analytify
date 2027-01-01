//! The widget for the home screen: what it shows and how that changes with its size.
//!
//! A system draws widgets without the app. So this crate only describes them, and each system has a
//! small part that draws the description. On Android that is `apps/client/android/widget`.

mod design;
mod parts;
mod poster;

pub use design::{Listed, Music, widget};
pub use parts::{Chart, Design, Frame, Kind, Part, Picture, View, Widget, fitting};
pub use poster::poster;
