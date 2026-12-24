//! Opens every page once. With `WEBSITE=https://…` it looks at a published website instead of the
//! local build, so a release can be checked the way a visitor sees it.
use crate::support::{Browser, site};
use serde_json::json;

const PAGES: [&str; 11] = [
    "stats",
    "history",
    "playlists",
    "compare",
    "friends",
    "sharing",
    "league",
    "settings",
    "legal",
    "legal/licences",
    "setup",
];

/// Collects what a visitor would only see in the console.
const LISTEN: &str = r"
    window.problems = [];
    const note = text => window.problems.push(String(text).slice(0, 300));
    addEventListener('error', e => note(e.message || 'not loaded: ' + (e.target.src || e.target.href)), true);
    addEventListener('unhandledrejection', e => note(e.reason));
    addEventListener('securitypolicyviolation', e => note('not allowed: ' + e.blockedURI));
    const error = console.error;
    console.error = (...all) => { note(all.join(' ')); error(...all); };";

fn open(site: &site::Site) -> Browser {
    let mut page = Browser::start_with(16, site.clone());
    page.call("Page.enable", json!({}));
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source":LISTEN}),
    );
    page.visit("/");
    page
}

fn look_through(site: &site::Site, width: u32, height: u32) {
    let mut page = open(site);
    page.resize(width, height);
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    for name in PAGES {
        page.js(&format!(
            "history.pushState(null,'','/{name}');dispatchEvent(new PopStateEvent('popstate'))"
        ));
        page.wait(&format!(
            "location.pathname==='/{name}' && !!document.querySelector('h1')?.innerText && document.body.innerText.length>50"
        ));
        page.settle();
        let wider = page.js("document.documentElement.scrollWidth-innerWidth");
        assert!(
            wider.as_i64().unwrap() <= 0,
            "{name}: {wider} too wide at {width}"
        );
        assert_eq!(page.js("window.problems"), json!([]), "{name} at {width}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn every_page_opens_on_a_phone_and_a_computer() {
    let site = site::website();
    look_through(&site, 402, 874);
    look_through(&site, 1440, 900);
}

/// Otherwise nobody would notice if the check above stopped looking.
#[test]
#[ignore = "requires Chrome and a release web build"]
#[should_panic(expected = "did not reach")]
fn a_version_without_its_program_does_not_pass() {
    let site = site::serve(site::WEBSITE);
    site.publish(site::Release::Broken);
    look_through(&site, 402, 874);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn problems_that_nobody_sees_are_noticed() {
    let mut page = open(&site::serve(site::WEBSITE));
    page.wait("document.querySelector('.login-card') !== null");
    assert_eq!(page.js("window.problems"), json!([]));
    page.js("console.error('one'); setTimeout(() => { throw new Error('two') }); void Promise.reject('three')");
    page.js("document.body.append(Object.assign(new Image(), {src: 'http://127.0.0.1:9/four'}))");
    page.wait("['one','two','three','not loaded','not allowed'].every(text => window.problems.some(p => p.includes(text)))");
}
