//! The Analytify website. Connects the features with a data source and the navigation.

mod app;
mod pages;
mod session;
mod shell;

fn main() {
    dioxus::launch(app::App);
}
