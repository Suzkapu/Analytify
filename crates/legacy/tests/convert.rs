//! What the old tables look like, with invented songs.

use analytify_core::*;
use analytify_legacy::{Problem, Report, convert};
use analytify_storage::*;
use std::rc::Rc;

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("nothing in here waits"),
    }
}

const ACCOUNT: &str = r#"{"row":"account","account":"me","today":"2026-05-09"}"#;
const ITEMS: &str = r#"
{"row":"item","item":{"kind":"artist","id":"mira","name":"Mira Vale","picture":null,"url":null}}
{"row":"item","item":{"kind":"album","id":"n","title":"Nordwind","artist":"","released":"2024-02-29","total":3,"picture":null,"url":null}}
{"row":"item","item":{"kind":"song","id":"a","title":"Uferlicht","album":"n","seconds":200,"explicit":false,"url":null,"isrc":"at-x01-26-00001","artists":[{"id":"mira","name":"Mira Vale"}]}}
{"row":"item","item":{"kind":"song","id":"b","title":"Halbmond","album":null,"seconds":180,"explicit":false,"url":null,"isrc":"?","artists":[]}}
{"row":"item","item":{"kind":"song","id":"unused","title":"Never heard","album":null,"seconds":1,"explicit":false,"url":null,"isrc":null,"artists":[]}}"#;

