//! Exercise the release build with an isolated Chrome profile and invented data.
#![cfg(unix)]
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
    page.expect_page("/history", "History");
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
    key(&mut page, "Tab", 9, false);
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
    let mut page = Browser::open();
    for screen in ["Login", "Stats"] {
        if screen == "Stats" {
            page.js("document.documentElement.style.fontSize='100%'");
            page.click("Try it with sample data");
            page.wait("!!document.querySelector('.ranking .entry strong')");
        }
        for width in [320, 402, 768, 1079, 1080, 1081, 1320, 1440] {
            page.resize(width, 874);
            for size in [100, 200] {
                page.js(&format!(
                    "document.documentElement.style.fontSize='{size}%'"
                ));
                let layout = page.js("[innerWidth, document.documentElement.scrollWidth<=document.documentElement.clientWidth, getComputedStyle(document.querySelector('.app')).fontSize]");
                assert_eq!(
                    layout,
                    json!([width, true, format!("{}px", size * 16 / 100)]),
                    "{screen}, width {width}, text {size}%"
                );
                if screen == "Stats" {
                    let controls = page.js(r#"
                        [...document.querySelectorAll('.top a, .top button, .bottom .destination')]
                          .filter(e => e.getClientRects().length)
                          .every(e => {
                            const r = e.getBoundingClientRect();
                            return r.left >= 0 && r.right <= document.documentElement.clientWidth
                              && r.width >= 24 && r.height >= 24;
                          })"#);
                    assert_eq!(controls, true, "navigation at {width}px and {size}%");
                    let badges = page.js(r#"
                        [...document.querySelectorAll('.bottom .badge')]
                          .filter(e => e.getClientRects().length)
                          .every(e => {
                            const icon = e.parentElement.querySelector('.icon').getBoundingClientRect();
                            const count = e.getBoundingClientRect();
                            return count.left >= icon.right || count.bottom <= icon.top;
                          })"#);
                    assert_eq!(badges, true, "badge over icon at {width}px and {size}%");
                }
            }
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn rendered_theme_contrast() {
    use analytify_ui::{Background, Palette};
    let mut page = Browser::open();
    let mut themes = std::collections::BTreeSet::new();
    for palette in Palette::ALL {
        for background in Background::ALL {
            let prefs = json!({"palette":palette,"background":background,"less_motion":true});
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
            page.contrast(".login-card > button");
            page.click("Try it with sample data");
            page.wait("!!document.querySelector('.ranking .entry strong')");
            page.contrast(".ranking .entry strong");
            page.contrast(".ranking .entry small");
        }
    }
    assert_eq!(themes.len(), 20);
}
