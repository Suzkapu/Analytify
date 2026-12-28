//! Everything that opens above a page or passes something on.

use analytify_platform::{Handover, pretend};
use analytify_stage::{Key, Page, Shelf, Stage, note};
use analytify_ui::{Confirm, Dialog, Dropdown, FileField, Icon, InviteLink, Popover, use_ui};
use dioxus::prelude::*;

fn open(screen: fn() -> Element) -> Page {
    Stage::new(screen, &Shelf::default()).open()
}

#[test]
fn a_question_can_be_answered_or_left_in_four_ways() {
    fn screen() -> Element {
        let mut asking = use_signal(|| false);
        rsx! {
            button { onclick: move |_| asking.set(true), "Ask" }
            if asking() {
                Confirm {
                    title: "Delete it?",
                    text: "It does not come back.",
                    action: "Delete",
                    onclose: move |()| {
                        note("closed");
                        asking.set(false);
                    },
                    onconfirm: |()| note("deleted"),
                }
            }
        }
    }
    let mut page = open(screen);
    let leave: [fn(&mut Page); 4] = [
        |page| page.press("Cancel"),
        |page| page.press("Close"),
        |page| page.escape(),
        |page| page.press_nth(".backdrop", 0),
    ];
    for leave in leave {
        page.press("Ask");
        assert_eq!(page.dialog(), "Delete it?");
        assert_eq!(page.texts(".dialog p"), ["It does not come back."]);
        // Any other key is for the page.
        page.press_key("section", Key::Enter);
        assert!(page.notes().is_empty());
        leave(&mut page);
        assert_eq!(page.dialog(), "");
        assert_eq!(page.notes(), ["closed"]);
    }
    page.press("Ask");
    page.press("Delete");
    assert_eq!(page.notes(), ["closed", "deleted"]);
    assert_eq!(page.dialog(), "");
}

#[test]
fn the_keyboard_stays_inside_an_open_dialog() {
    fn screen() -> Element {
        let mut around = use_signal(|| 0);
        rsx! {
            div { onkeydown: move |_| around += 1,
                Dialog { title: "Inside", onclose: |()| note("closed"), p { "Text" } }
            }
            p { class: "around", "{around}" }
        }
    }
    let mut page = open(screen);
    assert_eq!(page.focused(), "Inside");
    let dialog = page.one("section.dialog");
    assert_eq!(dialog.get("role"), "dialog");
    assert_eq!(dialog.get("aria-modal"), "true");
    // Before the first and after the last control, Tab leads back in.
    for edge in [".overlay .sr", "section div"] {
        page.tab_to(edge);
        assert_eq!(page.focused(), "Inside", "{edge}");
    }
    page.escape();
    assert_eq!(page.notes(), ["closed"]);
    // A layer below must not close as well.
    assert_eq!(page.one(".around").text(), "0");
    page.press_key("section", Key::Enter);
    assert_eq!(page.one(".around").text(), "1");
}

fn popovers() -> Element {
    let one = use_signal(|| false);
    let two = use_signal(|| false);
    rsx! {
        Popover { title: "Filter", icon: Icon::Sliders, open: one,
            p { "Inside" }
        }
        Popover { title: "Days", icon: Icon::Calendar, text: "May", badge: 3, open: two }
    }
}

#[test]
fn a_popover_gives_the_focus_back_to_its_button() {
    let mut page = open(popovers);
    let button = |page: &Page, index: usize| {
        let button = page.all(".anchor button")[index];
        let expanded = button.get("aria-expanded") == "true";
        (
            button.get("aria-label").to_string(),
            button.text(),
            expanded,
        )
    };
    assert_eq!(button(&page, 0), ("Filter".into(), String::new(), false));
    // The visible text is the name already.
    assert_eq!(button(&page, 1), (String::new(), "May 3".into(), false));
    assert_eq!(page.all(".anchor .icon-button").len(), 1);
    // A page can have a hundred of these, so none reports itself before it was used.
    assert_eq!(page.listeners("button", "onmounted"), 0);

    page.press("Filter");
    assert!(button(&page, 0).2);
    assert_eq!(page.texts(".popover p"), ["Inside"]);
    assert_eq!(page.one("section.popover").get("aria-label"), "Filter");
    assert_eq!(page.listeners("button", "onmounted"), 1);
    page.escape();
    assert!(page.all(".popover").is_empty());
    assert_eq!(page.focused(), "Filter");
    page.press("Filter");
    page.press_in(".anchor .icon-button", "Filter");
    assert!(page.all(".popover").is_empty());

    // The panel has the focus while it is open.
    page.press("May 3");
    assert_eq!(page.focused(), "Days");
    page.press("Close");
    assert!(page.all(".popover").is_empty());
    assert_eq!(page.focused(), "May 3");
}

