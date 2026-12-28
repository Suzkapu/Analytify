//! What stands around the content of every page: heading, view menu, bell, states and the name.

use analytify_core::SourceError;
use analytify_platform::pretend;
use analytify_stage::{Page, Shelf, Stage, note, playlist, song};
use analytify_ui::{
    Arrival, Density, Feature, Icon, Language, LoadState, NoSettings, Notice, PageHead, PanelHead,
    PerRow, RefreshButton, Symbol, Width, Wordmark, explain, use_load, use_ui,
};
use dioxus::prelude::*;
use std::collections::HashSet;

fn stats() -> Element {
    rsx! {
        PageHead { feature: Feature::Stats, note: "Since May",
            RefreshButton { onclick: |()| note("refresh") }
        }
    }
}

fn open(screen: fn() -> Element) -> Page {
    Stage::new(screen, &Shelf::default()).open()
}

#[test]
fn a_page_has_one_name_everywhere_and_its_actions_in_a_fixed_order() {
    let mut page = open(stats);
    assert_eq!(page.one("h1").text(), "Stats");
    assert_eq!(page.one("header small").text(), "Since May");
    assert_eq!(pretend::title(), "Stats · Analytify");
    let buttons = page.all(".actions button");
    let names: Vec<_> = buttons.iter().map(|b| b.get("aria-label")).collect();
    assert_eq!(names, ["Refresh", "View", "Alerts for Stats"]);
    page.press("Refresh");
    assert_eq!(page.notes(), ["refresh"]);

    fn history() -> Element {
        rsx! {
            PageHead { feature: Feature::History }
        }
    }
    let page = Stage::new(history, &Shelf::default()).german().open();
    assert_eq!(page.one("h1").text(), "Hörverlauf");
    assert_eq!(pretend::title(), "Hörverlauf · Analytify");
    assert!(page.all("header small").is_empty());
}

#[test]
fn a_panel_counts_only_what_can_be_counted() {
    fn screen() -> Element {
        rsx! {
            PanelHead { title: "Songs", count: 0, button { "Sort" } }
            PanelHead { title: "Artists" }
        }
    }
    let page = open(screen);
    assert_eq!(page.texts("h2"), ["Songs 0", "Artists"]);
    assert_eq!(page.texts(".panel-head button"), ["Sort"]);
}

/// The choices of one row in the view menu and the one that is active.
fn choices(page: &Page, label: &str) -> (Vec<String>, String) {
    let rows = page.all(".segmented");
    let row = rows.iter().find(|row| row.get("aria-label") == label);
    let row = row.unwrap_or_else(|| panic!("no {label}"));
    let buttons = row.all("button");
    let active: Vec<_> = buttons
        .iter()
        .filter(|b| b.get("aria-pressed") == "true")
        .map(|b| b.text())
        .collect();
    (buttons.iter().map(|b| b.text()).collect(), active.concat())
}

#[test]
fn the_view_of_one_page_changes_nothing_else() {
    let mut page = open(stats);
    page.press("View");
    let (density, active) = choices(&page, "Density");
    assert_eq!(density, ["Default (Normal)", "Normal", "Compact"]);
    assert_eq!(active, "Default (Normal)");
    let (rows, active) = choices(&page, "Cards per row on a phone");
    assert_eq!(rows, ["Default (Auto)", "2", "3", "4", "5"]);
    assert_eq!(active, "Default (Auto)");
    let (widths, active) = choices(&page, "Width");
    assert_eq!(widths, ["Auto", "Centred", "Full width", "Two columns"]);
    assert_eq!(active, "Auto");

    page.press("3");
    page.press("Two columns");
    let chosen = page.prefs();
    let layout = chosen.layout(Feature::Stats);
    assert_eq!(layout.per_row, Some(PerRow::Three));
    assert_eq!((layout.width, layout.density), (Width::TwoColumns, None));
    assert_eq!(choices(&page, "Cards per row on a phone").1, "3");
    assert_eq!(choices(&page, "Width").1, "Two columns");
    // Rows have no cards.
    page.press("Compact");
    assert_eq!(page.all(".segmented").len(), 2);
    assert_eq!(choices(&page, "Density").1, "Compact");
    let chosen = page.prefs();
    let layout = chosen.layout(Feature::Stats);
    assert_eq!(layout.density, Some(Density::Compact));
    assert_eq!(layout.per_row, Some(PerRow::Three));
    assert_eq!(layout.width, Width::TwoColumns);
    assert_eq!(chosen.density, Density::Normal);
    assert_eq!(chosen.layouts.len(), 1);

    page.press("Normal");
    page.press("4");
    let layout = page.prefs().layout(Feature::Stats);
    assert_eq!(layout.per_row, Some(PerRow::Four));
    assert_eq!(layout.density, Some(Density::Normal));
    assert_eq!(layout.width, Width::TwoColumns);

    assert!(chosen.highlight_first);
    page.press("Highlight first place");
    assert!(!page.prefs().highlight_first);
    page.press("All views in Settings");
    assert_eq!(page.address(), "/settings/appearance");
}

