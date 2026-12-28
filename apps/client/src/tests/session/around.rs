//! What stands around every page: the bars, the menu, the way back and the open details.

use super::world::{World, place, signed_in, start};
use analytify_platform::{Store, pretend, write};
use analytify_stage::{Node, Page};
use analytify_ui::{Feature, Language, Layout, Preferences, Width};

/// The sample in English, with choices from an earlier visit.
fn sample_with(path: &str, change: impl FnOnce(&mut Preferences)) -> Page {
    let mut prefs = Preferences {
        language: Some(Language::En),
        ..Default::default()
    };
    change(&mut prefs);
    write(Store::Device, "preferences", &prefs.to_text()).unwrap();
    write(Store::Tab, "sample", "1").unwrap();
    start(path)
}

fn sample(path: &str) -> Page {
    sample_with(path, |_| {})
}

/// The names of the links in a bar that are marked as the open page.
fn marked(page: &Page, links: &str) -> Vec<String> {
    let all = page.all(links).into_iter();
    let here = all.filter(|link| link.get("aria-current") == "page");
    here.map(Node::text).collect()
}

fn is_open(page: &Page) -> bool {
    let address = page.address();
    address
        .split_once("?open=")
        .is_some_and(|(_, open)| !open.is_empty())
}

/// Opens the details of the first entry in the list.
fn open_first(page: &mut Page) {
    page.press_nth(".collection button.entry", 0);
    assert!(is_open(page), "{}", page.address());
}

#[test]
fn closing_details_goes_back_to_the_list() {
    for path in ["/stats", "/history"] {
        let mut page = sample(path);
        open_first(&mut page);
        assert!(page.can_go_back());
        // The same entry again closes it.
        page.press_nth(".collection button.entry", 0);
        assert!(place(&page) == path && !is_open(&page));
        assert!(!page.can_go_back(), "{path}");
    }
}

#[test]
fn another_entry_takes_the_place_of_the_open_one() {
    let mut page = sample("/stats");
    open_first(&mut page);
    let first = page.address();
    page.press_nth(".collection button.entry", 1);
    assert!(is_open(&page) && page.address() != first);
    // One step back leaves the details, however many were open.
    page.browser_back();
    assert!(place(&page) == "/stats" && !is_open(&page));
    assert!(!page.can_go_back());
}

#[test]
fn details_from_a_link_close_without_leaving_the_app() {
    let mut page = sample("/stats");
    open_first(&mut page);
    let link = page.address();
    let mut page = sample(&link);
    page.press("Artists");
    assert!(place(&page) == "/stats" && !is_open(&page));
    assert!(!page.can_go_back());
}

#[test]
fn details_that_opened_again_with_forward_close_the_same_way() {
    let mut page = sample("/stats");
    open_first(&mut page);
    page.press_nth(".collection button.entry", 0);
    page.browser_forward();
    assert!(is_open(&page));
    page.press_nth(".collection button.entry", 0);
    assert!(place(&page) == "/stats" && !is_open(&page));
    // Otherwise the list would come twice, and Back would seem to do nothing.
    assert!(!page.can_go_back());
}

#[test]
fn a_choice_after_browser_back_stays_on_the_page() {
    let mut page = sample("/friends");
    page.press_in(".tabs a", "Stats");
    open_first(&mut page);
    page.browser_back();
    assert!(place(&page) == "/stats" && !is_open(&page));
    // Nothing is open any more, so there is nothing to close.
    page.press("Artists");
    assert!(place(&page) == "/stats" && !is_open(&page));
    page.browser_back();
    assert!(page.address().starts_with("/friends"));
}

#[test]
fn the_open_page_is_marked_in_every_bar() {
    let page = sample("/playlists/night");
    assert_eq!(marked(&page, ".tabs a"), ["Playlists"]);
    assert_eq!(marked(&page, ".bottom .destination"), ["Playlists"]);
    assert!(marked(&page, ".top-end a").is_empty());
    // What is not in the bar at the bottom lies under “More”.
    let page = sample("/compare");
    assert_eq!(marked(&page, ".tabs a"), ["Compare"]);
    let more = marked(&page, ".bottom .destination");
    assert!(more.len() == 1 && more[0].starts_with("More"), "{more:?}");
    let page = sample("/settings/privacy");
    assert!(
        marked(&page, ".tabs a").is_empty() && marked(&page, ".bottom .destination").is_empty()
    );
    assert_eq!(page.one(".top-end a").get("aria-current"), "page");
}

#[test]
fn the_highlight_of_each_bar_moves_towards_the_new_page() {
    let mut page = sample("/stats");
    let ways = |page: &Page| {
        let way = |bar| {
            let class = page.one(bar).get("class");
            let back = class.split(' ').any(|word| word == "back");
            (class.split(' ').any(|word| word == "ahead"), back)
        };
        [way("nav.tabs"), way("nav.bottom")]
    };
    let (still, ahead, back) = ((false, false), (true, false), (false, true));
    assert_eq!(ways(&page), [still, still]);
    // Compare lies under “More”, which is the last place at the bottom.
    page.press_in(".tabs a", "Compare");
    assert_eq!(ways(&page), [ahead, ahead]);
    page.press_in(".tabs a", "Playlists");
    assert_eq!(ways(&page), [back, back]);
}

