//! Sync and collecting from the switch in the app to the real server and back.

use crate::privacy::expect;
use crate::support::{
    Browser,
    server::{Server, old_data},
    site,
};
use std::sync::atomic::Ordering;

const SYNC: &str = "Sync rankings and plays";
const COLLECT: &str = "Collect automatically";

fn switch(name: &str) -> String {
    format!(
        "[...document.querySelectorAll('[role=switch]')].find(s => s.innerText.includes({name:?}))"
    )
}

fn is_on(page: &mut Browser, name: &str, on: bool) {
    page.wait(&format!(
        "{}?.getAttribute('aria-checked') === '{on}'",
        switch(name)
    ));
}

/// A switch rests while the device talks to the server, for example right after a reload.
fn press(page: &mut Browser, name: &str) {
    page.wait(&format!("{}?.disabled === false", switch(name)));
    page.click(name);
}

fn says(page: &mut Browser, text: &str) {
    page.wait(&format!("document.body.innerText.includes({text:?})"));
}

/// Someone who just signed in, with the same account every time.
fn device(site: &site::Site) -> Browser {
    let mut page = Browser::start_with(16, site.clone());
    page.visit("/");
    page.wait("document.querySelector('.login-card') !== null");
    page.simulate_spotify();
    page.fixtures.denied.clear();
    crate::connect(&mut page, false);
    says(&mut page, "Invented Orbit");
    page
}

fn open_switches(page: &mut Browser) {
    page.click("Settings");
    page.click("Sync & automatic collection");
    page.wait(&format!("{}?.disabled === false", switch(SYNC)));
}

fn turn_on_sync(page: &mut Browser) {
    open_switches(page);
    is_on(page, SYNC, false);
    press(page, SYNC);
    says(page, "Data from the earlier Analytify is added.");
    page.click("Turn on");
    is_on(page, SYNC, true);
    says(page, "Last synced:");
}

#[test]
#[ignore = "requires Chrome, a release web build and the server"]
fn old_lists_show_what_changed_on_every_device() {
    let site = site::serve(site::WEBSITE);
    let server = Server::start(&old_data());
    site.add_server(Some(server.address.clone()));
    let (mut phone, mut computer) = (device(&site), device(&site));
    for page in [&mut phone, &mut computer] {
        // Nothing goes online by itself.
        assert_eq!(
            page.js("localStorage.getItem('analytify.online')"),
            serde_json::Value::Null
        );
        turn_on_sync(page);
        page.click("Stats");
        says(page, "Last saved on");
        page.click("Compare");
        page.click("Invented Orbit");
        // Third place a week ago in the old Analytify, first place today.
        says(page, "Up 2 places, from #3 to #1");
        page.click("History");
        // One play from the old Analytify and one from today.
        says(page, "Invented Harbour");
        page.reload();
        page.wait("document.body.innerText.match(/1 play\\b/g)?.length === 2");
    }
    // The choice survives, and turning it off keeps the lists.
    open_switches(&mut phone);
    is_on(&mut phone, SYNC, true);
    press(&mut phone, SYNC);
    is_on(&mut phone, SYNC, false);
    phone.click("Stats");
    phone.click("Compare");
    phone.click("Invented Orbit");
    says(&mut phone, "Up 2 places, from #3 to #1");
}

