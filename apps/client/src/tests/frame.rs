//! The buttons of the window, in an app without a title bar around it.

use super::page::{Node, draw, open};
use crate::{app::App, frame::Frame};
use analytify_platform::{Store, write};
use analytify_ui::{Language, Preferences};
use dioxus::prelude::*;

/// Opens a page with sample data in a window without a title bar around it.
fn open_framed(path: &str, maximised: bool) -> Node {
    let _ = write(Store::Tab, "sample", "1");
    draw_german(if maximised { Maximised } else { Framed }, path)
}

/// The same before anyone signed in.
fn open_framed_signed_out(path: &str) -> Node {
    draw_german(Framed, path)
}

fn draw_german(window: fn() -> Element, path: &str) -> Node {
    let prefs = Preferences {
        language: Some(Language::De),
        ..Default::default()
    };
    let _ = write(Store::Device, "preferences", &prefs.to_text());
    draw(window, path)
}

#[component]
fn Framed() -> Element {
    use_hook(|| Frame::provide(|_| {}));
    rsx! {
        App {}
    }
}

#[component]
fn Maximised() -> Element {
    use_hook(|| Frame::provide(|_| {}).maximised.set(true));
    rsx! {
        App {}
    }
}

fn labels(page: &Node, buttons: &str) -> Vec<String> {
    let buttons = page.all(buttons);
    buttons
        .iter()
        .map(|button| button.get("aria-label").to_string())
        .collect()
}

#[test]
fn the_bar_of_the_app_ends_with_the_buttons_of_the_window() {
    let page = open_framed("/stats", false);
    assert_eq!(
        labels(&page, ".top-end .window-buttons button"),
        ["Minimieren", "Maximieren", "Schließen"]
    );
    assert!(page.place(".top-end a") < page.place(".window-buttons"));
    // Never twice on one page.
    assert_eq!(page.all(".window-buttons").len(), 1);
}

#[test]
fn a_window_that_fills_the_screen_offers_its_old_size() {
    let page = open_framed("/stats", true);
    assert_eq!(
        labels(&page, ".window-buttons button"),
        ["Minimieren", "Verkleinern", "Schließen"]
    );
    // There is nothing to pull at.
    assert!(page.all(".window-edges i").is_empty());
}

#[test]
fn a_page_without_the_bar_has_the_buttons_in_its_corner() {
    for path in ["/", "/setup", "/legal", "/legal/licences", "/stats"] {
        let page = open_framed_signed_out(path);
        assert_eq!(
            page.all(".window-corner .window-buttons").len(),
            1,
            "{path}"
        );
        assert_eq!(page.all(".window-buttons").len(), 1, "{path}");
    }
}

#[test]
fn every_button_can_be_pressed() {
    let page = open_framed("/stats", false);
    assert_eq!(page.listeners(".window-buttons button", "onclick"), 3);
}

#[test]
fn every_side_and_corner_changes_the_size() {
    let page = open_framed("/stats", false);
    let edges = page.all(".window-edges i");
    let edges: Vec<_> = edges.iter().map(|edge| edge.get("data-window")).collect();
    assert_eq!(edges, ["n", "e", "s", "w", "ne", "se", "sw", "nw"]);
}

#[test]
fn a_browser_or_phone_has_no_window_buttons() {
    let page = open("/stats");
    assert!(page.all(".window-buttons").is_empty());
    assert!(page.all(".window-edges").is_empty());
}

#[test]
fn each_page_with_the_bar_has_the_buttons_only_there() {
    for path in ["/stats", "/playlists/night", "/settings/legal", "/nowhere"] {
        let page = open_framed(path, false);
        assert_eq!(page.all(".top-end .window-buttons").len(), 1, "{path}");
        assert!(page.all(".window-corner").is_empty(), "{path}");
    }
    // Signed in or not, these pages have no bar.
    for path in ["/legal", "/legal/licences", "/setup"] {
        let page = open_framed(path, false);
        assert_eq!(
            page.all(".window-corner .window-buttons").len(),
            1,
            "{path}"
        );
    }
}
