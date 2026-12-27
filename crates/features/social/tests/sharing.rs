//! Private sharing, used like a person would. Nobody may see more, or longer, than was agreed.

use analytify_core::{Date, Owner, Period, Playlist, SourceError};
use analytify_social::{
    Direction, Item, Person, Share, SharingScreen, Social, SocialState, Status,
};
use analytify_stage::{Page, Shelf, Stage, note, playlist, song};
use dioxus::prelude::*;

fn person(name: &str) -> Person {
    Person {
        id: name.to_lowercase(),
        name: name.into(),
    }
}

fn share(id: u32, name: &str, item: Item, direction: Direction, status: Status) -> Share {
    Share {
        id,
        person: person(name),
        item,
        direction,
        status,
        until: None,
        ranking: Vec::new(),
    }
}

fn stats() -> Item {
    Item::Stats(Period::FourWeeks)
}

fn everything() -> Social {
    use Direction::*;
    use Status::*;
    let roadtrip = Item::Playlist {
        id: "roadtrip".into(),
        name: "Roadtrip".into(),
    };
    let mut theirs = share(4, "Jonas", stats(), Theirs, Active);
    theirs.until = Some(Date::new(2026, 6, 30));
    theirs.ranking = vec![song("Ufer", &["Mira"]), song("Nebel", &["Juno"])];
    Social {
        friends: ["Aylin", "Jonas", "Lena"].map(person).to_vec(),
        shares: vec![
            share(1, "Aylin", stats(), Mine, Requested),
            share(2, "Lena", roadtrip, Theirs, Active),
            share(3, "Lena", stats(), Mine, Offered),
            theirs,
            share(5, "Aylin", stats(), Theirs, Active),
        ],
        ..Social::default()
    }
}

/// One share as the data knows it: whose it is, with whom, what, how far and until when.
fn line(share: &Share) -> String {
    let item = match &share.item {
        Item::Playlist { name, .. } => name.clone(),
        Item::Stats(period) => format!("{period:?}"),
    };
    let until = share.until.map(|day| format!(" until {day}"));
    format!(
        "{:?} {} {item} {:?}{}",
        share.direction,
        share.person.name,
        share.status,
        until.unwrap_or_default()
    )
}

fn with(social: fn() -> Social) -> Element {
    let state = SocialState::provide();
    use_hook(|| state.load(social()));
    use_effect(move || {
        let lines: Vec<_> = state.social.read().shares.iter().map(line).collect();
        note(lines.join(", "));
    });
    rsx! {
        SharingScreen {}
    }
}

fn screen() -> Element {
    with(everything)
}

/// Two friends and nothing shared yet.
fn fresh() -> Element {
    with(|| Social {
        friends: ["Jonas", "Lena"].map(person).to_vec(),
        ..Social::default()
    })
}

fn shelf() -> Shelf {
    let theirs = Playlist {
        owner: Owner::Other("Nora".into()),
        ..playlist("Theirs")
    };
    Shelf::default()
        .with(playlist("Night"), &[])
        .with(theirs, &[])
}

fn open(screen: fn() -> Element) -> Page {
    let page = Stage::new(screen, &shelf()).open();
    page.notes();
    page
}

fn german() -> Page {
    Stage::new(screen, &shelf()).german().open()
}

#[test]
fn a_request_is_answered_by_me_and_by_nobody_else() {
    let mut page = open(screen);
    let pending = page.texts(".decision strong");
    assert_eq!(
        pending,
        ["Aylin would like to see: Stats, 4 weeks", "Stats, 4 weeks"]
    );
    assert_eq!(page.one(".pending h2").text(), "Pending 2");
    // Mine waits for Lena. I can only take it back.
    let waiting = page.all(".decision")[1].texts("button");
    assert_eq!(waiting, ["Withdraw"]);
    page.press("Accept");
    assert!(page.notes()[0].starts_with("Mine Aylin FourWeeks Active"));
    assert_eq!(page.all(".decision").len(), 1);
}

#[test]
fn a_declined_request_opens_nothing() {
    let mut page = open(screen);
    page.press("Decline");
    let shares = page.notes().concat();
    assert!(!shares.contains("Mine Aylin"), "{shares}");
    assert!(shares.contains("Mine Lena FourWeeks Offered"));
}

#[test]
fn an_offer_can_be_withdrawn_before_the_answer() {
    let mut page = open(screen);
    page.press("Withdraw");
    assert_eq!(page.message(), "Withdrawn");
    assert!(!page.notes().concat().contains("Mine Lena"));
}

#[test]
fn an_access_ends_only_after_a_yes() {
    let mut page = open(screen);
    let ends = |page: &Page| {
        page.texts("button")
            .iter()
            .filter(|b| b.starts_with("End"))
            .count()
    };
    assert_eq!(ends(&page), 3);
    let first = page
        .texts("button")
        .iter()
        .position(|b| b.starts_with("End"))
        .unwrap();
    page.press_nth("button", first);
    assert_eq!(page.dialog(), "End this share?");
    let question = page.one(".dialog .layer-body p").text();
    assert!(question.starts_with("Lena: Playlist “Roadtrip”. Access ends now."));
    page.press("Cancel");
    assert_eq!((ends(&page), page.notes().len()), (3, 0));
    page.press_nth("button", first);
    page.press_in(".dialog button", "End");
    assert_eq!(page.message(), "Share ended");
    assert_eq!(ends(&page), 2);
    let left = page.notes().concat();
    assert!(!left.contains("Roadtrip") && left.contains("Theirs Jonas"));
}

