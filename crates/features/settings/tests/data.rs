//! The account, the saved music and the server. Deleting asks first, and a failure says why.

use analytify_core::{Capabilities, Date, Moment};
use analytify_platform::{FileSaved, Store, read, write};
use analytify_settings::{
    Added, Answer, Collecting, Connection, LegalScreen, LicencesScreen, Online, OnlineProblem,
    OnlineState, Reach, SavedData, SavedProblem, SavedState, SettingsScreen,
};
use analytify_stage::{Page, Shelf, Stage, everything, note};
use analytify_ui::{Palette, Preferences};
use dioxus::prelude::*;
use std::cell::{Cell, RefCell};

/// What the app around the settings would say.
#[derive(Clone, Default)]
struct App {
    category: &'static str,
    client_id: Option<String>,
    online: OnlineState,
    problem: Option<SavedProblem>,
    /// The device takes the file, but can't write it.
    no_file: bool,
}

thread_local! {
    static APP: RefCell<App> = RefCell::default();
    static SAVED: Cell<SavedState> = const { Cell::new(SavedState::On) };
}

fn screen() -> Element {
    let app = APP.with_borrow(App::clone);
    let answer = |what: &str| -> Answer<()> {
        note(what);
        let problem = APP.with_borrow(|app| app.problem);
        Box::pin(std::future::ready(problem.map_or(Ok(()), Err)))
    };
    let file = |what| -> Answer<FileSaved> {
        note(format!("export {what:?}"));
        let app = APP.with_borrow(App::clone);
        let file = if app.no_file {
            FileSaved::Failed
        } else {
            FileSaved::Downloads("music.json".into())
        };
        Box::pin(std::future::ready(app.problem.map_or(Ok(file), Err)))
    };
    let connection = Connection {
        client_id: app.client_id,
        sign_out: EventHandler::new(|()| note("sign out")),
        forget: EventHandler::new(|()| note("forget")),
    };
    let saved = SavedData {
        state: SAVED.get(),
        remembered: true,
        online: app.online.known,
        export: Callback::new(file),
        import: Callback::new(|_| Box::pin(std::future::ready(Ok(Added::default()))) as Answer<_>),
        clear: Callback::new(move |()| answer("clear")),
        wipe: Callback::new(move |()| answer("wipe")),
    };
    let online = Online {
        state: app.online,
        look: EventHandler::new(|()| note("look")),
        sync: EventHandler::new(|on| note(format!("sync {on}"))),
        collect: EventHandler::new(|on| note(format!("collect {on}"))),
        sync_now: EventHandler::new(|()| note("sync now")),
        delete: EventHandler::new(|()| note("delete")),
    };
    let category = (!app.category.is_empty()).then(|| app.category.to_string());
    rsx! {
        SettingsScreen { category, connection, saved, online }
    }
}

fn mine() -> Capabilities {
    Capabilities {
        online: false,
        ..everything()
    }
}

fn open(app: App) -> Page {
    APP.set(app);
    Stage::new(screen, &Shelf::default().that_can(mine())).open()
}

fn open_overview() -> Page {
    Stage::new(screen, &Shelf::default().that_can(mine())).open()
}

fn privacy() -> App {
    App {
        category: "privacy",
        ..App::default()
    }
}

#[test]
fn the_overview_names_the_connected_service() {
    for (client_id, name) in [(None, "Sample data"), (Some("invented-id"), "Spotify")] {
        APP.set(App {
            client_id: client_id.map(str::to_string),
            ..App::default()
        });
        let page = open_overview();
        let tiles = page.texts(".setting-groups a");
        let account = tiles.iter().find(|t| t.contains("Account")).unwrap();
        assert!(account.ends_with(name), "{account}");
    }
}

#[test]
fn removing_the_connection_asks_first() {
    let app = App {
        category: "account",
        client_id: Some("invented-id".into()),
        ..App::default()
    };
    let mut page = open(app.clone());
    assert_eq!(page.one("dd").text(), "invented-id");
    page.press("Sign out");
    assert_eq!(page.notes(), ["sign out"]);
    page.press("Remove connection settings…");
    page.escape();
    assert!(page.dialog().is_empty() && page.notes().is_empty());
    page.press("Remove connection settings…");
    page.press_in(".dialog button", "Remove");
    assert_eq!(page.notes(), ["forget"]);

    let sample = App {
        client_id: None,
        ..app
    };
    let mut page = open(sample);
    assert!(page.all("dd").is_empty() && !page.can_press("Sign out"));
    page.press("Leave the sample");
    assert_eq!(page.notes(), ["sign out"]);
}

