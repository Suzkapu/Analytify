//! Exercise the release build with an isolated Chrome profile and invented data.
#![cfg(unix)]
mod cache;
mod copies;
mod genres;
mod liked;
mod look;
mod menus;
mod online;
mod pages;
mod place;
mod privacy;
mod storage;
mod support;
mod text;
mod touch;
use serde_json::json;
use support::{Browser, site::Release};

#[test]
#[ignore = "requires Chrome and a release web build"]
fn sample_navigation_survives_reload() {
    let mut page = Browser::open();
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    page.click("History");
    page.expect_page("/history", "Listening history");
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.reload();
    page.expect_page("/playlists", "Playlists");
}

fn key(page: &mut Browser, key: &str, code: u32, shift: bool) {
    for event in ["keyDown", "keyUp"] {
        page.call(
            "Input.dispatchKeyEvent",
            json!({
                "type":event,"key":key,"code":key,"windowsVirtualKeyCode":code,
                "text":if key=="Enter" && event=="keyDown" {"\r"} else {""},
                "modifiers":if shift { 8 } else { 0 }
            }),
        );
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn keyboard_activates_sample_and_escape_returns_focus_to_view() {
    let mut page = Browser::open();
    key(&mut page, "Tab", 9, false);
    page.wait("document.activeElement.matches('a[href=\"/setup\"]:focus-visible')");
    key(&mut page, "Tab", 9, false);
    key(&mut page, "Tab", 9, true);
    page.wait("document.activeElement.matches('a[href=\"/setup\"]:focus-visible')");
    for _ in 0..4 {
        if page.js("document.activeElement.innerText==='Try it with sample data'") == true {
            break;
        }
        key(&mut page, "Tab", 9, false);
    }
    page.wait("document.activeElement.matches(':focus-visible') && document.activeElement.innerText==='Try it with sample data'");
    key(&mut page, "Enter", 13, false);
    page.expect_page("/stats", "Stats");
    let trigger = "document.activeElement.matches('button[aria-label=\"View\"]:focus-visible')";
    for _ in 0..25 {
        if page.js(trigger) == true {
            break;
        }
        key(&mut page, "Tab", 9, false);
    }
    page.wait(trigger);
    page.wait("getComputedStyle(document.activeElement).outlineStyle !== 'none'");
    key(&mut page, "Enter", 13, false);
    page.wait("document.activeElement.matches('[role=dialog][aria-modal=true]')");
    key(&mut page, "Tab", 9, false);
    page.wait("document.activeElement.matches('[role=dialog] button[aria-label=\"Close\"]')");
    key(&mut page, "Escape", 27, false);
    page.wait("!document.querySelector('[role=dialog]')");
    page.wait(trigger);
}

/// The part of the page behind a dialog must stay out of reach, in both directions.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_keyboard_never_leaves_an_open_dialog() {
    let mut page = Browser::open();
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    page.click("View");
    page.wait("document.activeElement.matches('[role=dialog]')");
    for shift in [true, false] {
        for step in 0..12 {
            key(&mut page, "Tab", 9, shift);
            page.wait("new Promise(done=>setTimeout(()=>done(true),60))");
            let inside = page.js("!!document.activeElement.closest('[role=dialog]')");
            assert_eq!(inside, true, "step {step}, backwards {shift}");
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn closing_a_dialog_leads_back_to_the_button_that_opened_it() {
    let mut page = Browser::open();
    let open = |page: &mut Browser, button: &str| {
        page.click(button);
        page.wait("document.activeElement.matches('[role=dialog]')");
    };
    let back = |page: &mut Browser, button: &str| {
        page.wait(&format!(
            "!document.querySelector('[role=dialog]') && (e=>(e.getAttribute('aria-label')||e.innerText.trim())==={button:?})(document.activeElement)"
        ));
    };
    open(&mut page, "Appearance");
    page.click("Cancel");
    back(&mut page, "Appearance");
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    page.click("Playlists");
    page.wait("!!document.querySelector('.liked')");
    page.js("document.querySelector('.liked').click()");
    for _ in 0..2 {
        open(&mut page, "Save a copy");
        key(&mut page, "Escape", 27, false);
        back(&mut page, "Save a copy");
    }
    page.resize(402, 874);
    page.visit("/playlists");
    page.expect_page("/playlists", "Playlists");
    open(&mut page, "Open menu");
    page.click("Close");
    back(&mut page, "Open menu");
}

/// Chrome turns Back on a phone into the same request as Escape. Without the focus inside, only the
/// browser itself can pass it on, so this does not depend on the keyboard.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_close_request_of_the_browser_closes_menus_and_dialogs() {
    let mut page = Browser::open();
    page.resize(402, 874);
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.wait("!!document.querySelector('.liked')");
    page.js("document.querySelector('.liked').click()");
    page.wait("location.pathname==='/playlists/favourites'");
    for button in ["View", "Save a copy", "View"] {
        page.click(button);
        page.wait("document.activeElement.matches('[role=dialog]')");
        page.js("document.activeElement.blur()");
        key(&mut page, "Escape", 27, false);
        page.wait("!document.querySelector('[role=dialog]')");
        assert_eq!(page.js("location.pathname"), "/playlists/favourites");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_picture_that_is_gone_gives_way_to_a_drawn_one() {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.wait("!!document.querySelector('.ranking .cover svg') && !document.querySelector('.ranking .cover img')");
}

fn connect(page: &mut Browser, retry: bool) {
    page.click("Connect Spotify");
    page.wait("!!document.querySelector('.setup input:not([readonly])')");
    if retry {
        assert_eq!(
            page.js("document.querySelector('.setup input:not([readonly])').value"),
            "a".repeat(32)
        );
    } else {
        page.js("document.querySelector('.setup input:not([readonly])').focus()");
        page.call("Input.insertText", json!({"text":"a".repeat(32)}));
    }
    page.click("Accept the terms and connect Spotify");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn cancelled_sign_in_can_retry_and_sign_out() {
    let mut page = Browser::open();
    page.simulate_spotify();
    connect(&mut page, false);
    page.wait(
        "document.querySelector('[role=alert]')?.innerText.includes('sign-in was cancelled')",
    );
    // Nothing is created for someone who is not signed in.
    assert_eq!(page.js("indexedDB.databases().then(all => all.length)"), 0);
    page.wait("!sessionStorage.getItem('analytify.spotify.session')");
    connect(&mut page, true);
    page.expect_page("/stats", "Stats");
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    // The last answers stay, but no history is saved, not even an empty one.
    assert_eq!(
        page.js("indexedDB.databases().then(all => all.map(db => db.name).join())"),
        "analytify-answers"
    );
    page.click("Settings");
    page.click("Privacy & data");
    // Export and import wait for the same permission.
    page.wait("document.querySelector('tbody')?.innerText.includes('only the latest state')");
    assert_eq!(
        page.js("document.querySelectorAll('input[type=file]').length"),
        0
    );
    assert_eq!(
        page.js("document.body.innerText.includes('Saved music')"),
        false
    );
    page.click("Account & connections");
    page.click("Sign out");
    page.wait("location.pathname==='/' && !!document.querySelector('.login-card')");
    page.reload();
    page.wait("!!document.querySelector('.login-card') && !sessionStorage.getItem('analytify.spotify.session')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn an_expired_sign_in_can_be_renewed_on_the_same_page() {
    let mut page = Browser::open();
    page.simulate_spotify();
    connect(&mut page, false);
    page.wait("!!document.querySelector('[role=alert]')");
    connect(&mut page, true);
    page.expect_page("/stats", "Stats");
    page.end_spotify_sign_in();
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.click("Reconnect");
    page.wait("document.querySelector('.login-card [role=alert]')?.innerText.includes('Your sign-in expired')");
    assert_eq!(page.js("location.pathname"), "/playlists");
    page.click("Connect Spotify");
    page.expect_page("/playlists", "Playlists");
    page.wait("!document.querySelector('[role=alert]')");
}

/// As if the sign-in were an hour old.
fn age_sign_in(page: &mut Browser) {
    page.js("(k=>sessionStorage.setItem(k,JSON.stringify({...JSON.parse(sessionStorage.getItem(k)),expires:0})))('analytify.spotify.session')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn leaving_a_page_does_not_lose_the_renewed_sign_in() {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    page.expect_page("/stats", "Stats");
    age_sign_in(&mut page);
    page.fixtures.hold_renewal = true;
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    while page.fixtures.held.is_none() {
        page.js("1");
    }
    page.click("Settings");
    page.expect_page("/settings", "Settings");
    // Spotify answers someone who is no longer there. Its old key is void from now on.
    page.let_renewal_go();
    page.wait("JSON.parse(sessionStorage.getItem('analytify.spotify.session')).expires > 0");
    page.click("Playlists");
    page.wait("document.querySelector('main')?.innerText.includes('Invented Mix')");
    assert_eq!(page.fixtures.renewed, 1);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn an_app_left_open_overnight_shows_the_new_day() {
    for returns in [
        "document.dispatchEvent(new Event('visibilitychange'))",
        "document.querySelector('button[aria-label=\"Refresh\"]').click()",
    ] {
        let mut page = Browser::open();
        page.simulate_spotify();
        page.fixtures.denied.clear();
        connect(&mut page, false);
        page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
        let head = "document.querySelector('.page-head').innerText";
        page.wait(&format!("{head}.includes('As of')"));
        page.js(&format!("window.before = {head}"));
        page.js("(D=>{window.Date=class extends D{constructor(...a){a.length?super(...a):super(D.now()+864e5)}static now(){return D.now()+864e5}}})(Date)");
        page.js(returns);
        page.wait(&format!(
            "{head}.includes('As of') && {head} !== window.before"
        ));
        page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit') && !document.querySelector('[role=alert]')");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn two_lists_at_once_renew_the_sign_in_only_once() {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    connect(&mut page, false);
    // Nothing may be on its way any more, or that asks for a new key as well.
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    // An hour later. Spotify takes each key for renewing only once.
    age_sign_in(&mut page);
    page.visit("/playlists/mix");
    page.wait("document.querySelector('main')?.innerText.includes('Invented 2')");
    page.wait("document.querySelector('h1')?.innerText==='Invented Mix'");
    assert_eq!(page.fixtures.renewed, 1);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn login_and_sample_reflow_with_double_text() {
    for text in [16, 32] {
        let mut page = Browser::open_with_text(text);
        for screen in ["Login", "Stats"] {
            if screen == "Stats" {
                page.click("Try it with sample data");
                page.wait("!!document.querySelector('.ranking .entry strong')");
            }
            for width in [320, 402, 768, 1079, 1080, 1081, 1320, 1440] {
                page.resize(width, 874);
                let place = format!("{screen}, width {width}, text {text}px");
                let layout = page.js("[innerWidth, document.documentElement.scrollWidth, getComputedStyle(document.querySelector('.app')).fontSize]");
                assert!(
                    layout[1].as_u64() <= Some(width.into()),
                    "{place}: page is {} wide",
                    layout[1]
                );
                assert_eq!(layout[0], width, "{place}");
                assert_eq!(layout[2], format!("{text}px"), "{place}");
                if screen == "Stats" {
                    let heading = page.js("(h=>h.getBoundingClientRect().width/parseFloat(getComputedStyle(h).fontSize))(document.querySelector('h1'))");
                    assert!(
                        heading.as_f64() >= Some(2.5),
                        "heading breaks apart, {place}"
                    );
                    let controls = page.js(r#"
                        [...document.querySelectorAll('.top a, .top button, .bottom .destination')]
                          .filter(e => e.getClientRects().length)
                          .every(e => {
                            const r = e.getBoundingClientRect();
                            return r.left >= 0 && r.right <= document.documentElement.clientWidth
                              && r.width >= 24 && r.height >= 24;
                          })"#);
                    assert_eq!(controls, true, "navigation, {place}");
                    let choices = page.js("[...document.querySelectorAll('.segmented button')].filter(e=>e.scrollWidth>e.clientWidth).map(e=>e.innerText)");
                    assert_eq!(choices, json!([]), "labels cut off, {place}");
                    let badges = page.js(r#"
                        [...document.querySelectorAll('.bottom .badge')]
                          .filter(e => e.getClientRects().length)
                          .every(e => {
                            const icon = e.parentElement.querySelector('.icon').getBoundingClientRect();
                            const count = e.getBoundingClientRect();
                            return count.left >= icon.right || count.bottom <= icon.top;
                          })"#);
                    assert_eq!(badges, true, "badge over icon, {place}");
                }
            }
        }
    }
}

/// Before Chrome 129 and Safari 18.4 a container also holds everything fixed inside it. The Android
/// app runs in the WebView of the phone, which can be older than that.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn navigation_stays_on_screen_in_older_browsers() {
    let mut page = Browser::open();
    page.resize(402, 874);
    page.click("Try it with sample data");
    page.wait("!!document.querySelector('.ranking .entry strong')");
    page.js("document.querySelectorAll('*').forEach(e=>{if(getComputedStyle(e).containerType!=='normal') e.style.contain='layout'})");
    let on_screen = "(e=>!!e && (r=>r.top>=0 && r.bottom<=innerHeight && r.height>0)(e.getBoundingClientRect()))";
    page.wait(&format!("{on_screen}(document.querySelector('.bottom'))"));
    page.click("Open menu");
    page.wait(&format!(
        "{on_screen}(document.querySelector('.menu .dialog'))"
    ));
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn rendered_theme_contrast() {
    // Dots pass behind the text. `main_text_is_readable_even_with_a_dot_behind_it` covers those.
    use analytify_ui::{Background, Palette};
    let mut page = Browser::open();
    let mut themes = std::collections::BTreeSet::new();
    for palette in Palette::ALL {
        for background in Background::ALL {
            let prefs =
                json!({"palette":palette,"background":background,"less_motion":true,"dots":false});
            page.js(&format!("localStorage.setItem('analytify.preferences',JSON.stringify({prefs})); sessionStorage.removeItem('analytify.sample')"));
            page.reload();
            page.wait("!!document.querySelector('.login-card')");
            let colors=page.js("['--page','--fill'].map(p=>getComputedStyle(document.querySelector('.app')).getPropertyValue(p)).join('/')");
            assert!(
                themes.insert(colors.to_string()),
                "duplicate rendered theme {prefs}"
            );
            eprintln!("{palette:?} {background:?}");
            page.contrast(".login-card > .primary");
            page.contrast(".login-card > .look");
            page.contrast(".login-links > *");
            page.click("Try it with sample data");
            page.wait("!!document.querySelector('.ranking .entry strong')");
            page.contrast(".ranking .entry strong");
            page.contrast(".ranking .entry small");
        }
    }
    assert_eq!(themes.len(), 20);
}

const READY: &str = "window.kept===true";

/// Chrome opens connections before it needs them. A slow computer uses one of them after the switch.
#[test]
#[ignore = "requires a release web build"]
fn the_test_server_answers_with_the_release_of_the_request() {
    use std::io::{Read, Write};
    let site = support::site::serve(support::site::WEBSITE);
    let address = site.origin.trim_start_matches("http://");
    let mut early = std::net::TcpStream::connect(address).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(200));
    site.publish(Release::Down);
    let _ = early.write_all(b"GET / HTTP/1.1\r\n\r\n");
    let mut answer = Vec::new();
    let _ = early.read_to_end(&mut answer);
    assert!(answer.is_empty(), "answered from the release before");
}

/// Waits until the worker has saved the whole app.
fn wait_until_kept(page: &mut Browser, name: &str) {
    page.wait("!!navigator.serviceWorker.controller");
    page.js(&format!(
        "window.kept=false; window.check=setInterval(async()=>{{
           const saved=await caches.open('analytify-app');
           const names=(await saved.keys()).map(r=>new URL(r.url).pathname);
           window.names=names;
           if(names.includes('/') && names.length===4 && names.filter(n=>n.startsWith('/assets/{name}')).length===2)
             {{ window.kept=true; clearInterval(window.check); }}
         }},50)"
    ));
    page.wait(READY);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_app_opens_without_a_connection() {
    let mut page = Browser::open();
    wait_until_kept(&mut page, "analytify-client");
    page.site.publish(Release::Down);
    page.reload();
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.reload();
    page.expect_page("/playlists", "Playlists");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_new_version_arrives_at_once_and_never_mixed() {
    let mut page = Browser::open();
    wait_until_kept(&mut page, "analytify-client");
    // One file of the new version is missing. The saved version stays complete.
    page.site.publish(Release::Broken);
    page.visit("/legal");
    page.wait("!!document.querySelector('meta[name=next]')");
    page.site.publish(Release::Down);
    page.visit("/");
    page.wait(
        "!!document.querySelector('.login-card') && !document.querySelector('meta[name=next]')",
    );
    // The whole new version is there. The first visit already shows it.
    page.site.publish(Release::Next);
    page.reload();
    page.wait(
        "!!document.querySelector('.login-card') && !!document.querySelector('meta[name=next]')",
    );
    wait_until_kept(&mut page, "next-client");
    page.site.publish(Release::Down);
    page.reload();
    page.wait(
        "!!document.querySelector('.login-card') && !!document.querySelector('meta[name=next]')",
    );
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_worker_of_the_previous_app_gives_way() {
    let mut page = Browser::start(16);
    page.site.publish(Release::Previous);
    page.visit("/");
    page.wait("document.querySelector('h1')?.innerText==='Previous app'");
    page.js("void navigator.serviceWorker.register('/ngsw-worker.js')");
    page.wait("!!navigator.serviceWorker.controller");
    page.site.publish(Release::Current);
    page.reload();
    page.wait("!!document.querySelector('.login-card')");
    wait_until_kept(&mut page, "analytify-client");
    page.js("void caches.keys().then(k=>window.stores=k.join())");
    page.wait("window.stores==='analytify-app'");
    page.wait("navigator.serviceWorker.controller.scriptURL.endsWith('/offline-worker.js')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn only_the_app_itself_is_saved() {
    let mut page = Browser::open();
    wait_until_kept(&mut page, "analytify-client");
    page.simulate_spotify();
    connect(&mut page, false);
    page.wait(
        "document.querySelector('[role=alert]')?.innerText.includes('sign-in was cancelled')",
    );
    connect(&mut page, true);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.js(
        "void caches.open('analytify-app').then(c=>c.keys()).then(k=>window.saved=k.map(r=>r.url))",
    );
    page.wait("window.saved?.length===4 && window.saved.every(u=>{const a=new URL(u);return a.origin===location.origin && !a.search && (a.pathname==='/' || a.pathname.startsWith('/assets/'))})");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_lost_connection_is_shown_and_goes_away() {
    let mut page = Browser::open();
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    assert_eq!(page.js("!!document.querySelector('.offline')"), false);
    page.offline(true);
    page.wait("document.querySelector('.offline[role=status]')?.innerText.includes(\"can't be refreshed\")");
    page.contrast(".offline");
    page.offline(false);
    page.wait("!document.querySelector('.offline')");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_site_can_be_installed() {
    let mut page = Browser::open();
    let manifest = page.call("Page.getAppManifest", json!({}));
    assert_eq!(manifest["errors"], json!([]));
    assert!(
        manifest["url"]
            .as_str()
            .unwrap()
            .ends_with("/app-manifest.json")
    );
    page.wait("!!navigator.serviceWorker.controller");
    let errors = page.call("Page.getInstallabilityErrors", json!({}));
    // Chrome never installs from the private window that tests run in.
    let errors: Vec<_> = errors["installabilityErrors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["errorId"] != "in-incognito")
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// The way to Spotify and back swaps the page while a test looks at it.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn waiting_goes_on_while_the_page_is_replaced() {
    let mut page = Browser::open();
    page.js("setTimeout(()=>location.href='/setup',200)");
    // The old page never answers, so the question is still open when it goes.
    page.wait("location.pathname==='/setup' || new Promise(()=>{})");
}
