//! Playlists: the library, and what is inside one playlist.

mod arriving;
mod artist_list;
mod content;
mod details;
mod library;
mod library_screen;
mod state;

pub use content::{
    Added, AlbumGroup, Analysis, ArtistGroup, albums, analyse, artists, recently_added,
};
pub use details::PlaylistScreen;
pub use library::{Arrangement, Ownership, Sort, arrange};
pub use library_screen::LibraryScreen;
pub use state::PlaylistsState;

pub const STYLE: &str = include_str!("../style.css");