#[test]
fn an_export_says_where_the_file_is_or_why_there_is_none() {
    let mut page = open(privacy());
    let buttons = [
        ("Export as a file", "export Everything"),
        ("Plays as a table", "export Plays"),
        ("Rankings as a table", "export Rankings"),
    ];
    for (button, asked) in buttons {
        page.press(button);
        assert_eq!(page.notes(), [asked]);
        assert_eq!(page.message(), "“music.json” is in your downloads.");
        assert!(page.can_press(button));
    }
    let blocked = "The device did not allow it. There may be no space left.";
    APP.with_borrow_mut(|app| app.no_file = true);
    page.press("Export as a file");
    assert_eq!(page.message(), blocked);
    APP.with_borrow_mut(|app| app.problem = Some(SavedProblem::Damaged));
    page.press("Export as a file");
    assert!(page.message().contains("damaged"));
}

#[test]
fn deleting_the_saved_music_asks_first_and_reports_a_failure() {
    let mut page = open(privacy());
    page.press("Delete saved music…");
    assert!(page.one(".dialog").text().contains("Only an exported file"));
    page.escape();
    assert!(page.notes().is_empty());
    for (problem, message) in [
        (Some(SavedProblem::Blocked), "The device did not allow it."),
        (None, "Deleted."),
    ] {
        APP.with_borrow_mut(|app| app.problem = problem);
        page.press("Delete saved music…");
        page.press_in(".dialog button", "Delete");
        assert_eq!(page.notes(), ["clear"]);
        assert!(page.message().starts_with(message), "{}", page.message());
        assert!(page.can_press("Delete saved music…"));
    }
}

#[test]
fn deleting_everything_takes_nothing_away_if_the_music_stays() {
    let start = |problem| {
        APP.set(App {
            problem,
            ..privacy()
        });
        write(Store::Device, "anything", "kept").unwrap();
        let stage = Stage::new(screen, &Shelf::default().that_can(mine()));
        let mut page = stage.prefers(|p| p.palette = Palette::Ocean).open();
        page.press("Delete everything on this device…");
        page
    };
    let mut page = start(Some(SavedProblem::Blocked));
    page.press_in(".dialog button", "Delete");
    assert_eq!(page.notes(), ["wipe"]);
    assert!(page.message().contains("did not allow it"));
    assert_eq!(page.prefs().palette, Palette::Ocean);
    assert_eq!(read(Store::Device, "anything").as_deref(), Some("kept"));

    let mut page = start(None);
    page.escape();
    assert!(page.dialog().is_empty() && page.notes().is_empty());
    page.press("Delete everything on this device…");
    page.press_in(".dialog button", "Delete");
    assert_eq!(page.notes(), ["wipe", "sign out"]);
    assert_eq!(page.prefs(), Preferences::default());
    assert_eq!(read(Store::Device, "anything"), None);
}

#[test]
fn the_page_says_what_stays_on_the_device() {
    for (state, words) in [
        (SavedState::Off, "only the latest state, until you sign out"),
        (SavedState::On, "until you delete them"),
        (SavedState::Failed, "cannot be saved right now"),
    ] {
        SAVED.set(state);
        let page = open(privacy());
        let row = page.texts("tbody tr").pop().unwrap();
        assert!(row.contains(words), "{row}");
        assert_eq!(page.can_press("Export as a file"), state != SavedState::Off);
        let warned = page.text().contains("New data cannot be saved right now.");
        assert_eq!(warned, state == SavedState::Failed);
    }
}

#[test]
fn whoever_has_data_online_is_told_that_it_stays_there() {
    let mut app = privacy();
    app.online.known = true;
    let mut page = open(app);
    assert!(page.text().contains("shows it to your own devices only"));
    page.press("Delete saved music…");
    assert!(page.one(".dialog").text().contains("What is online stays"));
    page.escape();
    page.press("Delete everything on this device…");
    assert!(
        page.one(".dialog")
            .text()
            .contains("To delete what is online")
    );
}

fn sync(change: impl FnOnce(&mut OnlineState)) -> Page {
    let mut online = OnlineState {
        reach: Reach::Ready,
        ..OnlineState::default()
    };
    change(&mut online);
    open(App {
        category: "sync",
        online,
        ..App::default()
    })
}

