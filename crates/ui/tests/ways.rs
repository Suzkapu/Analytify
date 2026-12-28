//! The ways between pages: links, Back and the page above.

use analytify_stage::{Page, Shelf, Stage, note};
use analytify_ui::{Link, Trail, go_back, leave_page, open_page, replace_page};
use dioxus::prelude::*;

/// Every address shows the same links. The trail hears of every address, as in the app.
fn screen() -> Element {
    let trail = Trail::provide();
    let here = router().full_route_string();
    if let Some(way) = trail.arrive(&here) {
        let sign = if way.back { "back" } else { "on" };
        note(format!("{sign} {} {}", way.from, way.to));
    }
    links()
}

fn links() -> Element {
    rsx! {
        Link { to: "/list", "List" }
        Link { to: "/list/one", class: "entry", id: "one", "One" }
        Link { to: "/other", "Other" }
        Link { to: "/list", up: true, "Up" }
        Link { to: "/home", back: true, "Leave" }
        Link { to: "/home", "Home" }
        Link { to: "/other", "aria-current": "step", "Marked" }
        Link { to: NavigationTarget::<String>::External("https://music.example/a".into()), "Away" }
        button { onclick: |_| go_back(), "Go back" }
        button { onclick: |_| open_page("/open"), "Open" }
        button { onclick: |_| replace_page("/instead"), "Instead" }
        button { onclick: |_| leave_page("/home"), "Leave by button" }
    }
}

fn open() -> Page {
    Stage::new(screen, &Shelf::default()).open()
}

fn link<'a>(page: &'a Page, text: &str) -> &'a analytify_stage::Node {
    let links = page.all("a");
    links.into_iter().find(|a| a.text() == text).unwrap()
}

#[test]
fn a_link_opens_its_page_and_leaves_new_tabs_to_the_browser() {
    let mut page = open();
    let one = link(&page, "One");
    assert_eq!((one.get("href"), one.get("class")), ("/list/one", "entry"));
    assert_eq!((one.get("id"), one.get("rel")), ("one", ""));
    page.press_with_control("One");
    page.press_with_the_wheel("One");
    assert_eq!(page.address(), "/here");
    page.press("One");
    assert_eq!(page.address(), "/list/one");
    assert_eq!(page.notes(), ["on 0 1"]);
}

#[test]
fn a_link_to_another_website_is_none_of_our_pages() {
    let mut page = open();
    let away = link(&page, "Away");
    assert_eq!(away.get("href"), "https://music.example/a");
    assert_eq!(away.get("rel"), "noopener noreferrer");
    page.press("Away");
    assert_eq!(page.address(), "/here");
    assert!(!page.can_go_back());
}

#[test]
fn a_link_to_this_page_says_so_and_opens_nothing() {
    let mut page = open();
    page.press("Other");
    let marks = |page: &Page, text: &str| {
        let link = link(page, text);
        let marks = ["aria-current", "data-here"].map(|name| link.get(name).to_string());
        marks.join(" ")
    };
    assert_eq!(marks(&page, "Other"), "page true");
    // Its own mark stays the only one.
    assert_eq!(marks(&page, "Marked"), "step true");
    assert_eq!(marks(&page, "List"), " ");
    page.press("Other");
    page.browser_back();
    assert_eq!(page.address(), "/here");
    assert!(!page.can_go_back());
    assert_eq!(marks(&page, "Marked"), "step ");
}

#[test]
fn the_page_above_is_the_way_back_only_if_someone_came_from_there() {
    let mut page = open();
    page.press("List");
    page.press("One");
    page.press("Up");
    assert_eq!(page.address(), "/list");
    assert_eq!(page.notes(), ["on 0 1", "on 1 2", "back 2 1"]);
    page.browser_back();
    assert_eq!(page.address(), "/here");
    assert_eq!(page.notes(), ["back 1 0"]);

    // From elsewhere it takes the place of the page.
    page.press("Other");
    page.press("One");
    page.press("Up");
    assert_eq!(page.address(), "/list");
    page.browser_back();
    assert_eq!(page.address(), "/other");

    // The app started on the page below.
    let mut page = open();
    page.press("Up");
    assert_eq!(page.address(), "/list");
    assert!(!page.can_go_back());
}

#[test]
fn leaving_leads_to_the_page_before_or_home() {
    for leave in ["Leave", "Leave by button"] {
        let mut page = open();
        page.press("Other");
        page.press(leave);
        assert_eq!(page.address(), "/here");
        assert!(!page.can_go_back());
        page.press(leave);
        assert_eq!(page.address(), "/home");
        assert!(!page.can_go_back());
    }
}

#[test]
fn whoever_is_home_already_stays_there() {
    let mut page = open();
    page.press("Home");
    page.press("Leave");
    assert_eq!(page.address(), "/home");
    assert!(page.can_go_back());
}

#[test]
fn a_page_can_be_opened_replaced_and_left_from_the_code() {
    let mut page = open();
    page.press("Open");
    page.press("Instead");
    assert_eq!(page.address(), "/instead");
    page.press("Go back");
    assert_eq!(page.address(), "/here");
    assert_eq!(page.notes(), ["on 0 1", "on 1 1", "back 1 0"]);
}

#[test]
fn links_also_work_where_nobody_keeps_the_trail() {
    let mut page = Stage::new(links, &Shelf::default()).open();
    page.press("List");
    page.press("One");
    page.press("Up");
    assert_eq!(page.address(), "/list");
    // Without a trail nobody knows that the list was open before.
    page.press("Leave");
    assert_eq!(page.address(), "/home");
    page.browser_back();
    assert_eq!(page.address(), "/list");
}
