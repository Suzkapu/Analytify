//! Signing in, coming back, being refused and signing out.

use super::world::{
    CLIENT, World, comes_back, open_settings, place, signed_in, start, stays_away, visited,
};
use analytify_platform::{Store, pretend, read, remove, write};
use analytify_stage::Page;

const CONNECT: &str = "Accept the terms and connect Spotify";

fn alert(page: &Page) -> String {
    let all = page.all("*").into_iter();
    let alerts = all.filter(|node| node.get("role") == "alert");
    alerts.map(|node| node.text()).collect()
}

fn is_saved(key: &str) -> bool {
    [Store::Tab, Store::Device]
        .into_iter()
        .any(|store| read(store, key).is_some())
}

#[test]
fn signing_in_leads_to_your_own_stats() {
    let world = World::new();
    let page = signed_in();
    assert_eq!(place(&page), "/stats");
    assert!(page.text().contains("Hafenkran"), "{}", page.text());
    let address = visited();
    assert!(address.starts_with("https://accounts.spotify.com/authorize?"));
    assert!(address.contains(&format!("client_id={CLIENT}&")));
    assert!(!address.contains("playlist-modify"), "{address}");
    let [form] = world.sent("TOKEN").try_into().unwrap();
    assert!(form.contains("code=invented&"), "{form}");
    // The next start does not ask again who this is.
    world.asked();
    let page = start("/stats");
    assert!(page.text().contains("Hafenkran"));
    assert!(
        !world
            .asked()
            .iter()
            .any(|a| a == "TOKEN" || a == "GET /v1/me")
    );
}

/// Everything that can go wrong between the button and the first page.
#[test]
fn a_failed_sign_in_says_why_and_leaves_nobody_signed_in() {
    let refused = |asked, status| {
        let world = World::new();
        world.refuses(asked, status);
        failed()
    };
    fn failed() -> String {
        let page = signed_in();
        assert_eq!(place(&page), "/");
        assert!(!page.text().contains("Hafenkran"));
        assert!(!is_saved("spotify.session") && !is_saved("spotify.client"));
        alert(&page)
    }
    assert!(refused("TOKEN", 403).contains("does not let this account in"));
    assert!(refused("GET /v1/me", 403).contains("does not let this account in"));
    assert!(refused("TOKEN", 400).contains("Reconnect Spotify"));
    assert!(refused("TOKEN", 429).contains("not taking requests"));
    assert!(refused("TOKEN", 500).contains("has a problem right now"));
    assert!(refused("TOKEN", 200).contains("does not know"));
    World::new().answers("TOKEN", None);
    assert!(failed().contains("can’t be reached"));
}

#[test]
fn a_no_at_spotify_can_be_tried_again() {
    let world = World::new();
    let mut page = start("/setup");
    page.fill("client-id", CLIENT);
    comes_back("error=access_denied");
    page.submit(CONNECT);
    assert!(alert(&page).contains("was cancelled"));
    assert_eq!(place(&page), "/");
    assert!(world.asked().is_empty());
    // The typed ID is still there.
    page.press("Connect Spotify");
    assert_eq!(page.field("client-id").get("initial_value"), CLIENT);
    comes_back("code=invented");
    page.submit(CONNECT);
    assert_eq!(place(&page), "/stats");
}

#[test]
fn closing_the_browser_changes_nothing() {
    let world = World::new();
    let mut page = start("/setup");
    page.fill("client-id", CLIENT);
    page.submit(CONNECT);
    assert!(visited().contains(CLIENT));
    assert_eq!((&*place(&page), alert(&page)), ("/setup", String::new()));
    assert!(world.asked().is_empty());
}

