//! What stands on the home screen, for every size and also when something is missing.

use analytify_core::{Artist, Date, Moment, Period, Play, Track};
use analytify_stage::{artist, play, song};
use analytify_ui::{Background, Language, Palette, Preferences, Theme};
use analytify_widget::{Design, Frame, Kind, Music, Part, Widget, fitting, widget};
use serde_json::Value;
use std::{collections::HashSet, rc::Rc};

const TITLES: [&str; 7] = [
    "Hafenkran",
    "Regenbogen",
    "Kettenkarussell",
    "Zimtstern",
    "Leuchtboje",
    "Kiesweg",
    "Nordwand",
];

fn today() -> Date {
    Date::new(2026, 5, 14)
}

fn songs(count: usize) -> Vec<Rc<Track>> {
    let of = |title: &&str| song(title, &["Lina Nord"]);
    TITLES.iter().take(count).map(of).collect()
}

fn artists(count: usize) -> Vec<Rc<Artist>> {
    let names = ["Lina Nord", "Ole Quast", "Ria Bö", "Tamo", "Fenn", "Ilvy"];
    names.iter().take(count).map(|n| artist(n, None)).collect()
}

fn plays() -> Vec<Play> {
    let at = |day, hour| Moment::new(Date::new(2026, 5, day), hour, 5);
    let track = song("Zuletzt", &["Ole Quast"]);
    vec![
        play(&track, at(14, 9)),
        play(&song("Davor", &["Tamo"]), at(13, 23)),
        play(&track, at(12, 7)),
    ]
}

fn full() -> Music {
    Music {
        songs: songs(7),
        artists: artists(6),
        plays: plays(),
        period: Period::FourWeeks,
        today: today(),
        sample: false,
    }
}

fn draw(music: &Music) -> Widget {
    widget(music, &Preferences::default(), Language::En).expect("there is music")
}

/// Every part of a design, also the ones inside others.
fn all(parts: &[Part]) -> Vec<&Part> {
    let mut found = Vec::new();
    for part in parts {
        found.push(part);
        found.extend(all(&part.parts));
    }
    found
}

fn at(widget: &Widget, width: u32, height: u32) -> &Design {
    fitting(&widget.designs, width, height)
}

fn kinds(design: &Design) -> Vec<Kind> {
    all(&design.parts).iter().map(|part| part.kind).collect()
}

fn titles(design: &Design) -> Vec<&str> {
    let parts = all(&design.parts).into_iter();
    parts.filter_map(|part| part.title.as_deref()).collect()
}

/// A home screen with five columns, as wide and high as most phones make them.
fn five_columns(cells: (u32, u32)) -> (u32, u32) {
    (
        73 * cells.0 - 16,
        [85, 180, 280, 380, 480][cells.1 as usize - 1],
    )
}

/// Bigger cells on a home screen with four columns.
fn four_columns(cells: (u32, u32)) -> (u32, u32) {
    (90 * cells.0 - 16, 102 * cells.1 - 16)
}

#[test]
fn every_size_has_a_look_of_its_own() {
    let widget = draw(&full());
    let mut looks = HashSet::new();
    let sizes = [
        (1, 1),
        (2, 1),
        (3, 1),
        (5, 1),
        (1, 2),
        (1, 3),
        (2, 2),
        (3, 2),
        (4, 2),
        (5, 2),
        (2, 3),
        (3, 3),
        (4, 3),
        (5, 3),
        (2, 4),
        (3, 4),
        (4, 4),
        (2, 5),
        (3, 5),
        (4, 5),
        (5, 5),
    ];
    for cells in sizes {
        let (width, height) = five_columns(cells);
        assert!(
            looks.insert(at(&widget, width, height).to_text()),
            "{cells:?}"
        );
    }
}

#[test]
fn nothing_is_ever_wider_or_higher_than_its_place() {
    let widget = draw(&full());
    for columns in [five_columns, four_columns] {
        for wide in 1..=5 {
            for high in 1..=5 {
                let (width, height) = columns((wide, high));
                let design = at(&widget, width, height);
                assert!(design.width <= width, "{wide}x{high}: {design:?}");
                assert!(design.height <= height, "{wide}x{high}: {design:?}");
                assert!(needs(&design.parts) <= height, "{wide}x{high}");
            }
        }
    }
}

