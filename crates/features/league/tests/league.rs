//! The Song League page, used like a person would.

use analytify_core::{Date, Track};
use analytify_league::{DayList, League, LeagueScreen, LeagueState, Member, Pick};
use analytify_stage::{Page, Shelf, Stage, note, song};
use dioxus::prelude::*;
use std::{collections::HashMap, rc::Rc};

/// The stage says it is Thursday, 14 May. This round began on the 8th.
fn may(day: u32) -> Date {
    Date::new(2026, 5, day)
}

fn member(id: usize, name: &str) -> Member {
    Member {
        id,
        name: name.into(),
        is_me: id == 0,
        earlier_points: 0,
    }
}

fn league(id: &str, members: Vec<Member>) -> League {
    League {
        id: id.into(),
        name: id.to_uppercase(),
        zone: "Europe/Vienna".into(),
        limit: 4,
        owner: 0,
        members,
        picks: Vec::new(),
        lists: Rc::default(),
        closed: false,
        invited_until: None,
    }
}

/// Mine, with Lena and Jonas. Lena recommended “Ufer”.
fn friday() -> League {
    let lists = [
        ((1, may(8)), DayList::new(["Known"])),
        ((2, may(8)), DayList::new(["Other"])),
        // Jonas gives 3 points for the first of three, I give 1 for the last of two.
        ((2, may(10)), DayList::new(["Ufer", "Other", "Third"])),
        ((0, may(10)), DayList::new(["Other", "Ufer"])),
    ];
    let mut league = league(
        "friday",
        vec![member(0, ""), member(1, "Lena"), member(2, "Jonas")],
    );
    league.lists = Rc::new(HashMap::from(lists));
    league.picks = vec![Pick {
        member: 1,
        track: song("Ufer", &["Mira"]),
        date: may(9),
    }];
    league
}

/// An invitation from Nora and Teo, good until the given day.
fn office(until: u32) -> League {
    League {
        owner: 1,
        invited_until: Some(may(until)),
        ..league("office", vec![member(1, "Nora"), member(2, "Teo")])
    }
}

fn songs() -> Vec<Rc<Track>> {
    vec![song("Known", &["Juno"]), song("Fresh", &["Mira"])]
}

fn line(league: &League) -> String {
    let members: Vec<_> = league.members.iter().map(|m| m.id.to_string()).collect();
    let picks: Vec<_> = league.picks.iter().map(|p| p.track.id.as_str()).collect();
    format!(
        "{} owner {} of {} max {} picks {}{}",
        league.id,
        league.owner,
        members.join("+"),
        league.limit,
        picks.join("+"),
        if league.closed { " closed" } else { "" }
    )
}

fn with(leagues: fn() -> Vec<League>, open: bool) -> Element {
    let state = LeagueState::provide();
    use_hook(|| state.load(leagues(), songs()));
    use_effect(move || {
        let lines: Vec<_> = state.leagues.read().iter().map(line).collect();
        note(lines.join(", "));
    });
    rsx! {
        LeagueScreen { open, invite_link: "https://example.com" }
    }
}

const FRIDAY: &str = "friday owner 0 of 0+1+2 max 4 picks Ufer";

fn both() -> Element {
    with(|| vec![friday(), office(20)], true)
}

fn none() -> Element {
    with(Vec::new, true)
}

fn open(screen: fn() -> Element) -> Page {
    let page = Stage::new(screen, &Shelf::default()).open();
    page.notes();
    page
}

/// What the data looks like after the last change.
fn now(page: &Page) -> String {
    page.notes().pop().unwrap_or_default()
}

fn manage(page: &mut Page) {
    page.press("Members and rules");
}

