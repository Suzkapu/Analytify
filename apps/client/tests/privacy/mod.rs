//! What the website leaves in the browser and which other addresses it asks. The table in
//! `docs/reference/privacy.md` names all of it, and the legal page explains it.

use crate::support::Browser;
use serde_json::json;

const INVENTORY: &str = include_str!("../../../../docs/reference/privacy.md");

/// Everything a page can leave behind, and the other addresses it has asked since it was loaded.
const TRACES: &str = "(async () => {
    const databases = (await indexedDB.databases()).map(found => found.name);
    const hosts = performance.getEntriesByType('resource').map(asked => new URL(asked.name).host);
    const cookies = document.cookie ? document.cookie.split('; ') : [];
    return [...Object.keys(localStorage), ...Object.keys(sessionStorage), ...databases,
        ...await caches.keys(), ...cookies, ...new Set(hosts.filter(host => host !== location.host))]
        .sort().join(' ');
})()";

/// Waits for exactly these traces. Each one has to be in the documentation.
pub fn expect(page: &mut Browser, traces: &[&str]) {
    let mut sorted = traces.to_vec();
    sorted.sort_unstable();
    for name in &sorted {
        assert!(
            INVENTORY.contains(&format!("| `{name}` |")),
            "{name} is missing in docs/reference/privacy.md"
        );
    }
    let wanted = json!(sorted.join(" "));
    page.wait(&format!(
        "{TRACES}.then(found => found === {wanted} || found)"
    ));
}

/// The answers of Spotify that are on the device.
const ANSWERS: &str = "new Promise(done => {
    const open = indexedDB.open('analytify-answers');
    open.onsuccess = () => {
        const all = open.result.transaction('records').objectStore('records').count();
        all.onsuccess = () => { open.result.close(); done(all.result); };
    };
})";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_first_visit_leaves_nothing_but_the_app() {
    let mut page = Browser::open();
    page.wait("!!navigator.serviceWorker.controller");
    expect(&mut page, &["analytify-app"]);
    page.click("Legal & Privacy");
    page.wait("location.pathname==='/legal'");
    expect(&mut page, &["analytify-app"]);
    page.visit("/");
    page.click("Try it with sample data");
    page.expect_page("/stats", "Stats");
    expect(&mut page, &["analytify-app", "analytify.sample"]);
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn everything_that_a_sign_in_leaves_is_known_and_can_be_deleted() {
    let mut page = Browser::open();
    page.simulate_spotify();
    page.fixtures.denied.clear();
    crate::connect(&mut page, false);
    page.wait("document.querySelector('.ranking')?.innerText.includes('Invented Orbit')");
    let stays = [
        "analytify-app",
        "analytify.agreement",
        "analytify.spotify.client",
    ];
    let hosts = ["accounts.spotify.com", "api.spotify.com", "i.scdn.co"];
    let signed_in = [
        "analytify-answers",
        "analytify.answers",
        "analytify.spotify.session",
    ];
    expect(&mut page, &[&stays[..], &hosts, &signed_in].concat());

    page.click("Settings");
    page.click("Appearance");
    page.click("Light");
    page.wait("!!localStorage.getItem('analytify.preferences')");
    page.click("Privacy & data");
    let look = ["analytify.preferences", "analytify.start"];
    expect(&mut page, &[&stays[..], &hosts, &signed_in, &look].concat());

    page.wait(&format!("{ANSWERS}.then(count => count > 0)"));
    // The place for the answers stays, but it is empty.
    let place = ["analytify-answers", "analytify.answers"];
    page.click("Account & connections");
    page.click("Sign out");
    page.wait("!!document.querySelector('.login-card')");
    expect(&mut page, &[&stays[..], &hosts, &look, &place].concat());
    page.wait(&format!("{ANSWERS}.then(count => count === 0)"));

    // Without a sign-in the way to the settings leads through the sample.
    page.click("Try it with sample data");
    page.click("Settings");
    page.click("Privacy & data");
    page.click("Delete everything on this device…");
    page.click("Delete");
    page.wait("!localStorage.length");
    page.reload();
    page.wait("!!document.querySelector('.login-card')");
    expect(&mut page, &["analytify-app", "analytify-answers"]);
    page.wait(&format!("{ANSWERS}.then(count => count === 0)"));
}
