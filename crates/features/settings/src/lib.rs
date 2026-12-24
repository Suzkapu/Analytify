//! Settings, public legal information and administration.

mod account;
mod admin;
mod appearance;
mod device;
mod legal;
mod notifications;
mod screen;
mod tiles;

pub use account::Connection;
pub use admin::{AdminState, Job, JobState, Outcome, Report};
pub use appearance::AppearancePanel;
pub use legal::{AGREEMENT_VERSION, LegalScreen, LegalTopics, LicencesScreen};
pub use screen::SettingsScreen;

pub const STYLE: &str = include_str!("../style.css");
