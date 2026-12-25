//! Saved music as tables for a spreadsheet. All songs and people are invented.

use analytify_core::{Date, Moment};
use analytify_storage::*;

fn name(name: &str) -> Name {
    Name {
        id: name.to_lowercase(),
        name: name.into(),
    }
}

fn song(id: &str, title: &str, artists: &[&str], album: Option<&str>) -> Item {
    Item::Song(SongRecord {
        id: id.into(),
        title: title.into(),
        artists: artists.iter().map(|a| name(a)).collect(),
        album: album.map(Into::into),
        ..Default::default()
    })
}

fn play(song: &str, at: Stamp) -> PlayRecord {
    PlayRecord {
        at,
        song: song.into(),
        ..Default::default()
    }
}

/// 23:30:05 UTC on 14 May, which is already the next day two hours further east.
fn late() -> Stamp {
    let evening = Moment::new(Date::new(2026, 5, 14), 23, 30).utc_ms + 5_250;
    Moment::from_utc(evening, 120).into()
}

fn archive() -> Archive {
    let mut archive = Archive::new("spotify", "me");
    archive.items = vec![
        Item::Album(AlbumRecord {
            id: "nord".into(),
            title: "Nordwind".into(),
            ..Default::default()
        }),
        song("ufer", "Uferlicht", &["Mira Vale", "Ufer"], Some("nord")),
        song("odd", "Licht, \"live\"\nTeil 2", &["=SUM(A1)"], None),
        Item::Artist(ArtistRecord {
            id: "mira".into(),
            name: "Mira Vale".into(),
            ..Default::default()
        }),
    ];
    archive
}

fn lines(archive: &Archive, table: Table) -> Vec<String> {
    let text = archive.table(table, ',');
    // Without this mark some programs show broken umlauts.
    let text = text.strip_prefix('\u{feff}').unwrap();
    let text = text.strip_suffix("\r\n").unwrap();
    text.split("\r\n").map(Into::into).collect()
}

#[test]
fn a_table_of_plays_has_one_line_for_each_play() {
    let mut archive = archive();
    archive.plays = vec![
        PlayRecord {
            time: "ended".into(),
            heard_ms: Some(61_500),
            ..play("ufer", late())
        },
        play("ufer", late()),
        // Only the day is known, so no invented time shows up.
        play("ufer", Stamp::of_day(Date::new(2026, 5, 16))),
        play("gone", late()),
    ];
    assert_eq!(
        lines(&archive, Table::Plays),
        [
            "date,time,utc,time_means,song,artists,album,heard_ms,song_id",
            "2026-05-15,01:30,2026-05-14T23:30:05Z,ended,Uferlicht,Mira Vale; Ufer,Nordwind,61500,ufer",
            "2026-05-15,01:30,2026-05-14T23:30:05Z,unknown,Uferlicht,Mira Vale; Ufer,Nordwind,,ufer",
            "2026-05-16,,,unknown,Uferlicht,Mira Vale; Ufer,Nordwind,,ufer",
            // A name can be missing. The play still counts.
            "2026-05-15,01:30,2026-05-14T23:30:05Z,unknown,,,,,gone",
        ]
    );
}

#[test]
fn a_table_of_rankings_has_one_line_for_each_place() {
    let ranking = |list: &str, entries: &[&str]| RankingRecord {
        list: list.into(),
        period: "4-weeks".into(),
        at: late(),
        completeness: "complete".into(),
        basis: "reported".into(),
        origin: Origin::Device,
        entries: entries.iter().map(|&id| id.into()).collect(),
    };
    let mut archive = archive();
    archive.rankings = vec![
        ranking("songs", &["ufer", "gone"]),
        ranking("artists", &["mira"]),
    ];
    let start = "2026-05-15,01:30,2026-05-14T23:30:05Z";
    assert_eq!(
        lines(&archive, Table::Rankings),
        [
            "date,time,utc,list,period,place,name,artists,basis,completeness,id".to_string(),
            format!("{start},songs,4-weeks,1,Uferlicht,Mira Vale; Ufer,reported,complete,ufer"),
            format!("{start},songs,4-weeks,2,,,reported,complete,gone"),
            format!("{start},artists,4-weeks,1,Mira Vale,,reported,complete,mira"),
        ]
    );
}

#[test]
fn names_can_not_break_the_table_or_run_as_a_formula() {
    let mut archive = archive();
    archive.plays = vec![play("odd", late())];
    let line = lines(&archive, Table::Plays).pop().unwrap();
    assert!(
        line.contains(",\"Licht, \"\"live\"\"\nTeil 2\",'=SUM(A1),,"),
        "{line}"
    );
    for start in ["=", "+", "-", "@", "\t", "\r"] {
        archive.items = vec![song("odd", &format!("{start}1 a"), &[], None)];
        let text = archive.table(Table::Plays, ',');
        assert!(text.contains(&format!("'{start}1 a")), "{start:?}");
    }
    // A carriage return ends a line in some programs.
    assert!(archive.table(Table::Plays, ',').contains(",\"'\r1 a\","));
}

#[test]
fn a_german_spreadsheet_gets_semicolons() {
    let mut archive = archive();
    archive.plays = vec![play("ufer", late()), play("odd", late())];
    let text = archive.table(Table::Plays, ';');
    assert!(text.contains("date;time;utc;"));
    assert!(text.contains(";Uferlicht;\"Mira Vale; Ufer\";Nordwind;;ufer\r\n"));
    archive.items = vec![song("odd", "Eins, zwei", &[], None)];
    let text = archive.table(Table::Plays, ';');
    assert!(text.contains(";Eins, zwei;"));
}

#[test]
fn without_records_only_the_names_of_the_columns_are_left() {
    for table in [Table::Plays, Table::Rankings] {
        assert_eq!(lines(&archive(), table).len(), 1);
    }
}