#[test]
fn a_page_below_another_one_has_a_way_up_in_place_of_the_menu() {
    for (path, up) in [
        ("/stats", None),
        ("/settings", None),
        ("/playlists", None),
        ("/playlists/night", Some("/playlists")),
        ("/settings/appearance", Some("/settings")),
        ("/settings/appearance?topic=glass", Some("/settings")),
        ("/settings/legal", Some("/settings")),
        ("/settings/legal?topic=terms", Some("/settings/legal")),
        ("/nowhere", None),
    ] {
        let page = sample(path);
        let back: Vec<_> = page.all(".top-start a.narrow-only");
        let back = back.iter().map(|a| (a.get("aria-label"), a.get("href")));
        let expected: Vec<_> = up.iter().map(|up| ("Back", *up)).collect();
        assert_eq!(back.collect::<Vec<_>>(), expected, "{path}");
        assert_eq!(page.can_press("Open menu"), up.is_none(), "{path}");
    }
}

#[test]
fn back_leaves_the_legal_page_that_a_link_opened() {
    let mut page = sample("/settings/legal?topic=terms");
    for above in ["/settings/legal", "/settings"] {
        page.press_in(".top-start a", "Back");
        assert_eq!(place(&page), above);
    }
    assert!(page.can_press("Open menu"));
}

#[test]
fn the_menu_closes_wherever_it_leads() {
    let mut page = sample("/stats");
    page.press("Open menu");
    assert_eq!(page.dialog(), "Menu");
    page.escape();
    assert_eq!(page.dialog(), "");
    // “More” in the bar at the bottom opens the same one.
    let last = page.all(".bottom .destination").len() - 1;
    page.press_nth(".bottom .destination", last);
    assert_eq!(page.dialog(), "Menu");
    page.press_in(".menu a", "Compare");
    assert_eq!(
        (page.dialog(), page.address()),
        (String::new(), "/compare".into())
    );
}

#[test]
fn the_menu_knows_the_open_page_and_closes_there_too() {
    let mut page = sample("/friends");
    page.press_in(".tabs a", "Stats");
    page.press("Open menu");
    assert_eq!(marked(&page, ".menu a"), ["Stats"]);
    page.press_in(".menu a", "Stats");
    assert_eq!(
        (page.dialog(), place(&page)),
        (String::new(), "/stats".into())
    );
    page.press("Open menu");
    page.browser_back();
    assert_eq!(
        (page.dialog(), place(&page)),
        (String::new(), "/friends".into())
    );
}

#[test]
fn back_leads_to_where_the_person_came_from() {
    let mut page = sample("/settings/accessibility");
    page.press("Change the glass effect");
    page.press_in(".top-start a", "Back");
    assert_eq!(place(&page), "/settings/accessibility");
}

#[test]
fn open_questions_are_counted_where_they_wait() {
    let page = sample("/stats");
    let friends = page.all(".tabs a").into_iter();
    let friends: Vec<_> = friends
        .filter(|a| a.text().starts_with("Friends"))
        .collect();
    let count = friends[0].one(".badge").text();
    assert_eq!(
        friends[0].get("aria-label"),
        format!("Friends, {count} waiting")
    );
    // Where nothing waits, nothing is said.
    let playlists = page.all(".tabs a").into_iter();
    let playlists: Vec<_> = playlists.filter(|a| a.text() == "Playlists").collect();
    assert_eq!(playlists[0].get("aria-label"), "Playlists");
    assert!(playlists[0].all(".badge").is_empty());
    let page = sample_with("/stats", |prefs| prefs.language = Some(Language::De));
    let labels = page.all(".tabs a").into_iter();
    let labels: Vec<_> = labels.map(|a| a.get("aria-label").to_string()).collect();
    assert!(
        labels.contains(&format!("Freunde, {count} offen")),
        "{labels:?}"
    );
}

#[test]
fn a_feature_is_as_wide_as_chosen() {
    for (width, class) in [(Width::Full, "full"), (Width::Centred, "centred")] {
        let layout = Layout {
            width,
            ..Layout::default()
        };
        let choose = |prefs: &mut Preferences| {
            prefs.layouts.insert(Feature::Stats, layout);
        };
        let page = sample_with("/stats", choose);
        assert_eq!(page.one("main").get("class"), format!("page {class}"));
        // The others and the settings keep their own.
        let page = sample_with("/settings", choose);
        assert_eq!(page.one("main").get("class").trim(), "page");
    }
}

#[test]
fn an_address_that_does_not_exist_says_so() {
    let mut page = sample("/no/such");
    let notice = page.one("main .notice").text();
    assert!(notice.contains("This page does not exist") && notice.contains("/no/such"));
    page.press("Go to Stats");
    assert!(place(&page) == "/stats" && !is_open(&page));
}