#[test]
fn a_song_is_picked_after_a_last_look() {
    let mut page = open(both);
    page.press("Choose a song");
    assert_eq!(page.dialog(), "Song for this week");
    // What can be picked comes first and says so.
    let found = page.texts(".dialog li");
    assert_eq!(found, ["Fresh Mira allowed", "Known Juno"]);
    page.press("Fresh Mira");
    let dates = "It counts from Friday, 15 May until the end of Friday, 5 June.";
    assert!(
        page.one(".dialog").text().contains(dates),
        "{}",
        page.text()
    );
    assert_eq!(page.notes().len(), 0, "nothing is final yet");
    page.press("Another song");
    page.press("Fresh Mira");
    page.press("Recommend this song");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), "Your pick is in".into())
    );
    assert!(now(&page).starts_with("friday owner 0 of 0+1+2 max 4 picks Ufer+Fresh"));
    // One song a week is all there is.
    assert!(!page.can_press("Choose a song"));
    assert!(page.one(".week-head .my-pick").text().contains("your pick"));
}

#[test]
fn a_song_that_breaks_the_rules_cannot_be_recommended() {
    let mut page = open(both);
    page.press("Choose a song");
    page.press("Known Juno");
    let reason = page
        .all(".dialog p")
        .iter()
        .map(|p| p.text())
        .collect::<String>();
    assert!(reason.contains("already in someone’s top 20"), "{reason}");
    assert!(!page.can_press("Recommend this song"));
    // The reason never says who has it.
    assert!(!reason.contains("Lena"));
    page.escape();
    assert!(page.notes().is_empty());
}

#[test]
fn the_search_for_a_song_says_when_nothing_fits() {
    let mut page = open(both);
    page.press("Choose a song");
    page.fill("Search songs or artists", "juno");
    assert_eq!(page.texts(".dialog li .entry"), ["Known Juno"]);
    page.fill("Search songs or artists", "nothing");
    assert!(page.one(".dialog").text().contains("No matches."));
}

#[test]
fn every_point_can_be_explained() {
    let mut page = open(both);
    assert_eq!(
        page.texts(".podium li"),
        ["Lena 4 points 1", "You 0 points 2", "Jonas 0 points 2"]
    );
    page.press_nth(".picks button.entry", 0);
    assert_eq!(page.dialog(), "Where do the points come from?");
    let rows = page.texts(".dialog tbody tr");
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter().any(|r| r.ends_with("Jonas #1 / 3 3")),
        "{rows:?}"
    );
    assert!(rows.iter().any(|r| r.ends_with("You #2 / 2 1")), "{rows:?}");
    assert_eq!(page.one(".dialog tfoot").text(), "Total 4");
    // Days without a list are admitted.
    assert!(
        page.one(".dialog")
            .text()
            .contains("daily lists are missing and do not count.")
    );
    page.escape();
    page.press("All places");
    assert_eq!(
        page.texts(".dialog tbody tr"),
        ["1 Lena 4", "2 You 0", "2 Jonas 0"]
    );
    page.escape();
    assert_eq!(page.dialog(), "");
}

#[test]
fn a_pick_without_points_says_why() {
    fn screen() -> Element {
        with(
            || {
                let mut league = friday();
                league.lists = Rc::default();
                let new = Pick {
                    member: 2,
                    track: song("New", &[]),
                    date: may(14),
                };
                league.picks.push(new);
                vec![league]
            },
            true,
        )
    }
    let mut page = open(screen);
    page.press_nth(".picks button.entry", 0);
    assert!(
        page.one(".dialog")
            .text()
            .contains("Scoring starts tomorrow.")
    );
    page.escape();
    page.press_nth(".picks button.entry", 1);
    assert!(page.one(".dialog").text().contains("No points yet."));
}

#[test]
fn an_invitation_is_accepted_or_declined() {
    let mut page = open(both);
    let text = page.one(".invitation").text();
    assert!(text.contains("Members: Nora, Teo"), "{text}");
    assert!(text.contains("Valid until 20 May 2026"));
    page.press("Join");
    assert!(page.all(".invitation").is_empty());
    assert!(page.one(".week-head h2").text().starts_with("OFFICE"));
    assert!(page.texts(".league-row").contains(&"FRIDAY".to_string()));
    assert_eq!(now(&page).split(" of ").count(), 3);

    let mut page = open(both);
    page.press("Decline");
    assert_eq!(page.message(), "Invitation declined");
    assert_eq!(now(&page), FRIDAY);
    assert!(page.all(".more-leagues").is_empty());
}

