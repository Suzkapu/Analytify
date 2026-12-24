//! Exercise the release build with an isolated Chrome profile and invented data.
#![cfg(unix)]
mod look;
mod support;
use serde_json::json;
use support::Browser;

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
    page.wait("!sessionStorage.getItem('analytify.spotify.session')");
    connect(&mut page, true);
    page.expect_page("/stats", "Stats");
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    page.click("Settings");
    page.click("Account & connections");
    page.click("Sign out");
    page.wait("location.pathname==='/' && !!document.querySelector('.login-card')");
    page.reload();
    page.wait("!!document.querySelector('.login-card') && !sessionStorage.getItem('analytify.spotify.session')");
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
