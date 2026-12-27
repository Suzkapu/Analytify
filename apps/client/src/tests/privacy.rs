//! What **Privacy & data** says about saved music.

use super::page::{Node, draw_part, open};
use analytify_core::Source;
use analytify_sample::SampleSource;
use analytify_settings::{
    Answer, Connection, PrivacySettings, SavedData, SavedProblem, SavedState,
};
use analytify_ui::{Language, Preferences, provide_ui};
use dioxus::prelude::*;

#[test]
fn as_long_as_nothing_is_saved_there_is_nothing_to_export() {
    let page = open("/settings/privacy");
    let row = "Songs, Rankings und Verlauf werden nicht gespeichert";
    assert!(page.texts("tbody tr").contains(&row.to_string()));
    assert!(!page.text().contains("Gespeicherte Musik"));
    assert!(page.all("input").is_empty());
}

#[derive(Clone, PartialEq, Routable)]
enum Only {
    #[route("/")]
    Privacy {},
}

fn answer<T: 'static>(result: Result<T, SavedProblem>) -> Answer<T> {
    Box::pin(std::future::ready(result))
}

/// The page as it looks once a source may save something.
#[component]
fn Privacy() -> Element {
    let saved = SavedData {
        state: use_context(),
        remembered: true,
        online: false,
        export: Callback::new(|_| answer(Err(SavedProblem::Blocked))),
        import: Callback::new(|_| answer(Err(SavedProblem::Blocked))),
        clear: Callback::new(|()| answer(Ok(()))),
        wipe: Callback::new(|()| answer(Ok(()))),
    };
    let connection = Connection {
        client_id: None,
        sign_out: EventHandler::new(|()| {}),
        forget: EventHandler::new(|()| {}),
    };
    rsx! {
        PrivacySettings { connection, saved }
    }
}

fn page(state: SavedState) -> Element {
    provide_ui(
        Preferences::default,
        || Language::En,
        || true,
        || Source::new(SampleSource::default()),
    );
    use_context_provider(|| state);
    rsx! {
        Router::<Only> {}
    }
}

fn row(page: &Node) -> String {
    page.texts("tbody tr").pop().unwrap()
}

#[test]
fn saved_music_can_be_taken_along_brought_back_and_deleted() {
    let page = draw_part(|| page(SavedState::On));
    assert_eq!(
        row(&page),
        "Songs, rankings and history until you delete them"
    );
    let buttons = page.texts("button");
    for name in [
        "Export as a file",
        "Plays as a table",
        "Rankings as a table",
        "Delete saved music…",
    ] {
        assert!(buttons.iter().any(|b| b == name), "{buttons:?}");
    }
    let file = page.one("label input");
    assert_eq!(file.get("type"), "file");
    assert_eq!(page.one("label").text(), "Bring back an exported file");
    assert!(!page.text().contains("cannot be saved"));
}

#[test]
fn a_device_that_does_not_save_is_no_secret() {
    let page = draw_part(|| page(SavedState::Failed));
    assert_eq!(
        row(&page),
        "Songs, rankings and history cannot be saved right now"
    );
    assert!(page.text().contains("New data cannot be saved right now."));
}

#[test]
fn the_page_says_that_the_last_lists_stay() {
    let page = draw_part(|| page(SavedState::Off));
    assert_eq!(
        row(&page),
        "Songs, rankings and history only the latest state, until you sign out"
    );
}