#[test]
fn the_view_menu_only_offers_what_fits_the_page() {
    fn screen() -> Element {
        rsx! {
            PageHead { feature: Feature::Friends, widths: false }
        }
    }
    let mut page = Stage::new(screen, &Shelf::default())
        .german()
        .prefers(|prefs| {
            prefs.density = Density::Compact;
            prefs.per_row = PerRow::Four;
        })
        .open();
    page.press("Ansicht");
    // No width, no first place, and no cards while the usual look has none.
    assert_eq!(page.all(".segmented").len(), 1);
    assert!(page.all(".switch-row").is_empty());
    let (_, active) = choices(&page, "Darstellung");
    assert_eq!(active, "Standard (Kompakt)");
    page.press("Normal");
    let (_, active) = choices(&page, "Karten pro Zeile am Handy");
    assert_eq!(active, "Standard (4)");
}

#[test]
fn the_bell_silences_one_feature_on_this_device() {
    fn bells() -> Element {
        rsx! {
            Symbol { icon: Icon::Bell }
            Symbol { icon: Icon::BellOff }
        }
    }
    let bells = open(bells);
    let bell = |index: usize| bells.all("path")[index].get("d").to_string();
    let mut page = open(stats);
    let drawing = |page: &Page, name: &str| {
        let bells = page.all(".anchor button");
        let bell = bells.iter().find(|b| b.get("aria-label") == name);
        let bell = bell.unwrap_or_else(|| panic!("no {name}"));
        bell.one("path").get("d").to_string()
    };
    assert_eq!(drawing(&page, "Alerts for Stats"), bell(0));
    page.press("Alerts for Stats");
    // Looking at it changes nothing.
    assert!(page.prefs().muted.is_empty());
    assert_eq!(page.one(".switch-row").get("aria-checked"), "true");
    page.press_nth(".switch-row", 0);
    assert_eq!(page.prefs().muted, [Feature::Stats]);
    assert_eq!(page.one(".switch-row").get("aria-checked"), "false");
    let muted = "Alerts for Stats, muted on this device";
    assert_eq!(drawing(&page, muted), bell(1));
    page.press_nth(".switch-row", 0);
    assert!(page.prefs().muted.is_empty());
    page.press("All notification settings");
    assert_eq!(page.address(), "/settings/notifications");

    let mut page = Stage::new(stats, &Shelf::default()).german().open();
    page.press("Hinweise für Stats");
    page.press_nth(".switch-row", 0);
    drawing(&page, "Hinweise für Stats, stumm auf diesem Gerät");
}

#[test]
fn an_app_without_settings_leads_to_none() {
    fn screen() -> Element {
        use_context_provider(|| NoSettings);
        rsx! {
            PageHead { feature: Feature::League }
        }
    }
    let mut page = open(screen);
    let buttons = page.all(".actions button");
    let names: Vec<_> = buttons.iter().map(|b| b.get("aria-label")).collect();
    assert_eq!(names, ["View"]);
    page.press("View");
    assert!(page.all("a").is_empty());
}

#[test]
fn a_notice_names_the_page_only_if_it_stands_for_one() {
    fn screen() -> Element {
        rsx! {
            Notice { title: "Nothing here", text: "Add something", button { "Add" } }
            Notice { title: "Short" }
        }
    }
    let page = open(screen);
    assert_eq!(page.texts(".notice strong"), ["Nothing here", "Short"]);
    assert_eq!(page.texts(".notice p"), ["Add something"]);
    assert_eq!(page.texts(".notice button"), ["Add"]);
    assert!(page.all("h1").is_empty());
    assert_eq!(pretend::title(), "");

    fn whole() -> Element {
        rsx! {
            Notice { title: "Not found", page: true }
        }
    }
    let page = open(whole);
    assert_eq!(page.texts("h1"), ["Not found"]);
    assert!(page.all("strong").is_empty());
    assert_eq!(pretend::title(), "Not found · Analytify");
}

