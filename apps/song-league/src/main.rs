//! The Song League as an app of its own. It never contains the Spotify connection, because Spotify
//! allows no games in an app that uses it. `tools/structure` checks that. So far everything in here
//! is invented: accounts, a database and real plays come later.

mod app;
#[cfg(test)]
mod tests;

fn main() {
    dioxus::launch(app::App);
}
