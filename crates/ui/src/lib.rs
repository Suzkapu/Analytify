//! The shared look of Analytify: colours, language, preferences and controls.
//!
//! Features build their screens from these parts, so a change here reaches every screen.

mod context;
mod events;
mod home_widget;
mod language;
mod parts;
mod preferences;
mod start;
mod theme;

pub use context::{
    CopyDraft, CopyReturn, Loaded, Status, Toast, Ui, provide_ui, use_lang, use_load, use_ui,
};
pub use events::{Event, events};
pub use home_widget::{HomeWidget, WidgetList};
pub use language::Language;
pub use parts::*;
pub use preferences::{
    CompareStart, Density, Feature, Glass, Layout, PerRow, Preferences, SHORTCUTS, TextSize, Width,
    rearranged, shift,
};
pub use start::start_style;
pub use theme::{Background, Palette, Rgb, Theme};

/// Styles for everything in this crate.
pub const STYLE: &str = concat!(
    include_str!("../styles/base.css"),
    include_str!("../styles/controls.css"),
    include_str!("../styles/motion.css"),
    include_str!("../styles/layers.css"),
    include_str!("../styles/collection.css"),
);