#[test]
fn foreign_stats_say_whose_they_are_and_how_long() {
    let mut page = open(screen);
    page.press_nth(".aside button", 1);
    assert_eq!(page.dialog(), "Stats of Jonas");
    let terms = page.one(".dialog p.note").text();
    assert_eq!(terms, "View only, without history · until 30 June 2026");
    assert_eq!(page.texts(".dialog li .entry"), ["Ufer Mira", "Nebel Juno"]);
    assert_eq!(page.texts(".dialog li .numbers"), ["1", "2"]);
    page.escape();
    page.press_nth(".aside button", 3);
    assert_eq!(page.dialog(), "Stats of Aylin");
    assert!(page.one(".dialog").text().contains("No ranking saved yet"));
}

#[test]
fn a_shared_playlist_opens_as_a_page() {
    let mut page = open(screen);
    page.press_in("a", "Open");
    assert_eq!(page.address(), "/playlists/roadtrip");
}

#[test]
fn nothing_is_offered_before_person_and_item_are_chosen() {
    let mut page = open(fresh);
    page.press("Share");
    assert_eq!(page.dialog(), "Share privately");
    assert!(!page.can_press("Offer"));
    page.choose("Lena");
    assert!(!page.can_press("Offer"));
    page.choose("My stats");
    page.press("6 months");
    page.press("Offer");
    assert_eq!(page.dialog(), "");
    assert_eq!(page.notes(), ["Mine Lena SixMonths Offered"]);
    assert_eq!(page.message(), "Offered. Access starts once they accept.");
}

#[test]
fn only_my_own_playlists_can_be_passed_on() {
    let mut page = open(fresh);
    page.press("Share");
    let offered = page.texts("label.one-of");
    assert!(offered.contains(&"Night".to_string()));
    assert!(!offered.contains(&"Theirs".to_string()));
    page.choose("Jonas");
    page.choose("Night");
    assert!(
        page.all(".segmented").is_empty(),
        "a playlist has no period"
    );
    page.fill("Last day (optional)", "2026-05-20");
    page.press("Offer");
    assert_eq!(page.notes(), ["Mine Jonas Night Offered until 2026-05-20"]);
}

#[test]
fn today_is_the_earliest_last_day() {
    let mut page = open(fresh);
    page.press("Share");
    page.choose("Jonas");
    page.choose("My stats");
    page.fill("Last day (optional)", "2026-05-14");
    assert!(!page.text().contains("This day is already over."));
    page.press("Offer");
    assert_eq!(
        page.notes(),
        ["Mine Jonas FourWeeks Offered until 2026-05-14"]
    );
}

#[test]
fn a_day_that_is_over_never_becomes_access_without_an_end() {
    let mut page = open(fresh);
    page.press("Share");
    page.choose("Jonas");
    page.choose("My stats");
    page.fill("Last day (optional)", "2026-05-13");
    assert!(page.text().contains("This day is already over."));
    assert!(!page.can_press("Offer"));
    // Without a day there is no end, and that is a choice.
    page.fill("Last day (optional)", "");
    assert!(!page.text().contains("This day is already over."));
    page.press("Offer");
    assert_eq!(page.notes(), ["Mine Jonas FourWeeks Offered"]);
}

#[test]
fn a_closed_form_forgets_what_was_chosen() {
    let mut page = open(fresh);
    page.press("Share");
    page.choose("Lena");
    page.choose("My stats");
    page.escape();
    assert_eq!(page.dialog(), "");
    page.press("Share");
    assert!(!page.can_press("Offer"));
    assert!(page.notes().is_empty());
}

#[test]
fn asking_for_stats_waits_for_the_other_person() {
    let mut page = open(fresh);
    page.press("Request");
    assert_eq!(page.dialog(), "Request stats");
    assert!(!page.can_press("Send request"));
    page.choose("Jonas");
    page.press("1 year");
    page.press("Send request");
    assert_eq!(page.message(), "Request sent");
    assert_eq!(page.notes(), ["Theirs Jonas OneYear Requested"]);
    assert!(
        page.one(".decision")
            .text()
            .contains("waiting for an answer")
    );
    assert!(!page.can_press("Accept"));
    page.press("Request");
    page.escape();
    assert_eq!(page.dialog(), "");
}

#[test]
fn without_friends_nothing_can_be_shared() {
    fn alone() -> Element {
        with(Social::default)
    }
    let page = open(alone);
    assert!(!page.can_press("Share") && !page.can_press("Request"));
    assert!(page.text().contains("You need friends to share with"));
}

#[test]
fn playlists_that_cannot_be_read_do_not_stop_stats() {
    let shelf = shelf();
    shelf.fails(SourceError::Offline);
    let mut page = Stage::new(fresh, &shelf).open();
    page.press("Share");
    assert!(page.one(".dialog").text().contains("No connection"));
    page.choose("Lena");
    page.choose("My stats");
    assert!(page.can_press("Offer"));
}

fn prepared() -> Element {
    let state = SocialState::provide();
    use_hook(|| {
        state.load(everything());
        state.share(Item::Playlist {
            id: "night".into(),
            name: "Night".into(),
        });
    });
    rsx! {
        SharingScreen {}
    }
}

#[test]
fn another_page_can_bring_the_playlist_along() {
    let mut page = open(prepared);
    assert_eq!(page.dialog(), "Share privately");
    assert!(!page.can_press("Offer"));
    page.choose("Lena");
    assert!(page.can_press("Offer"));
}

#[test]
fn terms_and_questions_are_german_too() {
    let mut page = german();
    let text = page.one(".pending").text();
    assert!(
        text.contains("Aylin möchte sehen: Stats, 4 Wochen"),
        "{text}"
    );
    assert!(text.contains("Nur ansehen, ohne Verlauf · ohne Enddatum"));
    page.press_nth(".aside button", 1);
    assert_eq!(page.dialog(), "Stats von Jonas");
}