#[test]
fn an_invitation_that_no_longer_counts_says_so() {
    fn expired() -> Element {
        with(|| vec![office(13)], true)
    }
    fn full() -> Element {
        with(
            || {
                vec![League {
                    limit: 2,
                    ..office(20)
                }]
            },
            true,
        )
    }
    fn closed() -> Element {
        with(
            || {
                vec![League {
                    closed: true,
                    ..office(20)
                }]
            },
            true,
        )
    }
    let screens: [(fn() -> Element, &str); 3] = [
        (expired, "The invitation expired."),
        (full, "The league is full."),
        (closed, "The league is closed."),
    ];
    for (screen, reason) in screens {
        let page = open(screen);
        assert!(!page.can_press("Join"), "{reason}");
        assert!(page.can_press("Decline"));
        assert!(page.text().contains(reason), "{reason}");
    }
}

#[test]
fn a_pause_stops_everything_new_and_keeps_the_results() {
    fn paused() -> Element {
        with(|| vec![friday(), office(20)], false)
    }
    fn empty() -> Element {
        with(Vec::new, false)
    }
    let page = open(paused);
    assert!(page.text().contains("Song League is paused"));
    for button in ["Choose a song", "New league", "Join"] {
        assert!(!page.can_press(button), "{button}");
    }
    assert_eq!(page.texts(".podium li")[0], "Lena 4 points 1");
    assert!(!open(empty).can_press("Create a league"));
}

#[test]
fn a_new_league_needs_a_name_and_a_sensible_size() {
    let mut page = open(none);
    page.press("Create a league");
    assert_eq!(page.dialog(), "New league");
    assert!(!page.can_press("Create"));
    page.fill("Name", "  ");
    assert!(!page.can_press("Create"));
    page.fill("Name", " Kitchen ");
    for (size, fits) in [
        ("1", false),
        ("51", false),
        ("", false),
        ("x", false),
        ("2", true),
        ("50", true),
    ] {
        page.fill("How many people, including you?", size);
        assert_eq!(page.can_press("Create"), fits, "{size}");
    }
    page.press("Time zone for the reset: Europe/Vienna");
    page.press("Asia/Tokyo");
    page.submit("Create");
    assert_eq!(page.dialog(), "");
    assert_eq!(now(&page), "league-1 owner 0 of 0 max 50 picks ");
    let head = page.one(".week-head").text();
    assert!(
        head.starts_with("Kitchen ·") && head.contains("Asia/Tokyo"),
        "{head}"
    );
}

/// Changes go to a league by its ID, so two with the same one would mix up their picks.
#[test]
fn a_new_league_never_takes_the_id_of_another_one() {
    let mut page = open(both);
    page.press("New league");
    page.fill("Name", "First");
    page.submit("Create");
    page.press("Decline");
    page.press("New league");
    page.fill("Name", "Second");
    page.submit("Create");
    let leagues = now(&page);
    let mut ids: Vec<_> = leagues.split(", ").map(|l| l.split(' ').next()).collect();
    assert_eq!(ids.len(), 3);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3, "{leagues}");
}

#[test]
fn the_owner_removes_and_hands_over_only_after_a_yes() {
    let mut page = open(both);
    manage(&mut page);
    assert_eq!(page.dialog(), "FRIDAY");
    let members = page.texts(".dialog .members li");
    let expected = [
        "You · runs the league",
        "Lena Hand over Remove",
        "Jonas Hand over Remove",
    ];
    assert_eq!(members, expected);
    page.press_nth(".dialog .members button", 3);
    assert_eq!(page.dialog(), "Remove Jonas?");
    page.press("Cancel");
    assert_eq!((page.dialog().as_str(), page.notes().len()), ("FRIDAY", 0));
    page.press_nth(".dialog .members button", 3);
    page.press("Remove");
    assert!(now(&page).starts_with("friday owner 0 of 0+1 max 4"));

    page.press_nth(".dialog .members button", 0);
    assert_eq!(page.dialog(), "Hand the league to Lena");
    page.press("Hand over");
    assert!(now(&page).starts_with("friday owner 1 of 0+1 max 4"));
    // Now somebody else decides, and leaving is possible.
    assert!(page.all(".dialog .members button").is_empty());
    assert!(!page.can_press("Close league…"));
    assert!(page.can_press("Leave league…"));
}

