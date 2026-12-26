//! The Song League as an app of its own. It never contains the Spotify connection, because Spotify
//! allows no games in an app that uses it. `tools/structure` checks that. The league and the own
//! account come from the server in `apps/song-league-server`. Whoever is not signed in sees an
//! invented league.

mod account;
mod app;
mod board;
mod join;
mod league;
mod server;
#[cfg(test)]
mod tests;

fn main() {
    dioxus::launch(app::App);
}
