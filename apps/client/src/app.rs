use crate::{
    pages::Route,
    session::{Session, SpotifyAnswer},
};
use analytify_compare::CompareState;
use analytify_core::Source;
use analytify_history::HistoryState;
use analytify_league::LeagueState;
use analytify_platform::{self as platform, Store};
use analytify_playlists::PlaylistsState;
use analytify_sample::SampleSource;
use analytify_settings::AdminState;
use analytify_social::SocialState;
use analytify_spotify as spotify;
use analytify_stats::StatsState;
use analytify_ui::{Glass, Language, Preferences, TextSize, Theme, ToastArea, provide_ui};
use dioxus::prelude::*;

const PREFERENCES: &str = "preferences";

const STYLES: [&str; 9] = [
    analytify_ui::STYLE,
    analytify_auth::STYLE,
    analytify_stats::STYLE,
    analytify_history::STYLE,
    analytify_settings::STYLE,
    analytify_playlists::STYLE,
    analytify_compare::STYLE,
    analytify_social::STYLE,
    analytify_league::STYLE,
];

#[component]
pub fn App() -> Element {
    let ui = provide_ui(
        || Preferences::parse(&platform::read(Store::Device, PREFERENCES).unwrap_or_default()),
        || Language::from_code(&platform::device_language()),
        platform::prefers_dark,
        || Source::new(SampleSource::default()),
    );
    use_hook(|| {
        let mut dark = ui.system_dark;
        platform::on_dark_change(move |now| dark.set(now));
    });
    #[cfg(feature = "native")]
    crate::native::use_system_dark(ui.system_dark);
    #[cfg(feature = "mobile")]
    crate::native::use_text_menu();
    use_effect(move || {
        let prefs = ui.prefs.read();
        // A first visit leaves nothing behind until something was changed.
        if *prefs == Preferences::default() {
            platform::remove(Store::Device, PREFERENCES);
        } else {
            let _ = platform::write(Store::Device, PREFERENCES, &prefs.to_text());
        }
    });

    let prefs = ui.prefs.read();
    let theme = Theme::new(prefs.palette, prefs.active_background((ui.system_dark)()));
    let text = match prefs.text_size {
        TextSize::Normal => "",
        TextSize::Large => "text-large",
        TextSize::Larger => "text-larger",
    };
    let glass = match prefs.glass {
        Glass::Full => "",
        Glass::Soft => "glass-soft",
        Glass::Off => "glass-off",
    };
    let motion = if prefs.less_motion { "less-motion" } else { "" };
    rsx! {
        for (index , style) in STYLES.into_iter().chain([include_str!("../assets/shell.css")]).enumerate() {
            style { key: "{index}", dangerous_inner_html: style }
        }
        div {
            class: "app {text} {glass} {motion}",
            lang: ui.language().code(),
            style: theme.css(),
            if prefs.dots {
                div { class: "dots", "aria-hidden": "true" }
                div { class: "dots", "aria-hidden": "true" }
            }
            Features {}
            ToastArea {}
        }
    }
}

/// Holds the state of all features, so that leaving a screen never loses a choice.
#[component]
fn Features() -> Element {
    use_context_provider(|| SpotifyAnswer(spotify::take_answer()));
    StatsState::provide();
    HistoryState::provide();
    PlaylistsState::provide();
    CompareState::provide();
    SocialState::provide();
    LeagueState::provide();
    AdminState::provide();
    rsx! {
        Router::<Route> {}
    }
}

/// Lives inside the router because signing in and out changes the address.
#[component]
pub fn WithSession() -> Element {
    Session::provide();
    #[cfg(feature = "mobile")]
    crate::native::use_back_button();
    rsx! {
        Outlet::<Route> {}
    }
}