fn songs() -> Element {
    let songs = use_load(|| (), |source, ()| source.playlist_songs("one"));
    let renewing = use_ui().renewing;
    rsx! {
        LoadState { of: songs }
        if songs.data.read().is_some() {
            p { class: "songs", "Songs" }
        }
        if renewing() {
            p { class: "renewing" }
        }
        button { onclick: move |_| songs.retry(), "Again" }
    }
}

fn one() -> Shelf {
    Shelf::default().with(playlist("One"), &[song("a", &[])])
}

#[test]
fn whoever_waits_sees_that_something_happens() {
    let shelf = one();
    shelf.is_slow(true);
    let mut page = Stage::new(songs, &shelf).open();
    let state = |page: &Page| {
        (
            page.texts("p.notice").concat(),
            page.texts("p.note").concat(),
        )
    };
    assert_eq!(state(&page), ("Loading…".into(), String::new()));
    shelf.is_slow(false);
    page.settle();
    assert_eq!(state(&page), (String::new(), String::new()));
    // What is there stays while the new answer is on its way.
    shelf.is_slow(true);
    page.press("Again");
    assert_eq!(state(&page), (String::new(), "Refreshing…".into()));
    assert_eq!(page.texts(".songs"), ["Songs"]);
}

#[test]
fn a_failure_says_what_helps_and_keeps_what_is_there() {
    let shelf = one();
    shelf.fails(SourceError::Offline);
    let mut page = Stage::new(songs, &shelf).open();
    let text = "Check your internet connection.";
    assert_eq!(page.texts(".notice strong"), ["No connection"]);
    let read_aloud = page.all("div");
    let read_aloud = read_aloud.iter().find(|div| div.get("role") == "alert");
    assert!(read_aloud.unwrap().text().starts_with("No connection"));
    assert_eq!(page.texts(".notice p"), [text]);
    shelf.fails(None);
    page.press("Try again");
    assert!(page.all(".notice").is_empty());
    assert_eq!(page.texts(".songs"), ["Songs"]);

    shelf.fails(SourceError::Offline);
    page.press("Again");
    let kept = format!("{text} You are seeing the last loaded result.");
    assert_eq!(page.texts(".notice p"), [kept]);
    assert_eq!(page.texts(".songs"), ["Songs"]);
}

#[test]
fn an_ended_sign_in_asks_for_a_new_one_and_what_is_missing_for_nothing() {
    let shelf = one();
    shelf.fails(SourceError::Reconnect);
    let mut page = Stage::new(songs, &shelf).open();
    assert_eq!(page.texts(".notice button"), ["Reconnect"]);
    assert!(page.all(".renewing").is_empty());
    page.press("Reconnect");
    assert_eq!(page.all(".renewing").len(), 1);

    shelf.fails(SourceError::Unsupported);
    let page = Stage::new(songs, &shelf).open();
    assert_eq!(page.texts(".notice strong"), ["Not available"]);
    assert!(page.all(".notice button").is_empty());
}

#[test]
fn every_failure_has_its_own_words() {
    use SourceError::*;
    let all = [
        Offline,
        Unreadable,
        Reconnect,
        Denied,
        Busy,
        UsedUp,
        Failed,
        Permission,
        Unsupported,
    ];
    let words = [Language::De, Language::En].map(|l| all.map(|error| explain(error, l)));
    let words: HashSet<_> = words.iter().flatten().collect();
    assert_eq!(words.len(), 2 * all.len());
    assert!(
        words
            .iter()
            .all(|(title, text)| title.len() > 5 && text.ends_with('.'))
    );
}

/// The name of the app, and whether the A of the start has arrived.
fn name() -> Element {
    start(true)
}

/// The app starts on a page without its name.
fn later_name() -> Element {
    start(false)
}

fn start(with_name: bool) -> Element {
    // The start goes on for a while. After more than a minute it has given up.
    let arrival = Arrival::provide(|| {
        Box::pin(async {
            analytify_platform::pause(std::time::Duration::from_secs(60)).await;
            analytify_platform::is_online()
        })
    });
    let mut shown = use_signal(|| with_name);
    rsx! {
        main { ..arrival.listener(),
            if shown() {
                Wordmark {}
            }
            button { onclick: move |_| shown.toggle(), "Toggle" }
            if arrival.is_over() {
                p { class: "landed" }
            }
        }
    }
}

