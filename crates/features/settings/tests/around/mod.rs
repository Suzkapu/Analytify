//! An app around the settings that offers nothing, for pages that need none of it.

use analytify_settings::{
    Answer, Connection, Online, OnlineState, SavedData, SavedState, SettingsScreen,
};
use dioxus::prelude::*;

fn never<T: 'static>() -> Answer<T> {
    unreachable!("this page saves no music")
}

/// The settings with the sample data open. No category opens the overview.
pub fn settings(category: &str, topic: &str) -> Element {
    let connection = Connection {
        client_id: None,
        sign_out: EventHandler::new(|()| {}),
        forget: EventHandler::new(|()| {}),
    };
    let saved = SavedData {
        state: SavedState::Off,
        remembered: false,
        online: false,
        export: Callback::new(|_| never()),
        import: Callback::new(|_| never()),
        clear: Callback::new(|()| never()),
        wipe: Callback::new(|()| never()),
    };
    let online = Online {
        state: OnlineState::default(),
        look: EventHandler::new(|()| {}),
        sync: EventHandler::new(|_| {}),
        collect: EventHandler::new(|_| {}),
        sync_now: EventHandler::new(|()| {}),
        delete: EventHandler::new(|()| {}),
    };
    let category = (!category.is_empty()).then(|| category.to_string());
    let topic = topic.to_string();
    rsx! {
        SettingsScreen { category, topic, connection, saved, online }
    }
}
