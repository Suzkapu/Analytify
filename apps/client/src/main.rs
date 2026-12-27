//! Analytify for the web, desktop and Android. Connects the features with a data source and the
//! navigation. Everything is shared, only `native.rs` differs for apps with their own window.

mod app;
mod cache;
mod connection;
mod features;
#[cfg(any(feature = "native", test))]
mod installed;
#[cfg(feature = "native")]
mod native;
mod online;
mod pages;
mod place;
mod provider;
mod saving;
mod server;
mod session;
mod shell;
#[cfg(test)]
mod tests;

fn main() {
    #[cfg(feature = "native")]
    native::launch();
    #[cfg(not(feature = "native"))]
    {
        analytify_platform::keep_app();
        dioxus::launch(app::App);
    }
}
