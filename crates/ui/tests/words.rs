//! Words, addresses and saved names that every screen takes from here.

use analytify_core::{Owner, Period, Playlist};
use analytify_stage::{Shelf, Stage, playlist};
use analytify_ui::{
    Background, Feature, Language, Loaded, Palette, Preferences, events, shift, use_load, use_ui,
};
use dioxus::prelude::*;
use std::collections::HashSet;

const BOTH: [Language; 2] = [Language::De, Language::En];

#[test]
fn a_language_is_known_by_its_code() {
    assert_eq!(BOTH.map(Language::code), ["de", "en"]);
    assert!(BOTH.iter().all(|l| Language::from_code(l.code()) == *l));
}

#[test]
fn every_page_has_a_name_and_an_address() {
    let names = |l| Feature::ALL.map(|f| f.name(l));
    let english = [
        "Stats",
        "History",
        "Playlists",
        "Compare",
        "Friends",
        "Sharing",
        "Song League",
    ];
    assert_eq!(
        names(Language::En).iter().collect::<HashSet<_>>(),
        english.iter().collect()
    );
    assert_eq!(names(Language::De).iter().collect::<HashSet<_>>().len(), 7);
    let paths = Feature::ALL.map(Feature::path);
    let expected = [
        "/stats",
        "/history",
        "/playlists",
        "/compare",
        "/friends",
        "/sharing",
        "/league",
    ];
    assert_eq!(
        paths.iter().collect::<HashSet<_>>(),
        expected.iter().collect()
    );
    let icons = Feature::ALL.map(Feature::icon);
    assert!((1..icons.len()).all(|at| !icons[..at].contains(&icons[at])));
}

#[test]
fn every_alert_keeps_its_key_and_has_a_name() {
    let keys: Vec<_> = Feature::ALL
        .iter()
        .flat_map(|f| events(*f))
        .map(|e| e.key)
        .collect();
    let keys: HashSet<_> = keys.into_iter().collect();
    // These are saved on devices.
    let expected = [
        "stats.failed",
        "stats.reconnect",
        "playlists.copy",
        "compare.invitation",
        "compare.changed",
        "compare.ready",
        "friends.request",
        "friends.accepted",
        "sharing.invitation",
        "sharing.request",
        "sharing.ended",
        "league.invitation",
        "league.round",
        "league.reminder",
        "league.results",
    ];
    assert_eq!(keys, expected.into_iter().collect());
    assert_eq!(events(Feature::Stats), events(Feature::History));
    for feature in Feature::ALL {
        for l in BOTH {
            let names: HashSet<_> = events(feature).iter().map(|e| e.name(l)).collect();
            assert_eq!(names.len(), events(feature).len(), "{feature:?}");
        }
    }
    let request = events(Feature::Friends)[0];
    assert_eq!(
        BOTH.map(|l| request.name(l)),
        ["Neue Anfrage", "New request"]
    );
}

#[test]
fn periods_playlists_and_owners_have_names_in_both_languages() {
    let periods = [Period::FourWeeks, Period::SixMonths, Period::OneYear];
    let names = |l: Language| periods.map(|period| l.period(period));
    assert_eq!(names(Language::En), ["4 weeks", "6 months", "1 year"]);
    assert_eq!(names(Language::De), ["4 Wochen", "6 Monate", "1 Jahr"]);

    let mine = playlist("Liked Songs");
    let liked = Playlist {
        favourites: true,
        ..mine.clone()
    };
    assert_eq!(BOTH.map(|l| l.playlist(&mine)), ["Liked Songs"; 2]);
    assert_eq!(
        BOTH.map(|l| l.playlist(&liked)),
        ["Lieblingssongs", "Favourite tracks"]
    );

    let owners = [
        Owner::Me,
        Owner::Other("Mira".into()),
        Owner::SharedBy("Juno".into()),
    ];
    let owners = |l: Language| owners.each_ref().map(|owner| l.owner(owner));
    assert_eq!(
        owners(Language::En),
        ["By you", "By Mira", "Shared by Juno"]
    );
    assert_eq!(
        owners(Language::De),
        ["Von dir", "Von Mira", "Geteilt von Juno"]
    );
}

#[test]
fn a_long_duration_has_hours() {
    let times = |seconds| BOTH.map(|l| l.duration(seconds));
    assert_eq!(times(0), ["0:00"; 2]);
    assert_eq!(times(3599), ["59:59"; 2]);
    assert_eq!(times(3600), ["1 Std. 0 Min.", "1 h 0 min"]);
    // 2 hours, 5 minutes and 59 seconds.
    assert_eq!(times(7559), ["2 Std. 5 Min.", "2 h 5 min"]);
}

#[test]
fn every_colour_can_be_told_apart_before_it_is_chosen() {
    let names = Palette::ALL.map(Palette::name);
    assert_eq!(names, ["Spotify", "Evergreen", "Ember", "Ocean", "Iris"]);
    assert_eq!(Palette::Iris.swatch(), "#c27dff");
    assert_eq!(
        Palette::ALL
            .map(Palette::swatch)
            .iter()
            .collect::<HashSet<_>>()
            .len(),
        5
    );
    assert_eq!(
        Background::ALL.map(Background::name),
        ["Light", "Ash", "Dark", "Onyx"]
    );
    let pages = ["#f4f4f2", "#343434", "#1c1c1c", "#000000"];
    assert_eq!(Background::ALL.map(Background::swatch), pages);
}

#[test]
fn alerts_are_silenced_one_by_one() {
    let mut prefs = Preferences::default();
    prefs.set_muted(Feature::Stats, true);
    prefs.set_muted(Feature::Friends, true);
    prefs.set_muted(Feature::Friends, true);
    assert_eq!(prefs.muted, [Feature::Stats, Feature::Friends]);
    prefs.set_muted(Feature::Friends, false);
    assert!(prefs.is_muted(Feature::Stats) && !prefs.is_muted(Feature::Friends));
    prefs.set_event("league.round", false);
    prefs.set_event("league.results", false);
    prefs.set_event("league.round", true);
    assert!(prefs.event_on("league.round") && !prefs.event_on("league.results"));
}

#[test]
fn an_entry_that_is_not_there_cannot_move() {
    let mut list = [1, 2, 3];
    for index in [3, 4, usize::MAX - 1] {
        shift(&mut list, index, false);
        shift(&mut list, index, true);
    }
    assert_eq!(list, [1, 2, 3]);
}

#[test]
fn a_page_counts_what_waits_for_an_answer() {
    fn screen() -> Element {
        let ui = use_ui();
        let mut waiting = ui.waiting;
        rsx! {
            p { "{ui.waiting_in(Feature::Friends)} {ui.waiting_in(Feature::League)}" }
            button {
                onclick: move |_| {
                    waiting.write().insert(Feature::Friends, 3);
                },
                "Ask"
            }
        }
    }
    let mut page = Stage::new(screen, &Shelf::default()).open();
    assert_eq!(page.one("p").text(), "0 0");
    page.press("Ask");
    assert_eq!(page.one("p").text(), "3 0");
}

#[test]
fn what_was_loaded_is_only_equal_to_itself() {
    fn screen() -> Element {
        let load = || use_load(|| (), |source, ()| source.playlists());
        let (one, two): (Loaded<_>, Loaded<_>) = (load(), load());
        rsx! {
            p { "{one == one.clone()} {one == two}" }
        }
    }
    let page = Stage::new(screen, &Shelf::default()).open();
    assert_eq!(page.one("p").text(), "true false");
}
