use crate::{
    connection::Connection,
    features::{STYLES, States},
    frame::{WindowCorner, WindowEdges},
    pages::Route,
    provider,
    session::{Phase, Session, SpotifyAnswer},
    shell::place_of,
    widget::use_widget,
};
use analytify_core::Source;
use analytify_platform::{self as platform, Store};
use analytify_sample::SampleSource;
use analytify_ui::{
    Arrival, CopyArea, Dots, Glass, Language, Preferences, TextSize, Theme, ToastArea, Trail,
    provide_ui, start_style, use_ui,
};
use dioxus::prelude::*;

const PREFERENCES: &str = "preferences";
/// The colours for the next start, see `index.html`.
const START: &str = "start";

/// What the person chose on this device.
pub fn saved_preferences() -> Preferences {
    Preferences::parse(&platform::read(Store::Device, PREFERENCES).unwrap_or_default())
}

#[component]
pub fn App() -> Element {
    let ui = provide_ui(
        saved_preferences,
        || Language::from_code(&platform::device_language()),
        platform::prefers_dark,
        || Source::new(SampleSource::default()),
    );
    #[cfg(feature = "native")]
    let arrival = Arrival::provide(|| Box::pin(crate::native::strike_over()));
    #[cfg(not(feature = "native"))]
    let arrival = Arrival::provide(|| Box::pin(async { true }));
    use_hook(|| {
        let mut dark = ui.system_dark;
        platform::on_dark_change(move |now| dark.set(now));
        let mut returned = ui.returned;
        platform::on_return(move || returned += 1);
    });
    #[cfg(feature = "native")]
    {
        crate::native::use_system_dark(ui.system_dark);
        crate::native::use_return(ui.returned);
    }
    #[cfg(all(feature = "native", not(feature = "mobile")))]
    crate::native::use_fitting_window();
    #[cfg(all(feature = "native", not(feature = "mobile"), target_os = "linux"))]
    {
        crate::native::use_frame();
        crate::native::use_shown();
    }
    #[cfg(feature = "mobile")]
    crate::native::use_text_menu();
    use_effect(move || {
        let prefs = ui.prefs.read();
        // A first visit leaves nothing behind until something was changed.
        if *prefs == Preferences::default() {
            platform::remove(Store::Device, PREFERENCES);
            platform::remove(Store::Device, START);
        } else {
            let _ = platform::write(Store::Device, PREFERENCES, &prefs.to_text());
            let _ = platform::write(Store::Device, START, &start_style(&prefs));
        }
    });

    let prefs = ui.prefs.read();
    let theme = Theme::new(prefs.palette, prefs.active_background((ui.system_dark)()));
    use_effect(use_reactive!(|theme| platform::set_bar_color(
        &theme.page.css()
    )));
    let text = match prefs.text_size {
        TextSize::Normal => "",
        TextSize::Large => "text-large",
        TextSize::Larger => "text-larger",
    };
    let glass = match prefs.glass {
        Glass::Full => "glass-full",
        Glass::Soft => "",
        Glass::Off => "glass-off",
    };
    let motion = if prefs.less_motion { "less-motion" } else { "" };
    rsx! {
        for (index , style) in [analytify_ui::STYLE].into_iter().chain(STYLES).chain([include_str!("../assets/shell.css")]).enumerate() {
            style { key: "{index}", dangerous_inner_html: style }
        }
        // Replaces the colours of the start when the person chooses others.
        style { dangerous_inner_html: start_style(&prefs) }
        if arrival.is_over() {
            style { "#splash{{display:none!important}}" }
        }
        div {
            class: "app {text} {glass} {motion}",
            lang: ui.language().code(),
            style: theme.css(),
            ..arrival.listener(),
            Connection {}
            Features {}
            ToastArea {}
            WindowEdges {}
        }
    }
}

/// Holds the state of all features, so that leaving a screen never loses a choice.
#[component]
fn Features() -> Element {
    use_context_provider(|| SpotifyAnswer(provider::take_answer()));
    States::provide();
    rsx! {
        Router::<Route> {}
    }
}

/// Lives inside the router because signing in and out changes the address.
#[component]
pub fn WithSession() -> Element {
    let trail = Trail::provide();
    let session = Session::provide();
    use_widget(session);
    #[cfg(feature = "mobile")]
    crate::native::use_back_button();
    let ui = use_ui();
    let route = use_route::<Route>();
    let signed_in = matches!((session.phase)(), Phase::Sample | Phase::Spotify);
    let has_bar = signed_in && route.belongs_to_shell();
    let path = route.to_string();
    let moved = trail.arrive(&path);
    #[cfg(feature = "native")]
    crate::native::use_places(path.clone(), moved);
    #[cfg(not(feature = "native"))]
    let _ = moved;
    let prefs = ui.prefs.read();
    let (across, deep) = place_of(&path, &prefs.ordered_tabs());
    rsx! {
        if prefs.dots {
            Dots { across, deep }
        }
        Outlet::<Route> {}
        if !has_bar {
            WindowCorner {}
        }
        CopyArea { onallow: move |(from, name): (String, String)| session.allow_saving(&from, &name) }
    }
}