#[test]
fn a_field_with_a_menu_shows_and_changes_its_value() {
    fn screen() -> Element {
        let mut chosen = use_signal(|| 2);
        rsx! {
            Dropdown {
                title: "Sort",
                options: vec![(1, "Name".to_string()), (2, "Date".to_string())],
                value: chosen(),
                onchange: move |value| {
                    note(format!("chose {value}"));
                    chosen.set(value);
                },
            }
            button { onclick: move |_| chosen.set(9), "Unknown" }
        }
    }
    let mut page = open(screen);
    assert_eq!(page.one(".dropdown").text(), "Date");
    assert_eq!(page.one(".dropdown").get("aria-expanded"), "false");
    page.press("Sort: Date");
    assert_eq!(page.one(".dropdown").get("aria-expanded"), "true");
    let pressed = |page: &Page| -> Vec<bool> {
        let choices = page.all(".choice-row");
        choices
            .iter()
            .map(|c| c.get("aria-pressed") == "true")
            .collect()
    };
    assert_eq!(pressed(&page), [false, true]);
    // Only the chosen one has a check.
    assert_eq!(page.all(".choice-row svg").len(), 1);
    page.press("Name");
    assert_eq!(page.notes(), ["chose 1"]);
    assert!(page.all(".popover").is_empty());
    // The same button, which was called like this when it was opened.
    assert_eq!(page.focused(), "Sort: Date");
    page.press("Sort: Name");
    page.escape();
    assert!(page.all(".popover").is_empty() && page.notes().is_empty());
    page.press("Unknown");
    assert_eq!(page.one(".dropdown").text(), "");
}

fn messages() -> Element {
    let ui = use_ui();
    let undo = use_callback(|()| note("undone"));
    rsx! {
        button { onclick: move |_| ui.say("Saved"), "Save" }
        button { onclick: move |_| ui.say_with_undo("Removed", undo), "Remove" }
    }
}

#[test]
fn a_message_leaves_by_itself_and_can_take_something_back() {
    let mut page = open(messages);
    assert!(!page.one(".toast-area").hears("onanimationend"));
    page.press("Save");
    assert_eq!(page.message(), "Saved");
    assert!(page.all(".toast button").is_empty());
    page.animation_ends(".toast-area", "toast");
    assert_eq!(page.message(), "");
    assert!(!page.one(".toast-area").hears("onanimationend"));

    page.press("Remove");
    assert_eq!(page.message(), "Removed");
    page.press("Undo");
    assert_eq!(page.message(), "");
    assert_eq!(page.notes(), ["undone"]);
}

fn invitation() -> Element {
    rsx! {
        InviteLink { title: "Join us", link: "https://league.example/join/abc" }
    }
}

#[test]
fn an_invitation_can_be_scanned_read_and_passed_on() {
    let link = "https://league.example/join/abc";
    let mut page = open(invitation);
    assert_eq!(page.one("code").text(), link);
    let code = page.one("svg.qr");
    // 29 squares and the empty border around them.
    assert_eq!(code.get("viewBox"), "0 0 37 37");
    let path = code.one("path").get("d");
    let squares: Vec<(i32, i32)> = path
        .trim_start_matches('M')
        .split('M')
        .map(|square| {
            let place = square.strip_suffix("h1v1h-1z").unwrap();
            let (x, y) = place.split_once(' ').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    // The dark frames that a scanner looks for stand in three corners and not in the fourth.
    let dark = |x: i32, y: i32| squares.contains(&(x, y));
    for (left, top) in [(4, 4), (26, 4), (4, 26)] {
        assert!((0..7).all(|i| dark(left + i, top) && dark(left, top + i)));
        assert!(!dark(left + 1, top + 1) && dark(left + 3, top + 3));
    }
    assert!(!(0..7).all(|i| dark(26 + i, 26)));
    assert!(
        squares
            .iter()
            .all(|(x, y)| (4..33).contains(x) && (4..33).contains(y))
    );

    let says = [
        (Handover::Copied, "Link copied"),
        (
            Handover::Failed,
            "Could not copy. Select the link and copy it yourself.",
        ),
    ];
    for (end, message) in says {
        pretend::sharing_ends_with(end);
        page.press("Share link");
        assert_eq!(page.message(), message);
        assert_eq!(
            pretend::shared(),
            [("Join us".to_string(), link.to_string())]
        );
        page.animation_ends(".toast-area", "toast");
    }
    // The menu of the device was enough of an answer.
    for end in [Handover::Shared, Handover::Cancelled] {
        pretend::sharing_ends_with(end);
        page.press("Share link");
        assert_eq!(page.message(), "");
        assert_eq!(pretend::shared().len(), 1);
    }
}

#[test]
fn a_link_that_is_too_long_for_a_picture_is_still_there() {
    fn screen() -> Element {
        rsx! {
            InviteLink { title: "Join us", link: "x".repeat(5000) }
        }
    }
    let page = open(screen);
    assert!(page.all("svg.qr").is_empty());
    assert_eq!(page.one("code").text().len(), 5000);
}

#[test]
fn a_field_for_a_file_says_what_it_takes_and_can_be_off() {
    fn screen() -> Element {
        let mut off = use_signal(|| false);
        rsx! {
            FileField {
                id: "import",
                label: "Bring back",
                accept: ".json",
                disabled: off(),
                onpick: |_| note("picked"),
            }
            button { onclick: move |_| off.set(true), "Off" }
        }
    }
    let mut page = open(screen);
    let field = page.field("Bring back");
    let looks = ["id", "type", "accept", "disabled"].map(|name| field.get(name));
    assert_eq!(looks, ["import", "file", ".json", "false"]);
    // Someone changed their mind, so no file arrives.
    page.fill("import", "");
    assert!(page.notes().is_empty());
    page.press("Off");
    assert_eq!(page.field("import").get("disabled"), "true");
}