#[test]
fn a_wrong_id_never_leaves_for_spotify() {
    World::new();
    let mut page = start("/setup");
    page.fill("client-id", "not an ID");
    page.submit(CONNECT);
    assert!(alert(&page).contains("32 characters"));
    // The device can also bring back one that is damaged.
    signed_in().press_in("a", "Settings");
    write(Store::Device, "spotify.client", "damaged").unwrap();
    remove(Store::Tab, "spotify.session");
    remove(Store::Tab, "browser.visited");
    let mut page = start("/");
    page.press("Connect Spotify");
    assert!(alert(&page).contains("32 characters"));
    assert_eq!(visited(), "");
}

#[test]
fn a_device_that_saves_nothing_says_so_before_and_after_spotify() {
    World::new();
    let mut page = start("/setup");
    page.fill("client-id", CLIENT);
    pretend::refuse_saving(true);
    page.submit(CONNECT);
    assert!(
        alert(&page).contains("can’t save anything"),
        "{}",
        page.text()
    );
    assert_eq!(visited(), "");
}

/// On the website the page is gone while someone is at Spotify, and the answer is in the address.
#[test]
fn the_website_goes_on_with_the_answer_in_its_address() {
    let world = World::new();
    let mut page = start("/history");
    assert!(world.asked().is_empty());
    page.press("Connect Spotify");
    page.fill("client-id", CLIENT);
    page.submit(CONNECT);
    let state = visited();
    let state = state.split("state=").nth(1).unwrap().split('&').next();
    let answer = format!("/callback?code=invented&state={}", state.unwrap());
    write(Store::Tab, "browser.opened", &answer).unwrap();
    let page = start("/callback");
    assert_eq!(place(&page), "/history");
    assert!(page.text().contains("Hafenkran"), "{}", page.text());
    // The page is only remembered for this one sign-in.
    assert!(!is_saved("destination"));
}

#[test]
fn an_answer_to_something_else_signs_nobody_in_or_out() {
    let world = World::new();
    let foreign = "/callback?code=foreign&state=other";
    write(Store::Tab, "browser.opened", foreign).unwrap();
    let page = start("/callback");
    assert_eq!(place(&page), "/");
    assert!(alert(&page).contains("was cancelled"));
    assert!(world.asked().is_empty());
    remove(Store::Tab, "browser.opened");
    signed_in();
    write(Store::Tab, "browser.opened", foreign).unwrap();
    let page = start("/callback");
    assert_eq!(place(&page), "/stats");
    assert!(page.text().contains("Hafenkran") && alert(&page).is_empty());
    assert!(world.sent("TOKEN").len() == 1);
}

/// Android may end the app while the browser is open.
#[test]
fn an_app_that_starts_again_still_gets_the_answer() {
    World::new();
    let mut page = start("/setup");
    page.fill("client-id", CLIENT);
    page.submit(CONNECT);
    drop(page);
    comes_back("code=invented");
    let page = start("/");
    assert_eq!(place(&page), "/stats");
    assert!(page.text().contains("Hafenkran"));
}

#[test]
fn an_expired_sign_in_leads_back_to_the_same_page() {
    let world = World::new();
    signed_in();
    let mut page = start("/history");
    world.refuses("GET", 401);
    let mut again = start("/history");
    assert!(page.text().contains("Hafenkran"));
    drop(page);
    again.press("Reconnect");
    assert_eq!(place(&again), "/history");
    assert!(alert(&again).contains("sign-in expired"));
    assert!(!is_saved("spotify.session") && is_saved("spotify.client"));
    world.recovers();
    again.press("Connect Spotify");
    page = again;
    assert_eq!(place(&page), "/history");
    assert!(page.text().contains("Hafenkran"));
}

#[test]
fn a_token_that_ran_out_is_renewed_without_a_word() {
    let world = World::new();
    let token = |access: &str, seconds: f64| {
        let token = serde_json::json!({"access_token": access, "expires_in": seconds});
        Some((200, token.to_string()))
    };
    world.answers("TOKEN", token("access-me", 30.0));
    signed_in();
    world.recovers();
    world.asked();
    let page = start("/history");
    assert!(page.text().contains("Hafenkran"));
    let [form] = world.sent("TOKEN").try_into().unwrap();
    assert!(form.contains("grant_type=refresh_token"), "{form}");
}

