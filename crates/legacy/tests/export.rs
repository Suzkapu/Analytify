//! Runs `export.sql` in a real PostgreSQL. The database has to be empty and is only for this test:
//!
//!     ANALYTIFY_TEST_DATABASE=postgres://… cargo test -p analytify-legacy -- --ignored

use analytify_legacy::convert;
use analytify_storage::{Archive, Item, Precision};
use std::process::Command;

fn psql(database: &str, file: &str) -> String {
    let file = format!("{}/{file}", env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("psql")
        .args([database, "-qAt", "-v", "ON_ERROR_STOP=1", "-f", &file])
        .output()
        .expect("psql is installed");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "needs an empty PostgreSQL database"]
fn the_old_tables_become_archives() {
    let database = std::env::var("ANALYTIFY_TEST_DATABASE").expect("an empty database");
    psql(&database, "tests/old_tables.sql");
    let text = psql(&database, "export.sql");
    assert_eq!(
        text,
        psql(&database, "export.sql"),
        "reading changes nothing"
    );
    let all = convert(&text).unwrap();
    let [(me, report), (you, _)] = all.as_slice() else {
        panic!("two people are verified");
    };
    assert_eq!((me.account.as_str(), you.account.as_str()), ("me", "you"));
    assert_eq!((report.rankings, report.plays, report.filled), (2, 1, 1));
    // Song and artist lists of two days, and only one of each has something in it.
    assert_eq!(report.empty, 2);

    let [winter, summer] = me.rankings.as_slice() else {
        panic!("one list per day");
    };
    assert_eq!(
        (winter.list.as_str(), winter.period.as_str()),
        ("artists", "1-year")
    );
    assert_eq!(winter.at.precision, Precision::Day);
    assert_eq!(winter.at.day().to_string(), "2026-01-03");
    assert_eq!(summer.entries, ["a", "b"]);
    assert_eq!(summer.at.moment().clock(), "18:30");

    // Half past midnight, already the next day.
    let play = me.plays[0].at;
    assert_eq!(play.moment().clock(), "00:30");
    assert_eq!(play.day().to_string(), "2026-07-04");
    assert_eq!(play.utc_ms.rem_euclid(1000), 123);
    assert_eq!(you.plays[0].at.offset_minutes, 540);

    let song = me.items.iter().find_map(|item| match item {
        Item::Song(song) if song.id == "a" => Some(song),
        _ => None,
    });
    let song = song.unwrap();
    let artists: Vec<_> = song.artists.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(artists, ["Mira \"Vale\"", "Tom\nUfer"]);
    assert_eq!(
        (song.seconds, song.isrc.as_deref()),
        (200, Some("XXX012600001"))
    );
    let album = |wanted: &str| {
        me.items.iter().find_map(|item| match item {
            Item::Album(album) if album.id == wanted => Some(album.artist.clone()),
            _ => None,
        })
    };
    assert_eq!(album("n").unwrap(), "Mira \"Vale\"");
    // Nobody saved who comes first on an album with several artists.
    assert_eq!(album("m").unwrap(), "");
    assert_eq!(&Archive::parse(&me.to_text()).unwrap(), me);
}
