//! The switches for sync and collecting under **Sync & automatic collection**.

use super::page::{Node, draw_part, open};
use analytify_core::{Date, Moment, Source};
use analytify_sample::SampleSource;
use analytify_settings::{Collecting, Online, OnlineProblem, OnlineState, Reach, SyncSettings};
use analytify_ui::{Language, Preferences, provide_ui};
use dioxus::prelude::*;

#[test]
fn the_sample_never_goes_online() {
    let page = open("/settings/sync");
    let switches = page.all("button.switch-row");
    assert_eq!(switches.len(), 2);
    for switch in switches {
        assert_eq!(switch.get("aria-checked"), "false");
        assert!(switch.get("disabled") == "true");
        assert!(switch.text().contains("nicht mit dem Beispiel"));
    }
}

fn page(state: OnlineState) -> Element {
    provide_ui(
        Preferences::default,
        || Language::En,
        || true,
        || Source::new(SampleSource::default()),
    );
    let online = Online {
        state,
        look: EventHandler::new(|()| {}),
        sync: EventHandler::new(|_| {}),
        collect: EventHandler::new(|_| {}),
        sync_now: EventHandler::new(|()| {}),
        delete: EventHandler::new(|()| {}),
    };
    rsx! {
        SyncSettings { online }
    }
}

/// Whether each switch is on and can be used, and what it says.
fn switches(page: &Node) -> Vec<(bool, bool, String)> {
    let read = |s: &&Node| {
        (
            s.get("aria-checked") == "true",
            s.get("disabled") != "true",
            s.text(),
        )
    };
    page.all("button.switch-row").iter().map(read).collect()
}

fn noon() -> Option<Moment> {
    Some(Moment::new(Date::new(2026, 5, 14), 12, 0))
}

#[test]
fn both_switches_are_off_until_someone_turns_them_on() {
    let page = draw_part(|| {
        page(OnlineState {
            reach: Reach::Ready,
            ..Default::default()
        })
    });
    let texts = ["Sync rankings and plays", "Collect automatically"];
    let expected = texts.map(|text| (false, true, text.to_string()));
    assert_eq!(switches(&page), expected);
    assert!(page.texts("button").iter().all(|b| !b.contains('…')));
}

#[test]
fn what_is_on_says_when_it_last_worked() {
    let page = draw_part(|| {
        page(OnlineState {
            reach: Reach::Ready,
            sync: true,
            synced: noon(),
            collecting: Some(Collecting {
                last: noon(),
                problem: None,
            }),
            known: true,
            ..Default::default()
        })
    });
    let shown = switches(&page);
    assert!(shown.iter().all(|(on, usable, _)| *on && *usable));
    assert!(shown[0].2.contains("Last synced: 14 May, 12:00"));
    assert!(shown[1].2.contains("Last collected: 14 May, 12:00"));
    let buttons = page.texts("button");
    for name in ["Sync now", "Delete online data…"] {
        assert!(buttons.iter().any(|b| b == name), "{buttons:?}");
    }
}

/// Turning something off has to work even if the server is gone for good.
#[test]
fn without_the_server_nothing_can_be_turned_on_but_everything_off() {
    let page = draw_part(|| {
        page(OnlineState {
            reach: Reach::Away(OnlineProblem::Missing),
            sync: true,
            known: true,
            ..Default::default()
        })
    });
    let [sync, collecting] = switches(&page).try_into().unwrap();
    assert!(sync.0 && sync.1);
    assert!(!collecting.0 && !collecting.1);
    for (_, _, text) in [sync, collecting] {
        assert!(text.contains("does not have a server"), "{text}");
    }
}

/// Spotify ends every permission after half a year.
#[test]
fn a_permission_that_ended_can_be_given_again() {
    let page = draw_part(|| {
        page(OnlineState {
            reach: Reach::Ready,
            collecting: Some(Collecting {
                last: noon(),
                problem: Some(OnlineProblem::Reconnect),
            }),
            known: true,
            ..Default::default()
        })
    });
    assert!(
        switches(&page)[1]
            .2
            .contains("Spotify needs your permission")
    );
    assert!(
        page.texts("button")
            .contains(&"Allow at Spotify…".to_string())
    );
}