#[test]
fn signing_out_keeps_only_the_client_id() {
    let world = World::new();
    signed_in();
    let mut page = start("/settings/account");
    page.press("Sign out");
    assert_eq!(place(&page), "/");
    assert!(alert(&page).is_empty() && !page.text().contains("Hafenkran"));
    assert!(!is_saved("spotify.session") && is_saved("spotify.client"));
    // The next start asks nobody.
    world.asked();
    assert!(start("/stats").text().contains("Connect Spotify"));
    assert!(world.asked().is_empty());
}

#[test]
fn removing_the_connection_forgets_the_client_id_as_well() {
    World::new();
    signed_in();
    let mut page = start("/settings/account");
    page.press("Remove connection settings…");
    assert!(is_saved("spotify.session") && is_saved("spotify.client"));
    page.press("Remove");
    assert_eq!(place(&page), "/");
    assert!(!is_saved("spotify.session") && !is_saved("spotify.client"));
    page.press("Connect Spotify");
    assert_eq!(page.field("client-id").get("initial_value"), "");
}

#[test]
fn the_sample_asks_nobody_and_stays_until_someone_leaves_it() {
    let world = World::new();
    let mut page = start("/history");
    page.press("Try it with sample data");
    assert_eq!(place(&page), "/history");
    assert!(!page.text().contains("Connect Spotify"));
    assert_eq!(place(&start("/")), "/stats");
    let mut page = start("/settings/account");
    page.press_in("main button", "Leave the sample");
    assert_eq!(place(&page), "/");
    page.press("Try it with sample data");
    page.press("Leave the sample");
    assert_eq!(place(&page), "/");
    assert!(start("/stats").text().contains("Connect Spotify"));
    assert!(world.asked().is_empty() && world.office.asked.borrow().is_empty());
}

/// The sample must never show up in place of someone's own music.
#[test]
fn nothing_of_the_sample_is_left_after_signing_in() {
    World::new();
    let mut page = start("/");
    page.press("Try it with sample data");
    assert!(page.texts(".entry").len() > 1);
    assert_eq!(signed_in().texts(".entry"), ["Hafenkran Lina Nord"]);
    stays_away();
    assert_eq!(start("/stats").texts(".entry"), ["Hafenkran Lina Nord"]);
}

/// Two people can share a device, so the second one must not find what the first one looked for.
#[test]
fn the_next_person_finds_nothing_that_the_last_one_chose() {
    let world = World::new();
    signed_in();
    let mut page = start("/stats");
    page.press("Artists");
    page.fill("Search artists", "Lina");
    let chosen = page.text();
    open_settings(&mut page, "Account");
    page.press("Sign out");
    let other = r#"{"id":"noah","account_id":"other"}"#;
    world.answers("GET /v1/me$", Some((200, other.into())));
    page.press("Connect Spotify");
    assert_eq!(place(&page), "/stats");
    assert_ne!(page.text(), chosen);
    assert_eq!(page.texts(".entry"), ["Hafenkran Lina Nord"]);
}

/// An earlier version did not write down who signed in.
#[test]
fn nobody_sees_the_login_page_while_the_account_is_checked() {
    let world = World::new();
    let old = r#"{"client":"0","access":"access-me","refresh":"r","expires":1e12}"#;
    write(Store::Tab, "spotify.session", old).unwrap();
    pretend::hold("/v1/me");
    let mut page = start("/history");
    assert!(
        page.text().contains("Checking your account"),
        "{}",
        page.text()
    );
    assert!(page.all("button").is_empty());
    page.meanwhile(pretend::let_go);
    assert_eq!(place(&page), "/history");
    assert!(page.text().contains("Hafenkran"));
    assert!(world.asked().contains(&"GET /v1/me".to_string()));
}
