//! Settings, public legal information and administration.

mod account;
mod admin;
mod appearance;
mod device;
mod legal;
mod navigation;
mod notifications;
mod online;
mod saved;
mod screen;
mod tiles;
mod widget;

pub use account::Connection;
pub use admin::{AdminState, Job, JobState, Outcome, Report};
pub use appearance::AppearancePanel;
pub use device::PrivacySettings;
pub use legal::{AGREEMENT_VERSION, LegalScreen, LegalTopics, LicencesScreen};
pub use online::{Collecting, Online, OnlineProblem, OnlineState, Reach, SyncSettings};
pub use saved::{Added, Answer, Export, SavedData, SavedProblem, SavedState};
pub use screen::SettingsScreen;
pub use widget::WIDGET_WANTED;

pub const STYLE: &str = include_str!("../style.css");