/// The least height of what stands below each other, with some room around.
fn needs(parts: &[Part]) -> u32 {
    let least = |part: &Part| match part.kind {
        Kind::Row | Kind::ArtistRow | Kind::Recent | Kind::Stacked => 34,
        Kind::RowText => 30,
        Kind::Hero => 62,
        Kind::Heading | Kind::Subheading => 18,
        Kind::Artists => 68,
        Kind::Poster | Kind::Mosaic => 90,
        Kind::Line | Kind::LineWide => 36,
        Kind::Columns => part
            .parts
            .iter()
            .map(|c| needs(&c.parts))
            .max()
            .unwrap_or(0),
        _ => 0,
    };
    parts.iter().map(least).sum::<u32>()
}

#[test]
fn more_room_never_shows_fewer_songs() {
    let widget = draw(&full());
    let count = |cells| {
        let (width, height) = five_columns(cells);
        titles(at(&widget, width, height)).len()
    };
    for (small, large) in [
        ((2, 1), (3, 2)),
        ((2, 2), (2, 3)),
        ((3, 2), (4, 3)),
        ((4, 3), (4, 4)),
        ((4, 4), (5, 5)),
    ] {
        assert!(count(small) < count(large), "{small:?} {large:?}");
    }
}

#[test]
fn a_place_below_every_size_still_shows_the_cover() {
    let widget = draw(&full());
    assert_eq!(at(&widget, 1, 1).frame, Frame::Bare);
}

#[test]
fn the_smallest_one_names_its_song_for_a_screen_reader() {
    let widget = draw(&full());
    let cover = &at(&widget, 57, 85).parts[0];
    assert_eq!(cover.kind, Kind::Cover);
    assert_eq!(cover.title.as_deref(), Some("Hafenkran, Lina Nord"));
}

#[test]
fn the_largest_one_shows_songs_artists_and_plays() {
    let widget = draw(&full());
    let design = at(&widget, 349, 480);
    assert_eq!(
        titles(design),
        [
            "Top songs",
            "Hafenkran",
            "Regenbogen",
            "Kettenkarussell",
            "Zimtstern",
            "Leuchtboje",
            "Top artists",
            "Lina Nord",
            "Ole Quast",
            "Ria Bö",
            "Tamo",
            "Fenn",
            "Last played",
            "Zuletzt",
            "Davor",
        ]
    );
    let ranks: Vec<_> = all(&design.parts).iter().filter_map(|p| p.rank).collect();
    assert_eq!(ranks, [1, 2, 3, 4, 5]);
    let labels: Vec<_> = all(&design.parts)
        .into_iter()
        .filter_map(|p| p.label.clone())
        .collect();
    assert_eq!(labels, ["09:05", "13 May"]);
}

#[test]
fn it_says_which_time_the_songs_are_from() {
    let mut music = full();
    let heading = |music: &Music, l| {
        let widget = widget(music, &Preferences::default(), l).unwrap();
        let part = at(&widget, 203, 180).parts[0].clone();
        (part.title.unwrap(), part.detail.unwrap())
    };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(heading(&music, Language::En), pair("Top songs", "4 weeks"));
    assert_eq!(heading(&music, Language::De), pair("Top-Songs", "4 Wochen"));
    // Invented music must never look like someone's own.
    music.sample = true;
    assert_eq!(heading(&music, Language::En), pair("Top songs", "Sample"));
    let strip = draw(&music);
    let label = at(&strip, 203, 85).parts[0].label.clone();
    assert_eq!(label.as_deref(), Some("#1 · Sample"));
}

#[test]
fn without_songs_there_is_no_widget() {
    let music = Music {
        songs: vec![],
        ..full()
    };
    assert!(widget(&music, &Preferences::default(), Language::En).is_none());
}

#[test]
fn a_single_song_leaves_no_empty_rows() {
    let music = Music {
        songs: songs(1),
        artists: vec![],
        plays: vec![],
        ..full()
    };
    let widget = draw(&music);
    for design in &widget.designs {
        for part in all(&design.parts) {
            let holds = matches!(part.kind, Kind::Columns | Kind::Column | Kind::Artists);
            assert_eq!(
                holds,
                !part.parts.is_empty() && part.title.is_none(),
                "{part:?}"
            );
            assert!(
                holds || part.title.is_some() || !part.pictures.is_empty(),
                "{part:?}"
            );
        }
        assert!(
            titles(design)
                .iter()
                .all(|t| !t.contains("artist") && !t.contains("played"))
        );
    }
}

#[test]
fn missing_artists_make_room_for_more_songs() {
    let music = Music {
        artists: vec![],
        ..full()
    };
    let widget = draw(&music);
    let design = at(&widget, 276, 380);
    assert!(!kinds(design).contains(&Kind::Artists));
    let rows = kinds(design)
        .into_iter()
        .filter(|k| *k == Kind::Row)
        .count();
    assert_eq!(rows, 6);
    // Two columns need something for the second one.
    assert!(!kinds(at(&widget, 349, 280)).contains(&Kind::Columns));
}