#[test]
fn the_pages_outside_the_bars_lead_back() {
    let mut page = start("/");
    let legal = page.all("a").into_iter().map(|a| a.get("href").to_string());
    assert!(
        legal
            .collect::<Vec<_>>()
            .iter()
            .any(|a| a.starts_with("/legal"))
    );
    drop(page);
    page = sample("/stats");
    page.press_in(".footer a", "Legal & Privacy");
    assert_eq!(place(&page), "/legal");
    page.press_in(".setup-bar button", "Back");
    assert!(place(&page) == "/stats" && !page.can_go_back());
    // Whoever came from outside finds the start of the app.
    let mut page = start("/legal/licences");
    page.press_in(".setup-bar button", "Back");
    assert!(!page.address().starts_with("/legal"));
}

#[test]
fn whoever_is_signed_in_skips_the_start() {
    let page = sample("/");
    assert!(place(&page) == "/stats" && !page.can_go_back());
}

#[test]
fn leaving_the_sample_leads_to_the_start_and_only_the_sample_says_that_it_is_invented() {
    let mut page = sample("/stats");
    assert!(page.one(".sample-note").text().contains("all invented"));
    assert!(!page.text().contains("Powered by Spotify"));
    page.press("Leave the sample");
    assert!(page.all(".sample-note").is_empty() && page.all(".tabs").is_empty());

    let _world = World::new();
    let page = signed_in();
    assert!(page.all(".sample-note").is_empty());
    // Everything that Spotify offers fits into the bar at the bottom.
    let bar = page.texts(".bottom .destination");
    assert_eq!(bar, ["Stats", "History", "Playlists"]);
    assert!(page.one("footer").text().contains("Powered by Spotify"));
}

#[test]
fn what_a_source_does_not_offer_stays_closed_at_its_address() {
    let _world = World::new();
    drop(signed_in());
    for path in ["/playlists", "/playlists/mix"] {
        let page = start(path);
        assert!(
            !page.text().contains("Not available with this connection"),
            "{path}"
        );
    }
    for path in ["/compare", "/friends", "/sharing", "/league"] {
        let mut page = start(path);
        let notice = page.one("main .notice").text();
        assert!(
            notice.contains("Not available with this connection"),
            "{path}"
        );
        page.press("Go to Stats");
        assert!(place(&page) == "/stats" && !is_open(&page));
    }
}

#[test]
fn a_playlist_can_be_compared_or_shared_from_its_page() {
    let first = |page: &mut Page| {
        let link = page
            .all("main a")
            .into_iter()
            .map(|a| a.get("href").to_string());
        let links: Vec<_> = link.collect();
        let place = links.iter().position(|a| a.starts_with("/playlists/"));
        page.press_nth("main a", place.expect("a playlist"));
        page.one("h1").text()
    };
    let mut page = sample("/playlists");
    let name = first(&mut page);
    page.press_in("main button", "Compare");
    assert_eq!(page.address(), "/compare");
    assert!(page.one("main").text().contains(&name), "{name}");
    page.press_in(".tabs a", "Playlists");
    let name = first(&mut page);
    page.press_in("main button", "Share");
    assert_eq!(page.address(), "/sharing");
    // The playlist is chosen already, only the person is missing.
    page.choose("Jonas");
    page.press("Offer");
    let offered = format!("Playlist “{name}” Jonas");
    assert!(page.text().contains(&offered), "{offered}");
}

#[test]
fn a_report_about_a_friend_reaches_administration() {
    let mut page = sample("/friends");
    page.press_nth(".people .entry", 0);
    page.press_in(".expanded button", "Report…");
    let name = page.dialog().replace("Report ", "");
    page.fill("What happened?", "Invented trouble");
    page.press("Send report");
    page.press_in(".top-end a", "Settings");
    let admin = page.texts("main a");
    let admin = admin.iter().position(|a| a.starts_with("Admin settings"));
    page.press_nth("main a", admin.unwrap());
    let reports = page.texts(".collection .item");
    let mine = format!("{name} Invented trouble Review");
    assert!(reports.contains(&mine), "{reports:?}");
}

#[test]
fn leagues_that_are_paused_by_administration_are_paused_at_once() {
    let mut page = sample("/settings/admin");
    page.press_nth("button.switch-row", 0);
    page.press_in(".tabs a", "Song League, 1 waiting");
    assert!(page.text().contains("Song League is paused"));
}

/// Asking again on its own would make a refusal last longer.
#[test]
fn coming_back_does_not_ask_spotify_again_after_a_refusal() {
    let world = World::new();
    drop(signed_in());
    world.refuses("GET /v1/me/top/tracks", 429);
    let mut page = start("/stats");
    assert!(page.can_press("Try again"));
    world.recovers();
    world.asked();
    page.meanwhile(pretend::come_back);
    let asked = world.asked();
    assert!(
        !asked.iter().any(|a| a.contains("/top/tracks")),
        "{asked:?}"
    );
}