fn entries(ids: &[&str]) -> String {
    let list = ids.iter().enumerate();
    let list: Vec<_> = list
        .map(|(i, id)| format!(r#"[{},"{id}"]"#, i + 1))
        .collect();
    format!("[{}]", list.join(","))
}

fn snapshot(day: &str, ids: &[&str]) -> String {
    format!(
        r#"{{"row":"snapshot","account":"me","list":"songs","range":"short_term","day":"{day}","entries":{}}}"#,
        entries(ids)
    )
}

/// In Vienna in May, which is two hours ahead of UTC.
fn history(day: u32, hour: u16, minute: u16, ids: &[&str]) -> String {
    let local = Moment::new(Date::new(2026, 5, day), hour, minute);
    format!(
        r#"{{"row":"history","account":"me","list":"songs","range":"short_term","utc_ms":{},"offset":120,"entries":{}}}"#,
        local.utc_ms - 7_200_000,
        entries(ids)
    )
}

fn play(song: &str, utc_ms: i64) -> String {
    format!(r#"{{"row":"play","account":"me","song":"{song}","utc_ms":{utc_ms},"offset":120}}"#)
}

fn run(rows: &[String]) -> (Archive, Report) {
    let text = format!("{ACCOUNT}\n{}\n{ITEMS}\n", rows.join("\n"));
    let mut all = convert(&text).unwrap();
    assert_eq!(all.len(), 1);
    all.remove(0)
}

fn days(archive: &Archive) -> Vec<(String, Precision, Vec<String>)> {
    let list = archive.rankings.iter();
    list.map(|r| (r.at.day().to_string(), r.at.precision, r.entries.clone()))
        .collect()
}

fn day(day: &str, precision: Precision, ids: &[&str]) -> (String, Precision, Vec<String>) {
    let ids = ids.iter().map(|id| id.to_string()).collect();
    (day.into(), precision, ids)
}

#[test]
fn both_tables_describe_one_list_and_the_real_time_wins() {
    let (archive, report) = run(&[
        snapshot("2026-05-03", &["a", "b"]),
        history(3, 18, 30, &["a", "b"]),
    ]);
    assert_eq!(
        days(&archive),
        [day("2026-05-03", Precision::Exact, &["a", "b"])]
    );
    let at = archive.rankings[0].at.moment();
    assert_eq!((at.clock(), at.offset_minutes), ("18:30".into(), 120));
    assert_eq!((report.rankings, report.differing), (1, 0));
    // The old collector dropped songs and closed the holes, so nobody knows what was missing.
    assert_eq!(archive.rankings[0].completeness, "unknown");
    assert_eq!(archive.rankings[0].origin, Origin::PreviousApp);
}

#[test]
fn one_o_clock_was_never_a_real_time() {
    let (archive, _) = run(&[
        snapshot("2026-05-03", &["a"]),
        history(3, 1, 0, &["a"]),
        history(4, 1, 0, &["b"]),
    ]);
    assert_eq!(
        days(&archive),
        [
            day("2026-05-03", Precision::Day, &["a"]),
            day("2026-05-04", Precision::Day, &["b"])
        ]
    );
}

#[test]
fn a_night_before_one_belonged_to_the_day_before() {
    let (archive, report) = run(&[snapshot("2026-05-03", &["a"]), history(4, 0, 30, &["a"])]);
    assert_eq!(days(&archive), [day("2026-05-03", Precision::Day, &["a"])]);
    assert_eq!(report.rankings, 1);
}

#[test]
fn an_empty_day_is_filled_from_the_older_table() {
    let (archive, report) = run(&[
        snapshot("2026-05-03", &[]),
        history(3, 18, 30, &["b"]),
        snapshot("2026-05-04", &[]),
        snapshot("2026-05-05", &[]),
    ]);
    assert_eq!(
        days(&archive),
        [day("2026-05-03", Precision::Exact, &["b"])]
    );
    assert_eq!((report.filled, report.empty), (1, 2));
}

#[test]
fn if_the_tables_disagree_both_lists_stay() {
    let (archive, report) = run(&[
        snapshot("2026-05-03", &["a", "b"]),
        history(3, 18, 30, &["b", "a"]),
    ]);
    assert_eq!(archive.rankings.len(), 2);
    assert_eq!(report.differing, 1);
}

#[test]
fn both_lists_survive_the_import_even_if_only_the_day_is_known() {
    let (archive, _) = run(&[
        snapshot("2026-05-03", &["a", "b"]),
        history(3, 1, 0, &["b", "a"]),
    ]);
    let library = library();
    let first = wait(library.import(archive.clone())).unwrap();
    assert_eq!((first.rankings, first.already), (2, 0));
    let second = wait(library.import(archive)).unwrap();
    assert_eq!((second.rankings, second.already), (0, 2));
    assert_eq!(wait(library.export()).unwrap().rankings.len(), 2);
}

fn library_rules() -> StorageRules {
    StorageRules {
        song_rankings: Retention::Unlimited,
        artist_rankings: Retention::Unlimited,
        plays: Retention::Unlimited,
        playlists: Retention::Denied,
    }
}

fn library() -> Library {
    let account = Account {
        source: SourceId::Spotify,
        id: "permanent".into(),
        former: Some("me".into()),
    };
    let rules = library_rules();
    let engine = Rc::new(MemoryEngine::default());
    wait(Library::open(engine, account, rules)).unwrap()
}

#[test]
fn an_unfinished_day_waits_for_the_next_run() {
    let (archive, report) = run(&[
        snapshot("2026-05-08", &["a"]),
        snapshot("2026-05-09", &["a"]),
        history(9, 9, 0, &["b"]),
        // Half past midnight on the tenth still belonged to the ninth.
        history(10, 0, 30, &["b"]),
    ]);
    assert_eq!(days(&archive), [day("2026-05-08", Precision::Day, &["a"])]);
    assert_eq!(report.unfinished, 3);
}

#[test]
fn a_list_with_missing_places_is_reported_and_not_guessed() {
    let hole = snapshot("2026-05-03", &["a", "b"]).replace("[2,", "[3,");
    let twice = snapshot("2026-05-04", &["a", "a"]);
    let (archive, report) = run(&[hole, twice]);
    assert!(archive.rankings.is_empty());
    assert_eq!(report.broken, 2);
}

#[test]
fn every_period_and_both_lists_arrive() {
    let rows = [
        snapshot("2026-05-03", &["a"]),
        snapshot("2026-05-03", &["a"]).replace("short_term", "medium_term"),
        snapshot("2026-05-03", &["mira"])
            .replace("songs", "artists")
            .replace("short_term", "long_term"),
        // Another profile of the same person has the same list.
        snapshot("2026-05-03", &["a"]),
    ];
    let (archive, report) = run(&rows);
    let found = archive.rankings.iter();
    let found: Vec<_> = found
        .map(|r| (r.list.as_str(), r.period.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("artists", "1-year"),
            ("songs", "4-weeks"),
            ("songs", "6-months")
        ]
    );
    assert_eq!((report.rankings, report.differing, report.empty), (3, 0, 0));
}

#[test]
fn an_older_list_with_holes_is_broken_too() {
    let hole = history(3, 18, 30, &["a", "b"]).replace("[2,", "[4,");
    let again = history(4, 18, 30, &["a", "b"]).replace("[1,", "[0,");
    assert_eq!(run(&[hole, again]).1.broken, 2);
}

#[test]
fn close_means_less_than_two_seconds() {
    let at = |ms: i64| play("a", 1_777_788_000_000 + ms);
    assert_eq!(run(&[at(0), at(1999)]).1.close, 1);
    assert_eq!(run(&[at(0), at(2000)]).1.close, 0);
}

#[test]
fn plays_are_all_kept_and_suspicious_ones_counted() {
    let plays = [
        play("a", 1_777_788_000_000),
        play("a", 1_777_788_001_500),
        play("b", 1_777_788_001_600),
        play("a", 1_777_789_000_000),
        // The same person had two profiles.
        play("a", 1_777_789_000_000),
    ];
    let (archive, report) = run(&plays);
    assert_eq!(archive.plays.len(), 4);
    assert_eq!((report.plays, report.close), (4, 1));
    // Nothing is known about the time in between, and that is not the same as a gap.
    assert!(archive.coverage.is_empty());
}

#[test]
fn an_archive_only_describes_what_it_contains() {
    let (archive, _) = run(&[snapshot("2026-05-03", &["a"])]);
    let ids: Vec<_> = archive.items.iter().map(|i| i.id()).collect();
    assert_eq!(ids, ["n", "a"]);
    assert_eq!(Archive::parse(&archive.to_text()).unwrap(), archive);
}

#[test]
fn every_person_gets_an_own_archive() {
    let text = [
        ACCOUNT.into(),
        ACCOUNT.replace("\"me\"", "\"you\""),
        snapshot("2026-05-03", &["a"]),
        snapshot("2026-05-03", &["b"]).replace("\"me\"", "\"you\""),
        ITEMS.into(),
    ];
    let all = convert(&text.join("\n")).unwrap();
    let found: Vec<_> = all
        .iter()
        .map(|(a, _)| (a.account.as_str(), a.rankings[0].entries[0].as_str()))
        .collect();
    assert_eq!(found, [("me", "a"), ("you", "b")]);
}

#[test]
fn a_cut_off_or_foreign_file_is_refused() {
    let bad = format!("{ACCOUNT}\n{}", &snapshot("2026-05-03", &["a"])[..40]);
    assert_eq!(convert(&bad).err(), Some(Problem::Line(2)));
    let unknown = snapshot("2026-05-03", &["a"]).replace("short_term", "forever");
    assert_eq!(
        convert(&format!("{ACCOUNT}\n{unknown}\n{ITEMS}")).err(),
        Some(Problem::Line(2))
    );
    let stranger = snapshot("2026-05-03", &["a"]);
    assert_eq!(
        convert(&format!("{stranger}\n{ITEMS}")).err(),
        Some(Problem::Line(1))
    );
    // The items come last, so without them the file ended early.
    let early = format!("{ACCOUNT}\n{}", snapshot("2026-05-03", &["a"]));
    assert_eq!(convert(&early).err(), Some(Problem::Incomplete));
    assert_eq!(convert("").err(), Some(Problem::Incomplete));
}

#[test]
fn repeating_the_import_while_the_old_collector_runs_never_counts_twice() {
    let library = library();
    let mut rows = vec![
        snapshot("2026-05-03", &["a"]),
        snapshot("2026-05-09", &["a"]),
        play("a", 1_777_788_000_000),
    ];
    let first = wait(library.import(run(&rows).0)).unwrap();
    assert_eq!((first.rankings, first.plays), (1, 1));

    // A day later the open day is final and looks different than before.
    rows[1] = snapshot("2026-05-09", &["b"]);
    rows.push(play("b", 1_777_900_000_000));
    let text = format!(
        "{}\n{}\n{ITEMS}",
        ACCOUNT.replace("05-09", "05-10"),
        rows.join("\n")
    );
    let later = convert(&text).unwrap().remove(0).0;
    let second = wait(library.import(later)).unwrap();
    assert_eq!((second.rankings, second.plays, second.already), (1, 1, 2));
    let may = Date::new(2026, 5, 9);
    let list = wait(library.songs(Period::FourWeeks, may))
        .unwrap()
        .unwrap();
    assert_eq!(list.entries[0].title, "Halbmond");
}

#[test]
fn only_the_owner_of_the_older_id_can_import() {
    let (archive, _) = run(&[snapshot("2026-05-03", &["a"]), play("a", 1)]);
    let open = |id: &str, former: Option<&str>| {
        let account = Account {
            source: SourceId::Spotify,
            id: id.into(),
            former: former.map(Into::into),
        };
        let rules = library_rules();
        wait(Library::open(
            Rc::new(MemoryEngine::default()),
            account,
            rules,
        ))
        .unwrap()
    };
    let mine = open("permanent", Some("me"));
    let first = wait(mine.import(archive.clone())).unwrap();
    assert_eq!((first.rankings, first.plays), (1, 1));
    let second = wait(mine.import(archive.clone())).unwrap();
    assert_eq!((second.rankings, second.plays, second.already), (0, 0, 2));
    // From here on it is an ordinary archive of the permanent account.
    let moved = wait(mine.export()).unwrap();
    assert_eq!(moved.account, "permanent");
    let text = moved.to_text();
    assert!(wait(open("permanent", None).import(moved)).is_ok());
    assert!(!text.contains(r#""me""#));

    // Someone else, someone whose older ID is unknown, and a permanent ID that only looks the same.
    for other in [open("x", Some("other")), open("x", None), open("me", None)] {
        assert_eq!(
            wait(other.import(archive.clone())),
            Err(StoreError::OtherAccount)
        );
        assert_eq!(wait(other.export()).unwrap().plays, []);
    }
}

/// The old tables only say when Spotify recorded a play, not what that time means.
#[test]
fn a_play_brings_its_time_and_where_it_comes_from() {
    let (archive, _) = run(&[play("a", 1_777_788_000_123)]);
    let expected = PlayRecord {
        at: Moment::from_utc(1_777_788_000_123, 120).into(),
        song: "a".into(),
        origin: Origin::PreviousApp,
        time: "unknown".into(),
        heard_ms: None,
        twin_ms: None,
        service: None,
    };
    assert_eq!(archive.plays, [expected]);
}

#[test]
fn recording_codes_become_usable_or_go() {
    let (archive, _) = run(&[snapshot("2026-05-03", &["a", "b"])]);
    let codes: Vec<_> = archive
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Song(song) => Some(song.isrc.as_deref()),
            _ => None,
        })
        .collect();
    assert_eq!(codes, [Some("ATX012600001"), None]);
}