#[test]
fn every_picture_is_named_once_and_found() {
    let widget = draw(&full());
    let files: HashSet<_> = widget.pictures.iter().map(|p| &p.file).collect();
    assert_eq!(files.len(), widget.pictures.len());
    for part in widget.designs.iter().flat_map(|d| all(&d.parts)) {
        assert!(part.pictures.iter().all(|&at| at < widget.pictures.len()));
    }
}

#[test]
fn the_name_of_a_picture_can_not_leave_its_folder() {
    let mut one = (*songs(1)[0]).clone();
    let mut album = (*one.album).clone();
    album.art.image = Some("https://i.example/../../settings.json".into());
    one.album = Rc::new(album);
    let mut widget = draw(&Music {
        songs: vec![Rc::new(one)],
        ..full()
    });
    let picture = &mut widget.pictures[0];
    assert_eq!(
        picture.url.as_deref(),
        Some("https://i.example/../../settings.json")
    );
    let safe = |file: &str| file.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    assert!(safe(&picture.file), "{}", picture.file);
    // A cover that can't be loaded gives way to a drawn one, and is asked for again next time.
    let before = picture.file.clone();
    picture.give_up();
    assert!(picture.url.is_none() && picture.file != before && safe(&picture.file));
}

#[test]
fn a_cover_is_only_loaded_through_a_safe_connection() {
    let mut one = (*songs(1)[0]).clone();
    let mut album = (*one.album).clone();
    album.art.image = Some("http://i.example/cover".into());
    one.album = Rc::new(album);
    let widget = draw(&Music {
        songs: vec![Rc::new(one)],
        ..full()
    });
    assert_eq!(widget.pictures[0].url, None);
}

#[test]
fn it_wears_the_colours_of_the_app() {
    let colors = |prefs: &Preferences| -> Value {
        let widget = widget(&full(), prefs, Language::En).unwrap();
        serde_json::from_str::<Value>(&widget.to_text()).unwrap()["colors"].clone()
    };
    let mut prefs = Preferences {
        palette: Palette::Ember,
        background: Background::Onyx,
        follow_system: false,
        ..Default::default()
    };
    let fixed = colors(&prefs);
    let theme = Theme::new(Palette::Ember, Background::Onyx);
    assert_eq!(fixed["dark"], fixed["light"]);
    assert_eq!(fixed["dark"]["surface"], theme.surface.css());
    assert_eq!(fixed["dark"]["accent"], theme.accent.css());
    assert_eq!(fixed["dark"]["tint"], theme.choice.css());
    assert_eq!(fixed["dark"]["bright"], theme.bright.css());
    prefs.follow_system = true;
    prefs.day_background = Background::Light;
    let both = colors(&prefs);
    let light = Theme::new(Palette::Ember, Background::Light);
    assert_eq!(both["light"]["text"], light.text.css());
    assert_ne!(both["dark"], both["light"]);
}

#[test]
fn the_text_for_android_leaves_out_what_is_empty() {
    let text = draw(&full()).to_text();
    let json: Value = serde_json::from_str(&text).unwrap();
    assert!(!text.contains("null"));
    let bare = &json["designs"][0];
    assert_eq!(bare["frame"], "bare");
    assert_eq!(bare["parts"][0]["kind"], "cover");
    assert_eq!(bare["parts"][0]["pictures"][0], 0);
    let file = json["pictures"][0].as_str().unwrap();
    assert!(!file.is_empty());
}

/// The first place stands on its own colour, so its texts need contrast there too.
#[test]
fn the_first_place_is_readable_in_every_colour() {
    for palette in Palette::ALL {
        for background in Background::ALL {
            let theme = Theme::new(palette, background);
            let colors = [
                (theme.text, theme.choice),
                (theme.quiet, theme.choice),
                (theme.bright, theme.choice),
            ];
            for (text, surface) in colors {
                let contrast = text.contrast(surface);
                assert!(contrast >= 4.5, "{palette:?} {background:?}: {contrast}");
            }
        }
    }
}

/// The same music, and every picture has a number of its own.
fn with_pictures() -> Music {
    let painted = |track: &Track, seed| {
        let mut track = track.clone();
        let mut album = (*track.album).clone();
        album.art.seed = seed;
        track.album = Rc::new(album);
        Rc::new(track)
    };
    let mut music = full();
    for (song, seed) in music.songs.iter_mut().zip(1..) {
        *song = painted(song, seed);
    }
    for (artist, seed) in music.artists.iter_mut().zip(11..) {
        Rc::make_mut(artist).art.seed = seed;
    }
    for (play, seed) in music.plays.iter_mut().zip(21..) {
        play.track = painted(&play.track, seed);
    }
    music
}

