//! Nobody loses their place: in a list, in the navigation, in a form and with the keyboard.
use crate::{
    connect, key,
    look::{PHONE, sample},
    support::Browser,
};
use serde_json::json;

const WIDE: (u32, u32) = (1320, 900);
const TAB: &str =
    "[...document.querySelectorAll('.tabs [aria-current=page],.bottom [aria-current=page]')]
        .filter(e=>e.getClientRects().length).map(e=>e.innerText.split('\\n')[0]).join()";

fn back(page: &mut Browser) {
    page.js("history.back()");
}

/// Presses an element the way a finger or a mouse does, without scrolling to it first.
fn press(page: &mut Browser, element: &str) {
    page.settle();
    let at = page.js(&format!(
        "(r=>[r.x+r.width/2,r.y+r.height/2])({element}.getBoundingClientRect())"
    ));
    for event in ["mousePressed", "mouseReleased"] {
        page.call(
            "Input.dispatchMouseEvent",
            json!({"type":event,"button":"left","clickCount":1,"x":at[0],"y":at[1]}),
        );
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn details_open_without_moving_the_list() {
    for size in [WIDE, PHONE] {
        let mut page = sample(size);
        for number in [60, 61] {
            let entry = format!("document.querySelectorAll('.ranking .entry')[{number}]");
            if number == 60 {
                page.js(&format!("{entry}.scrollIntoView({{block:'center'}})"));
            } else if size == PHONE {
                // The sheet covers the list.
                break;
            }
            let top = format!("{entry}.getBoundingClientRect().top");
            page.js(&format!("window.before={top}"));
            press(&mut page, &entry);
            page.wait(&format!(
                "{entry}.closest('.item').classList.contains('active') && !!document.querySelector('.details')"
            ));
            page.wait(&format!("Math.abs({top}-window.before)<3"));
            page.settle();
            page.wait(&format!("Math.abs({top}-window.before)<3"));
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_arrow_and_the_back_button_do_the_same() {
    let mut page = sample(PHONE);
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.click("Songs for Long Trains");
    page.expect_page("/playlists/commute", "Songs for Long Trains");
    page.click("Back");
    page.expect_page("/playlists", "Playlists");
    page.wait("scrollY>300");
    // The arrow left nothing behind that leads into the playlist again.
    back(&mut page);
    page.expect_page("/stats", "Stats");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_arrow_leads_back_to_where_a_shortcut_was_used() {
    let mut page = sample(PHONE);
    page.click("View");
    page.click("All views in Settings");
    page.expect_page("/settings/appearance", "Appearance");
    page.click("Back");
    page.expect_page("/stats", "Stats");
}

/// Someone who came from elsewhere still gets to the page above, and not around in circles.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_arrow_leads_up_after_a_link_from_outside() {
    let mut page = sample(PHONE);
    page.visit("/playlists/night");
    page.expect_page("/playlists/night", "Night Drive");
    let before = page.js("history.length");
    page.click("Back");
    page.expect_page("/playlists", "Playlists");
    assert_eq!(page.js("history.length"), before);
    page.js("sessionStorage.clear()");
    page.visit("/");
    page.click("Connect Spotify");
    page.expect_page("/setup", "Connect Spotify");
    page.click("Back");
    page.wait("location.pathname==='/' && !!document.querySelector('.login-card')");
    back(&mut page);
    page.wait("location.pathname!=='/setup' && location.pathname!=='/'");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_navigation_keeps_its_place_inside_a_page() {
    for size in [WIDE, PHONE] {
        let mut page = sample(size);
        page.click("Overgrown");
        page.wait("!!document.querySelector('.details')");
        assert_eq!(page.js(TAB), "Stats");
        back(&mut page);
        page.wait("!document.querySelector('.details')");
        page.click("Playlists");
        page.expect_page("/playlists", "Playlists");
        page.click("Night Drive");
        page.expect_page("/playlists/night", "Night Drive");
        assert_eq!(page.js(TAB), "Playlists");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_current_tab_leads_to_the_top() {
    let mut page = sample(PHONE);
    page.js("scrollTo(0,2000)");
    page.wait("scrollY===2000");
    press(
        &mut page,
        "document.querySelector('.bottom .destination[aria-current=page]')",
    );
    page.wait("scrollY===0");
    assert_eq!(page.js("location.pathname"), "/stats");
}

/// The installed apps have a history without places. There the app names each change of the page.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn an_installed_app_opens_a_page_at_its_top_and_comes_back_to_its_place() {
    let mut page = sample(PHONE);
    let title = "document.querySelector('h1')";
    page.js("scrollTo(0,1500)");
    page.js(&format!("{title}.click(); openPage(0,1,false)"));
    page.wait("scrollY===0");
    page.js(&format!(
        "scrollTo(0,300); {title}.click(); openPage(1,2,false)"
    ));
    page.wait("scrollY===0");
    page.js("dispatchEvent(new Event('analytify-back')); openPage(2,1,true)");
    page.wait("scrollY===300");
    // The list may still be loading.
    page.js(&format!(
        "{title}.click(); document.querySelector('.split').style.display='none'; openPage(1,0,true);
        setTimeout(()=>document.querySelector('.split').style.display='',300)"
    ));
    page.wait("scrollY===1500");
    // Whoever scrolls on their own is left alone.
    page.js("openPage(0,1,false); dispatchEvent(new Event('wheel')); scrollTo(0,700)");
    page.wait("new Promise(done=>setTimeout(()=>done(scrollY===700),300))");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_wrong_client_id_is_corrected_in_its_field() {
    let mut page = Browser::open();
    page.resize(PHONE.0, PHONE.1);
    page.click("Connect Spotify");
    page.expect_page("/setup", "Connect Spotify");
    let field = "document.querySelector('.setup input:not([readonly])')";
    page.click("Accept the terms and connect Spotify");
    page.wait(&format!("document.activeElement==={field}"));
    page.wait(&format!(
        "{field}.getAttribute('aria-invalid')==='true' &&
        document.getElementById({field}.getAttribute('aria-describedby')).innerText.includes('32 characters')"
    ));
    assert_eq!(
        page.js("document.querySelectorAll('[role=alert]').length"),
        1
    );
    // Nobody has agreed to anything yet.
    assert_eq!(
        page.js("localStorage.getItem('analytify.agreement')"),
        json!(null)
    );
    assert_eq!(page.js(&format!("{field}.autocapitalize")), "none");
    page.call("Input.insertText", json!({"text":"abc"}));
    page.wait(&format!(
        "!document.querySelector('[role=alert]') && {field}.getAttribute('aria-invalid')!=='true'"
    ));
    key(&mut page, "Enter", 13, false);
    page.wait("!!document.querySelector('[role=alert]')");
    page.click("Back");
    page.wait("!!document.querySelector('.login-card') && !document.querySelector('[role=alert]')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_search_key_puts_the_keyboard_of_a_phone_away() {
    for phone in [true, false] {
        let mut page = sample(PHONE);
        page.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":PHONE.0,"height":PHONE.1,"deviceScaleFactor":1,"mobile":phone}),
        );
        page.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":phone}),
        );
        page.js("document.querySelector('.search input').focus()");
        page.call("Input.insertText", json!({"text":"juno"}));
        key(&mut page, "Enter", 13, false);
        page.wait(&format!(
            "(document.activeElement===document.querySelector('.search input'))==={}",
            !phone
        ));
        page.wait("document.querySelectorAll('.ranking .item').length===5");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_keyboard_stays_where_a_button_disappeared() {
    let mut page = sample(WIDE);
    for (tab, button, part) in [
        ("Friends, 1 waiting", "Accept", ".requests"),
        ("Sharing, 1 waiting", "Accept", ".pending"),
    ] {
        page.click(tab);
        page.wait(&format!("!!document.querySelector({part:?})"));
        page.js(&format!(
            "[...document.querySelectorAll('{part} button')].find(b=>b.innerText==={button:?}).focus()"
        ));
        key(&mut page, "Enter", 13, false);
        page.wait(&format!("document.activeElement.matches({part:?})"));
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn one_answer_looks_like_one_answer() {
    let mut page = sample(PHONE);
    page.visit("/sharing");
    page.click("Share");
    let chosen = "[...document.querySelectorAll('[role=dialog] input[type=radio]:checked')].map(e=>e.closest('label').innerText.split('\\n')[0]).join()";
    for (choose, now) in [
        ("Aylin", "Aylin"),
        ("Jonas", "Jonas"),
        ("My stats", "Jonas,My stats"),
        ("Night Drive", "Jonas,Night Drive"),
    ] {
        let label = format!(
            "[...document.querySelectorAll('[role=dialog] label')].find(e=>e.innerText.startsWith({choose:?}))"
        );
        page.js(&format!("{label}.scrollIntoView({{block:'center'}})"));
        press(&mut page, &label);
        page.wait(&format!("{chosen}==={now:?}"));
    }
    // The arrow keys move the choice within its own question.
    key(&mut page, "ArrowDown", 40, false);
    page.wait(&format!("{chosen}==='Jonas,Küchenparty'"));
    page.wait("!document.querySelector('[role=dialog]').innerText.includes('„')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_page_that_is_not_there_has_a_name_of_its_own() {
    let mut page = sample(WIDE);
    for (path, name) in [
        ("/nothing", "This page does not exist"),
        ("/playlists/gone", "This playlist is not here"),
    ] {
        page.js(&format!(
            "history.pushState(null,'',{path:?});dispatchEvent(new PopStateEvent('popstate'))"
        ));
        page.expect_page(path, name);
        page.wait(&format!("document.title==='{name} · Analytify'"));
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn only_pages_that_exist_can_be_arranged() {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    page.expect_page("/stats", "Stats");
    page.visit("/settings/appearance");
    page.expect_page("/settings/appearance", "Appearance");
    let lists = "[...document.querySelectorAll('.order')].map(o=>[...o.querySelectorAll('li>.grow')].map(e=>e.innerText).join()).join('|')";
    page.wait(&format!(
        "{lists}==='Stats,History,Playlists|Stats,History,Playlists'"
    ));
    assert_eq!(page.js("document.body.innerText.includes('“More”')"), false);
    page.click("Playlists: move up");
    page.wait(&format!("{lists}.includes('Stats,Playlists,History')"));
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_note_about_sample_data_is_a_region_with_a_name() {
    let mut page = sample(PHONE);
    page.wait("document.querySelector('.sample-note').matches('aside[aria-label]')");
}
