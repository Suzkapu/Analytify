//! The stage has to refuse what a person could not do, or a test would pass on a broken screen.

use analytify_core::SourceError;
use analytify_stage::{Page, Shelf, Stage, note, playlist, song};
use analytify_ui::{Confirm, LoadState, SaveCopy, SearchField, use_load, use_ui};
use dioxus::prelude::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn controls() -> Element {
    let mut on = use_signal(|| false);
    let mut text = use_signal(String::new);
    let mut asking = use_signal(|| false);
    rsx! {
        button { onclick: move |_| on.toggle(), if on() { "On" } else { "Off" } }
        button { disabled: true, onclick: move |_| note("never"), "Locked" }
        button { onclick: move |_| note("twin"), "Twin" }
        button { "aria-label": "Second", onclick: move |_| note("second"), "Twin" }
        button { "Deaf" }
        SearchField { label: "Search", value: text(), oninput: move |t| text.set(t) }
        form { onsubmit: move |_| note(format!("sent {text}")),
            button { r#type: "submit", disabled: text.read().is_empty(), "Send" }
        }
        button { onclick: move |_| asking.set(true), "Ask" }
        analytify_ui::Link { to: "/elsewhere", "Leave" }
        if asking() {
            Confirm {
                title: "Sure?",
                text: "",
                action: "Yes",
                onclose: move |()| asking.set(false),
                onconfirm: move |()| use_ui().say("Done"),
            }
        }
    }
}

fn open() -> Page {
    Stage::new(controls, &Shelf::default()).open()
}

fn refuses(act: impl FnOnce(&mut Page)) -> bool {
    let mut page = open();
    let refused = catch_unwind(AssertUnwindSafe(|| act(&mut page))).is_err();
    assert!(page.notes().is_empty(), "it happened all the same");
    refused
}

#[test]
fn pressing_a_button_changes_the_page() {
    let mut page = open();
    page.press("Off");
    assert_eq!(page.texts("button")[0], "On");
    page.press("On");
    assert_eq!(page.texts("button")[0], "Off");
    page.press("Second");
    page.press_nth("button", 2);
    assert_eq!(page.notes(), ["second", "twin"]);
    assert!(page.notes().is_empty());
}

#[test]
fn what_a_person_could_not_do_fails_the_test() {
    assert!(refuses(|page| page.press("Locked")));
    assert!(refuses(|page| page.press("Missing")));
    assert!(refuses(|page| page.press("Deaf")));
    assert!(refuses(|page| page.press_nth("button", 1)));
    assert!(refuses(|page| page.press_nth("button", 4)));
    assert!(refuses(|page| page.press_nth("button", 40)));
    assert!(refuses(|page| page.submit("Send")));
    assert!(refuses(|page| page.submit("Off")));
    assert!(refuses(|page| page.fill("Missing", "x")));
    assert!(refuses(|page| page.choose("Missing")));
    assert!(refuses(Page::escape));
    // A selector that nobody understands must not look like an element that is not there.
    for selector in ["#send", "a > b", "a, b", "[role]"] {
        assert!(
            refuses(|page| assert!(page.all(selector).is_empty())),
            "{selector}"
        );
    }
    let page = open();
    assert!(page.can_press("Off"));
    assert!(!page.can_press("Locked"));
    assert!(!page.can_press("Missing"));
}

#[test]
fn a_filled_field_can_be_sent() {
    let mut page = open();
    page.fill("Search", "abc");
    page.submit("Send");
    assert_eq!(page.notes(), ["sent abc"]);
}

#[test]
fn a_dialog_takes_the_focus_and_closes_with_escape() {
    let mut page = open();
    assert_eq!(page.dialog(), "");
    page.press("Ask");
    assert_eq!(
        (page.dialog(), page.focused()),
        ("Sure?".into(), "Sure?".into())
    );
    page.escape();
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), String::new())
    );
    page.press("Ask");
    page.press("Yes");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), "Done".into())
    );
}

#[test]
fn a_link_changes_the_address_and_keeps_the_screen() {
    let mut page = open();
    page.press("Off");
    page.press("Leave");
    assert_eq!(page.address(), "/elsewhere");
    assert_eq!(page.texts("button")[0], "On");
}

fn library() -> Element {
    let songs = use_load(|| (), |source, ()| source.playlist_songs("one"));
    let count = songs.data.read().as_ref().map(Vec::len);
    let tracks: Vec<_> = songs
        .data
        .read()
        .iter()
        .flatten()
        .map(|s| s.track.clone())
        .collect();
    rsx! {
        LoadState { of: songs }
        SaveCopy { name: "Copy", count: tracks.len(), songs: move |()| tracks.clone() }
        if let Some(count) = count {
            p { "{count} here" }
        }
    }
}

#[test]
fn the_shelf_can_be_slow_and_broken() {
    let shelf = Shelf::default().with(playlist("One"), &[song("a", &["Mira"])]);
    shelf.is_slow(true);
    let mut page = Stage::new(library, &shelf).open();
    assert!(page.all("p").iter().all(|p| p.text() != "1 here"));
    shelf.is_slow(false);
    page.settle();
    assert!(page.texts("p").contains(&"1 here".to_string()));
    assert_eq!(shelf.asked(), ["one"]);

    shelf.fails(SourceError::Failed);
    let mut page = Stage::new(library, &shelf).open();
    assert!(!page.texts("p").contains(&"1 here".to_string()));
    shelf.asked();
    shelf.fails(None);
    page.press("Try again");
    assert!(page.texts("p").contains(&"1 here".to_string()));
    assert_eq!(shelf.asked(), ["refresh", "one"]);

    shelf.keeps_closed("one", SourceError::Denied);
    let page = Stage::new(library, &shelf).open();
    assert!(!page.texts("p").contains(&"1 here".to_string()));
}

#[test]
fn the_shelf_remembers_every_copy() {
    let shelf = Shelf::default().with(playlist("One"), &[song("a", &[]), song("b", &[])]);
    let mut page = Stage::new(library, &shelf).open();
    page.press("Save a copy");
    page.fill("Name of the new playlist", "Mine");
    page.submit("Save");
    assert_eq!(
        shelf.copies(),
        [("Mine".into(), vec!["a".into(), "b".into()])]
    );
}

#[test]
fn a_page_can_be_german() {
    let page = Stage::new(library, &Shelf::default().with(playlist("One"), &[]))
        .german()
        .open();
    assert_eq!(page.texts("button"), ["Kopie speichern"]);
}

#[test]
#[should_panic(expected = "never comes to rest")]
fn a_page_that_draws_itself_forever_fails() {
    fn screen() -> Element {
        let mut count = use_signal(|| 0);
        use_effect(move || {
            let now = count();
            count.set(now + 1);
        });
        rsx! { "{count}" }
    }
    Stage::new(screen, &Shelf::default()).open();
}