/// Everything a design says, one part in a line. The numbers at the end are its pictures.
fn outline(widget: &Widget, design: &Design) -> Vec<String> {
    let line = |part: &Part| {
        let rank = part.rank.map(|rank| format!("{rank}."));
        let texts = [&part.title, &part.detail, &part.label];
        let texts = texts.into_iter().flatten().cloned();
        let seeds = part.pictures.iter().map(|&at| widget.pictures[at].seed);
        let mut words = vec![format!("{:?}", part.kind)];
        words.extend(rank);
        words.push(texts.collect::<Vec<_>>().join(" / "));
        words.extend(seeds.map(|seed| seed.to_string()));
        words.retain(|word| !word.is_empty());
        words.join(" ")
    };
    all(&design.parts).into_iter().map(line).collect()
}

#[test]
fn every_part_has_its_own_text_and_picture() {
    let widget = draw(&with_pictures());
    let looks = |width, height| outline(&widget, at(&widget, width, height));
    assert_eq!(
        looks(300, 40),
        [
            "LineWide Hafenkran / Lina Nord / #1 · 4 weeks 1",
            "Shelf Regenbogen, Lina Nord 2",
            "Shelf Kettenkarussell, Lina Nord 3",
        ]
    );
    assert_eq!(
        looks(260, 165),
        [
            "Columns",
            "Column",
            "Poster 1. Hafenkran / Lina Nord 1",
            "Column",
            "RowText 2. Regenbogen / Lina Nord 2",
            "RowText 3. Kettenkarussell / Lina Nord 3",
            "RowText 4. Zimtstern / Lina Nord 4",
        ]
    );
    assert_eq!(
        looks(190, 250),
        ["Mosaic 1 2 3 4 5 6", "RowText 1. Hafenkran / Lina Nord 1"]
    );
    assert_eq!(
        looks(330, 250),
        [
            "Columns",
            "Column",
            "Heading Top songs / 4 weeks",
            "Row 1. Hafenkran / Lina Nord 1",
            "Row 2. Regenbogen / Lina Nord 2",
            "Row 3. Kettenkarussell / Lina Nord 3",
            "Row 4. Zimtstern / Lina Nord 4",
            "Row 5. Leuchtboje / Lina Nord 5",
            "Column",
            "Heading Top artists",
            "ArtistRow 1. Lina Nord 11",
            "ArtistRow 2. Ole Quast 12",
            "ArtistRow 3. Ria Bö 13",
            "ArtistRow 4. Tamo 14",
            "ArtistRow 5. Fenn 15",
        ]
    );
    assert_eq!(
        looks(330, 475)[7..],
        [
            "Artists",
            "Artist Lina Nord 11",
            "Artist Ole Quast 12",
            "Artist Ria Bö 13",
            "Artist Tamo 14",
            "Artist Fenn 15",
            "Subheading Last played",
            "Recent Zuletzt / Ole Quast / 09:05 21",
            "Recent Davor / Tamo / 13 May 22",
        ]
    );
}

#[test]
fn missing_plays_or_artists_make_room_in_the_largest_one() {
    let rows = |music: &Music| {
        let widget = draw(music);
        let kinds = kinds(at(&widget, 349, 480));
        kinds.into_iter().filter(|k| *k == Kind::Row).count()
    };
    assert_eq!(rows(&full()), 4);
    let plays = vec![];
    assert_eq!(rows(&Music { plays, ..full() }), 6);
    let artists = vec![];
    assert_eq!(rows(&Music { artists, ..full() }), 6);
}

/// A name that changed with an update would load every cover again, and two covers with the same
/// name would replace each other.
#[test]
fn a_cover_keeps_its_name() {
    let mut music = with_pictures();
    for (song, end) in music.songs.iter_mut().zip(["a", "b"]) {
        let album = Rc::make_mut(&mut Rc::make_mut(song).album);
        album.art.image = Some(format!("https://i.example/{end}"));
    }
    let widget = draw(&music);
    let covers = widget.pictures.iter().filter(|p| p.url.is_some());
    let covers: Vec<_> = covers.map(|p| p.file.as_str()).collect();
    assert_eq!(covers.len(), 2);
    assert_eq!(covers[0], "cover-03487f84b509201d");
    assert_ne!(covers[0], covers[1]);
}