#[test]
fn the_owner_cannot_leave_an_open_league() {
    let mut page = open(both);
    manage(&mut page);
    assert!(!page.can_press("Leave league…"));
    page.press("Close league…");
    assert_eq!(page.dialog(), "Close the league?");
    page.press("Close league");
    assert!(now(&page).starts_with("friday owner 0 of 0+1+2 max 4 picks Ufer closed"));
    assert!(page.all(".dialog .members button").is_empty());
    page.press("Leave league…");
    assert_eq!(page.dialog(), "Leave the league?");
    page.press("Leave");
    assert_eq!(page.dialog(), "");
    assert_eq!(now(&page), "office owner 1 of 1+2 max 4 picks ");
}

#[test]
fn a_closed_league_takes_no_more_songs() {
    fn screen() -> Element {
        with(
            || {
                vec![League {
                    closed: true,
                    ..friday()
                }]
            },
            true,
        )
    }
    let page = open(screen);
    assert!(!page.can_press("Choose a song"));
    assert!(
        page.one(".week-head")
            .text()
            .contains("This league is closed")
    );
    assert_eq!(page.texts(".podium li").len(), 3);
}

#[test]
fn the_limit_never_falls_below_the_members() {
    let mut page = open(both);
    manage(&mut page);
    let limit = "At most this many people";
    page.fill(limit, "10");
    assert!(now(&page).contains("friday owner 0 of 0+1+2 max 10"));
    page.fill(limit, "2");
    assert!(now(&page).contains("max 3 "));
    page.fill(limit, "nonsense");
    assert!(page.notes().is_empty());
    // It is full now, so nobody else is invited.
    let invite = page.one(".dialog details").text();
    assert!(invite.contains("The league is full."), "{invite}");
    page.fill(limit, "4");
    let link = page.one(".dialog code.link").text();
    assert_eq!(link, "https://example.com/league?invite=sample");
}

#[test]
fn the_star_decides_which_league_opens_first() {
    fn two() -> Element {
        with(
            || {
                vec![
                    league("one", vec![member(0, "")]),
                    league("two", vec![member(0, "")]),
                ]
            },
            true,
        )
    }
    let mut page = open(two);
    let shown = |page: &Page| {
        page.one(".week-head h2")
            .text()
            .split(' ')
            .next()
            .map(str::to_string)
    };
    assert_eq!(shown(&page).as_deref(), Some("ONE"));
    page.press("TWO");
    assert_eq!(shown(&page).as_deref(), Some("TWO"));
    let star = "Show this league first";
    page.press(star);
    assert_eq!(page.prefs().favourite_league.as_deref(), Some("two"));
    let starred = Stage::new(two, &Shelf::default());
    let starred = starred
        .prefers(|p| p.favourite_league = Some("two".into()))
        .open();
    assert_eq!(shown(&starred).as_deref(), Some("TWO"));
    page.press(star);
    assert_eq!(page.prefs().favourite_league, None);
}

#[test]
fn a_former_member_keeps_no_name() {
    fn screen() -> Element {
        with(
            || {
                let mut league = friday();
                league.owner = 7;
                league.members.remove(1);
                vec![league]
            },
            true,
        )
    }
    let mut page = open(screen);
    // The picks of someone who left no longer collect points.
    assert!(page.text().contains("No recommendations yet"));
    manage(&mut page);
    assert!(!page.one(".dialog").text().contains("Lena"));
}

#[test]
fn questions_are_german_too() {
    let mut page = Stage::new(both, &Shelf::default()).german().open();
    page.press("Mitglieder und Regeln");
    page.press_nth(".dialog .members button", 1);
    assert_eq!(page.dialog(), "Lena entfernen?");
}