/// How the name looks, whether the A has landed and whether the page waits for an animation.
fn flight(page: &Page) -> (String, bool, bool) {
    let class = page.one(".wordmark").get("class");
    let class = class.trim_start_matches("wordmark").trim().to_string();
    (class, landed(page), waits(page))
}
fn landed(page: &Page) -> bool {
    !page.all(".landed").is_empty()
}
fn waits(page: &Page) -> bool {
    page.one("main").hears("onanimationend")
}

const PLACE: [f64; 4] = [10.0, 20.0, 171.7, 40.0];

#[test]
fn the_a_of_the_start_flies_into_the_name() {
    let mut page = Stage::new(name, &Shelf::default()).placed(PLACE).open();
    assert_eq!(flight(&page), ("arriving".into(), false, true));
    assert_eq!(page.one(".wordmark").get("aria-label"), "Analytify");
    let art = page.one(".wordmark").get("dangerous_inner_html");
    assert!(art.contains("currentColor") && !art.contains("<title>"));

    pretend::a_minute_passes();
    page.settle();
    assert_eq!(flight(&page), ("flying".into(), false, true));
    let way = page.one("style").get("dangerous_inner_html").to_string();
    assert!(way.starts_with("#splash{--x:33.1"), "{way}");
    assert!(
        way.contains("px;--y:40.3") && way.contains("px;--size:41.5"),
        "{way}"
    );

    // Something else on the page moves as well.
    page.animation_ends("main", "fade");
    assert_eq!(flight(&page), ("flying".into(), false, true));
    page.animation_ends("main", "replaced");
    assert_eq!(flight(&page), (String::new(), true, false));
    assert!(page.all("style").is_empty());
    // Only once.
    page.press("Toggle");
    page.press("Toggle");
    assert_eq!(flight(&page), (String::new(), true, false));
}

#[test]
fn a_name_that_is_gone_ends_the_flight() {
    let mut page = Stage::new(name, &Shelf::default()).placed(PLACE).open();
    pretend::a_minute_passes();
    page.settle();
    page.press("Toggle");
    assert!(landed(&page) && !waits(&page));

    // Before the A was on its way, it has not arrived.
    let mut page = Stage::new(name, &Shelf::default()).placed(PLACE).open();
    page.press("Toggle");
    assert!(!landed(&page) && !waits(&page));
}

#[test]
fn a_name_without_a_flight_simply_shows() {
    let nothing = (String::new(), false, false);
    // The start is over before the name is ready.
    let mut page = Stage::new(name, &Shelf::default()).placed(PLACE).open();
    page.animation_ends("main", "unseen");
    assert_eq!(flight(&page), nothing);
    pretend::a_minute_passes();
    page.settle();
    assert_eq!(flight(&page), nothing);

    // The start says no, nobody knows the place, or the name has no size.
    pretend::lose_connection(true);
    let mut page = Stage::new(name, &Shelf::default()).placed(PLACE).open();
    pretend::a_minute_passes();
    page.settle();
    assert_eq!(flight(&page), nothing);
    pretend::lose_connection(false);
    let hidden = [0.0; 4];
    let stage = || Stage::new(name, &Shelf::default());
    for stage in [stage(), stage().placed(hidden)] {
        let mut page = stage.open();
        pretend::a_minute_passes();
        page.settle();
        assert_eq!(flight(&page), nothing);
    }

    // Only the first picture of the app has the start above it.
    let mut page = Stage::new(later_name, &Shelf::default())
        .placed(PLACE)
        .open();
    page.press("Toggle");
    assert_eq!(flight(&page), nothing);

    // Someone who wants less motion gets none.
    let still = Stage::new(name, &Shelf::default()).prefers(|prefs| prefs.less_motion = true);
    assert_eq!(flight(&still.placed(PLACE).open()), nothing);
}

#[test]
fn trying_again_works_more_than_once() {
    let shelf = one();
    let mut page = Stage::new(songs, &shelf).open();
    shelf.asked();
    page.press("Again");
    page.press("Again");
    assert_eq!(shelf.asked(), ["refresh", "one", "refresh", "one"]);
}
