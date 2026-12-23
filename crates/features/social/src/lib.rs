//! Friends and private sharing. Being friends shares nothing on its own.

mod friends;
mod people;
mod sharing;
mod state;

pub use friends::FriendsScreen;
pub use people::{Direction, Item, Person, Share, Social, Status, Step};
pub use sharing::SharingScreen;
pub use state::SocialState;

pub const STYLE: &str = include_str!("../style.css");
