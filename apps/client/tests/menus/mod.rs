//! Fields to pick one of several values. They open a menu of the app and not the one of the system,
//! which knows neither the colours nor the shapes of the app.
use crate::{
    connect, key,
    look::{PHONE, place, sample, style},
    support::Browser,
};
use serde_json::json;

const DESKTOP: (u32, u32) = (1320, 944);
const MENU: &str = ".anchor .popover";
const PERIOD: &str = "Period of the ranking";

fn button(name: &str) -> String {
    format!("button[aria-haspopup=dialog][aria-label^={name:?}]")
}

fn open(page: &mut Browser, name: &str, value: &str) {
    page.click(&format!("{name}: {value}"));
    page.wait(&format!(
        "document.querySelector({MENU:?})?.contains(document.activeElement)"
    ));
    page.settle();
}

/// The menu is gone, the button has the focus again and shows the value.
fn shows(page: &mut Browser, name: &str, value: &str) {
    page.wait(&format!(
        "!document.querySelector({MENU:?}) && (e=>e.matches({:?}) && e.innerText.trim()==={value:?})(document.activeElement)",
        button(name)
    ));
}

fn choices(page: &mut Browser) -> serde_json::Value {
    page.js(&format!(
        "[...document.querySelectorAll('{MENU} .choice-row')].map(e=>[e.innerText.trim(), e.ariaPressed])"
    ))
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_period_opens_a_sheet_of_the_app_on_a_phone() {
    let mut page = sample(PHONE);
    assert_eq!(page.js("document.querySelectorAll('select').length"), 0);
    open(&mut page, PERIOD, "4 weeks");
    assert_eq!(
        choices(&mut page),
        json!([
            ["4 weeks", "true"],
            ["6 months", "false"],
            ["1 year", "false"]
        ])
    );
    let [left, top, width, height] = place(&mut page, MENU);
    let wide = page.js("document.documentElement.clientWidth").as_f64();
    assert_eq!((left, Some(width)), (0.0, wide), "as wide as the screen");
    assert!((top + height - 874.0).abs() < 1.0, "stands on the edge");
    assert_eq!(style(&mut page, MENU, "border-top-left-radius"), "24px");

    page.click("6 months");
    shows(&mut page, PERIOD, "6 months");
    open(&mut page, PERIOD, "6 months");
    key(&mut page, "Escape", 27, false);
    shows(&mut page, PERIOD, "6 months");
}

/// With Spotify there is no day to pick and nothing to compare with.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_period_alone_is_as_small_as_its_text() {
    let mut page = Browser::open();
    page.resize(PHONE.0, PHONE.1);
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    page.wait("!!document.querySelector('.ranking .entry strong')");
    assert_eq!(
        page.js("document.querySelector('.choices').children.length"),
        1
    );
    let [_, _, width, _] = place(&mut page, &button(PERIOD));
    assert!((80.0..160.0).contains(&width), "{width} wide");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_period_opens_a_menu_below_its_button_on_a_computer() {
    let mut page = sample(DESKTOP);
    open(&mut page, PERIOD, "4 weeks");
    let [left, top, _, height] = place(&mut page, &button(PERIOD));
    let menu = place(&mut page, MENU);
    assert!((menu[0] - left).abs() < 1.0, "starts where the button does");
    assert!((4.0..=14.0).contains(&(menu[1] - top - height)), "{menu:?}");
    page.click("1 year");
    shows(&mut page, PERIOD, "1 year");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_feature_gets_its_own_layout_from_a_menu() {
    for size in [PHONE, DESKTOP] {
        let mut page = sample(size);
        page.visit("/settings/appearance");
        page.wait("!!document.querySelector('.swatches button')");
        assert_eq!(page.js("document.querySelectorAll('select').length"), 0);
        open(&mut page, "History", "Use default");
        let [left, _, width, _] = place(&mut page, MENU);
        assert!(left >= 0.0 && left + width <= f64::from(size.0));
        // The page behind the menu has a button with the same name.
        page.js(&format!(
            "[...document.querySelectorAll('{MENU} .choice-row')].at(-1).click()"
        ));
        shows(&mut page, "History", "Compact");
        page.wait("localStorage.getItem('analytify.preferences').includes('Compact')");
        page.reload();
        page.wait("!!document.querySelector('button[aria-label=\"History: Compact\"]')");
    }
}

/// The dialog neither cuts the menu off nor closes together with it.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_menu_inside_a_dialog_can_be_reached_completely() {
    const ZONE: &str = "Time zone for the reset";
    for size in [PHONE, DESKTOP] {
        let mut page = sample(size);
        page.visit("/league");
        page.expect_page("/league", "Song League");
        page.click("New league");
        page.wait("!!document.querySelector('.dialog input')");
        assert_eq!(page.js("document.querySelectorAll('select').length"), 0);
        open(&mut page, ZONE, "Europe/Vienna");
        let reached = page.js(&format!(
            "[...document.querySelectorAll('{MENU} button')].map(e=>{{const r=e.getBoundingClientRect();return e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))}})"
        ));
        assert_eq!(reached, json!([true, true, true, true, true, true]));
        let corner = style(
            &mut page,
            ".dialog .anchor .backdrop",
            "border-top-left-radius",
        );
        assert_eq!(corner, "20px", "the shade has the shape of the dialog");
        key(&mut page, "Escape", 27, false);
        shows(&mut page, ZONE, "Europe/Vienna");
        open(&mut page, ZONE, "Europe/Vienna");
        page.click("Asia/Tokyo");
        shows(&mut page, ZONE, "Asia/Tokyo");
        assert_eq!(page.js("!!document.querySelector('.dialog input')"), true);
    }
}

/// Under a phone's thumb there is only what the person wants there.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_bottom_bar_shows_what_was_chosen_for_it() {
    const BAR: &str = "[...document.querySelectorAll('.bottom .destination span:not(.badge)')].map(e=>e.innerText).join()";
    let mut page = Browser::open();
    page.resize(PHONE.0, PHONE.1);
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    page.expect_page("/stats", "Stats");
    page.wait(&format!("{BAR}==='Stats,History,Playlists'"));
    page.click("Open menu");
    page.wait("document.querySelector('.menu nav')?.innerText.includes('Settings')");
    assert_eq!(
        page.js("/customi[sz]e/i.test(document.querySelector('.menu nav').innerText)"),
        false
    );
    page.click("Close");
    page.click("Settings");
    page.expect_page("/settings", "Settings");
    page.click("Navigation");
    page.expect_page("/settings/navigation", "Navigation");

    page.click("Stats: remove from the bar");
    page.wait(&format!("{BAR}==='History,Playlists,More'"));
    page.click("Playlists: move up");
    page.wait(&format!("{BAR}==='Playlists,History,More'"));
    page.reload();
    page.wait(&format!("{BAR}==='Playlists,History,More'"));
    page.click("Playlists: remove from the bar");
    page.wait(&format!("{BAR}==='History,More'"));
    page.wait("document.querySelector('[aria-label=\"History: remove from the bar\"]').disabled");
    page.click("Stats: Add");
    page.wait(&format!("{BAR}==='History,Stats,More'"));
    // What is not in the bar can still be opened.
    page.click("More");
    page.wait("document.querySelector('.menu nav')?.innerText.includes('Playlists')");
    page.click("Close");
    page.click("Restore defaults");
    page.wait(&format!("{BAR}==='Stats,History,Playlists'"));
}
