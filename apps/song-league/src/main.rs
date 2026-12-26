//! The Song League as an app of its own. It never contains the Spotify connection, because Spotify
//! allows no games in an app that uses it. `tools/structure` checks that. The league itself is
//! still invented. Joining and the own account use the server in `apps/song-league-server`.

mod account;
mod app;
mod join;
mod server;
#[cfg(test)]
mod tests;

fn main() {
    dioxus::launch(app::App);
}