#[test]
#[ignore = "requires Chrome, a release web build and the server"]
fn the_server_collects_with_a_permission_of_its_own() {
    let site = site::serve(site::WEBSITE);
    let server = Server::start("");
    site.add_server(Some(server.address.clone()));
    let mut page = device(&site);
    // Whoever says no stays signed in, and nothing changes.
    page.fixtures.denied = vec![1];
    open_switches(&mut page);
    press(&mut page, COLLECT);
    page.click("Continue to Spotify");
    page.expect_page("/settings/sync", "Sync & automatic collection");
    says(&mut page, "Without the permission");
    is_on(&mut page, COLLECT, false);
    assert_eq!(server.asked.load(Ordering::SeqCst), 0);

    press(&mut page, COLLECT);
    page.click("Continue to Spotify");
    page.expect_page("/settings/sync", "Sync & automatic collection");
    is_on(&mut page, COLLECT, true);
    is_on(&mut page, SYNC, false);
    page.wait("!document.body.innerText.includes('Syncing')");
    let start = std::time::Instant::now();
    while server.asked.load(Ordering::SeqCst) == 0 {
        assert!(start.elapsed().as_secs() < 10, "the server never asked");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    page.reload();
    says(&mut page, "Last collected:");
    press(&mut page, COLLECT);
    is_on(&mut page, COLLECT, false);
}

#[test]
#[ignore = "requires Chrome, a release web build and the server"]
fn deleting_online_data_stops_every_device_and_leaves_their_music() {
    let site = site::serve(site::WEBSITE);
    let server = Server::start(&old_data());
    site.add_server(Some(server.address.clone()));
    let (mut phone, mut computer) = (device(&site), device(&site));
    turn_on_sync(&mut phone);
    turn_on_sync(&mut computer);
    phone.click("Delete online data…");
    phone.click("Delete");
    says(&mut phone, "Nothing is left online.");
    is_on(&mut phone, SYNC, false);
    computer.click("Sync now");
    says(&mut computer, "The online data was deleted");
    is_on(&mut computer, SYNC, false);
    computer.click("Stats");
    computer.click("Compare");
    computer.click("Invented Orbit");
    says(&mut computer, "Up 2 places, from #3 to #1");
}

/// The website goes online before the server does, and the apps can meet an older website.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn without_the_server_the_switches_say_so() {
    let site = site::serve(site::WEBSITE);
    let mut page = device(&site);
    page.click("Settings");
    page.click("Sync & automatic collection");
    says(&mut page, "This website does not have a server for it yet.");
    page.wait(&format!("{}.disabled", switch(SYNC)));
    page.wait(&format!("{}.disabled", switch(COLLECT)));
}

/// Also on the server nobody can use the keys of this device afterwards.
#[test]
#[ignore = "requires Chrome, a release web build and the server"]
fn what_sync_leaves_on_the_device_is_known_and_can_be_deleted() {
    let site = site::serve(site::WEBSITE);
    let server = Server::start(&old_data());
    site.add_server(Some(server.address.clone()));
    let mut page = device(&site);
    // On a slow computer the settings can open before Stats has asked for its pictures.
    page.wait(
        "performance.getEntriesByType('resource').some(asked => asked.name.includes('i.scdn.co'))",
    );
    turn_on_sync(&mut page);
    let signed_in = [
        "accounts.spotify.com",
        "analytify",
        "analytify-answers",
        "analytify-app",
        "analytify.agreement",
        "analytify.answers",
        "analytify.online",
        "analytify.saved",
        "analytify.spotify.client",
        "analytify.spotify.session",
        "api.spotify.com",
        "i.scdn.co",
    ];
    expect(&mut page, &signed_in);
    let key = page.js("Object.values(JSON.parse(localStorage['analytify.online']))[0].key");
    let status = format!(
        "fetch('/api/v1/status', {{headers: {{Authorization: 'Bearer ' + {key}}}}}).then(a => a.status"
    );
    page.wait(&format!("{status} === 200)"));

    // The key goes when someone signs out. The choice stays, and the next sign-in needs no question.
    page.click("Account & connections");
    page.click("Sign out");
    page.wait("!!document.querySelector('.login-card')");
    page.wait(&format!("{status} === 401)"));
    page.click("Connect Spotify");
    says(&mut page, "Invented Orbit");
    open_switches(&mut page);
    is_on(&mut page, SYNC, true);
    says(&mut page, "Last synced:");

    page.click("Privacy & data");
    says(&mut page, "shows it to your own devices only");
    page.click("Delete everything on this device…");
    page.click("Delete");
    page.wait("!localStorage.length");
    page.reload();
    page.wait("!!document.querySelector('.login-card')");
    expect(
        &mut page,
        &["analytify", "analytify-answers", "analytify-app"],
    );
}