#[test]
fn turning_something_on_asks_first_and_off_does_not() {
    let mut page = sync(|_| {});
    assert_eq!(page.notes(), ["look"]);
    for (place, title, yes, asked) in [
        (0, "Turn on sync?", "Turn on", "sync true"),
        (
            1,
            "Collect automatically?",
            "Continue to Spotify",
            "collect true",
        ),
    ] {
        page.press_nth("button.switch-row", place);
        assert_eq!(page.dialog(), title);
        page.escape();
        assert!(page.dialog().is_empty() && page.notes().is_empty());
        page.press_nth("button.switch-row", place);
        page.press(yes);
        assert_eq!(page.notes(), [asked]);
    }
    assert!(!page.can_press("Sync now") && !page.can_press("Delete online data…"));

    let mut page = sync(|state| {
        state.sync = true;
        state.known = true;
        state.collecting = Some(Collecting {
            last: None,
            problem: None,
        });
    });
    page.notes();
    page.press_nth("button.switch-row", 0);
    page.press_nth("button.switch-row", 1);
    page.press("Sync now");
    assert_eq!(page.notes(), ["sync false", "collect false", "sync now"]);
    assert!(!page.can_press("Allow at Spotify…"));
    page.press("Delete online data…");
    page.press_in(".dialog button", "Delete");
    assert_eq!(page.notes(), ["delete"]);
}

#[test]
fn without_the_server_only_turning_off_works() {
    let off = |page: &Page, place: usize| {
        let all = page.all("button.switch-row");
        all[place].get("disabled") == "true"
    };
    for reach in [
        Reach::Sample,
        Reach::Checking,
        Reach::Away(OnlineProblem::Offline),
    ] {
        let page = sync(|state| {
            state.reach = reach;
            state.sync = true;
            state.synced = Some(Moment::new(Date::new(2026, 5, 14), 12, 5));
        });
        assert_eq!((off(&page, 0), off(&page, 1)), (false, true), "{reach:?}");
        // What is on says how it is doing, and what is off says why it can't be turned on.
        let hints = page.texts("button.switch-row small");
        assert!(hints[0].starts_with("Last synced:"), "{hints:?}");
        assert!(
            !hints[1].is_empty() && !hints[1].contains("Last"),
            "{hints:?}"
        );
    }
    // Whoever turned it on hears what is wrong before the first time, too.
    let page = sync(|state| {
        state.reach = Reach::Away(OnlineProblem::Offline);
        state.sync = true;
    });
    let hints = page.texts("button.switch-row small");
    // One hint for each switch. An empty one would not be here at all.
    assert_eq!(hints.len(), 2, "{hints:?}");
    assert!(hints[0].contains("cannot be reached"), "{hints:?}");
    let page = sync(|state| {
        state.busy = true;
        state.sync = true;
        state.known = true;
    });
    assert!(off(&page, 0) && off(&page, 1));
    assert!(!page.can_press("Sync now") && !page.can_press("Delete online data…"));
}

#[test]
fn a_permission_that_ended_can_be_given_again() {
    let mut page = sync(|state| {
        state.collecting = Some(Collecting {
            last: None,
            problem: Some(OnlineProblem::Reconnect),
        });
    });
    page.notes();
    let mut busy = APP.with_borrow(App::clone);
    busy.online.busy = true;
    assert!(!open(busy).can_press("Allow at Spotify…"));
    page.press("Allow at Spotify…");
    page.press("Continue to Spotify");
    assert_eq!(page.notes(), ["collect true"]);
}

#[test]
fn the_licences_are_in_the_app_or_one_link_away() {
    let inside = Stage::new(
        || rsx! { LicencesScreen { text: "Invented licence" } },
        &Shelf::default(),
    )
    .open();
    assert_eq!(inside.one("pre").text(), "Invented licence");
    assert!(inside.all("a.button").is_empty());
    let website = Stage::new(|| rsx! { LicencesScreen { text: None } }, &Shelf::default()).open();
    assert!(website.all("pre").is_empty());
    assert_eq!(website.one("a.button").get("href"), "/licences.txt");
}

#[test]
fn a_legal_question_opens_with_its_answer_only() {
    let page = Stage::new(
        || rsx! { LegalScreen { topic: "terms" } },
        &Shelf::default(),
    )
    .open();
    let open: Vec<_> = page
        .all("details")
        .iter()
        .map(|d| d.get("open") == "true")
        .collect();
    assert_eq!(open, [false, true, false]);
    // A word that is no topic shows the overview.
    let page = Stage::new(
        || rsx! { LegalScreen { topic: "nothing" } },
        &Shelf::default(),
    )
    .open();
    assert!(page.all("details").is_empty() && !page.all(".setting-groups a").is_empty());
}

#[test]
fn others_only_have_access_where_there_is_an_account_for_it() {
    APP.set(privacy());
    let page = Stage::new(screen, &Shelf::default()).open();
    let links = page.texts("section a.button");
    assert_eq!(links, ["Open sharing", "Blocked people"]);
    let page = open(privacy());
    assert!(page.text().contains("Nobody but you.") && page.all("section a.button").is_empty());
}
