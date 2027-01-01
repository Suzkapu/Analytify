//! Invented music, and ways to look at the widget that shows it.

use analytify_core::{
    Artist, Coverage, CoverageResult, Date, Moment, Period, PlayLog, SourceId, Track,
};
use analytify_stage::{artist, play, ranking, song};
use analytify_ui::{Language, Preferences};
use analytify_widget::{Design, Kind, Listed, Music, Part, View, Widget, fitting, widget};
use std::rc::Rc;

pub const TITLES: [&str; 7] = [
    "Hafenkran",
    "Regenbogen",
    "Kettenkarussell",
    "Zimtstern",
    "Leuchtboje",
    "Kiesweg",
    "Nordwand",
];

pub fn today() -> Date {
    Date::new(2026, 5, 14)
}

/// Every picture has a number of its own.
pub fn painted(title: &str, by: &str, seed: u32) -> Rc<Track> {
    let mut track = (*song(title, &[by])).clone();
    let album = Rc::make_mut(&mut track.album);
    album.art.seed = seed;
    track.url = Some(format!("https://open.spotify.com/track/{seed}"));
    Rc::new(track)
}

pub fn songs(count: usize) -> Vec<Rc<Track>> {
    let titles = TITLES.iter().take(count).zip(1..);
    titles
        .map(|(title, seed)| painted(title, "Lina Nord", seed))
        .collect()
}

pub fn artists(count: usize) -> Vec<Rc<Artist>> {
    let names = [
        "Lina Nord",
        "Ole Quast",
        "Ria Bö",
        "Tamo",
        "Fenn",
        "Ilvy",
        "Jon",
    ];
    let genres: [&[&str]; 4] = [&["Techno"], &["Techno"], &["Pop"], &[]];
    let all = names
        .iter()
        .zip(genres.iter().cycle())
        .zip(11..)
        .take(count);
    all.map(|((name, genres), seed)| {
        let mut one = (*artist(name, Some(genres))).clone();
        one.art.seed = seed;
        one.url = Some(format!("https://open.spotify.com/artist/{seed}"));
        Rc::new(one)
    })
    .collect()
}

/// What was played on the last days, newest first, and since when it was recorded.
pub fn log(days: &[(u32, usize)], since: u32) -> PlayLog {
    let track = painted("Zuletzt", "Ole Quast", 21);
    let start = Moment::new(Date::new(2026, 5, since), 0, 0);
    let recorded = Coverage {
        source: SourceId::Sample,
        start,
        end: Moment::new(today(), 12, 0),
        result: CoverageResult::Recorded,
    };
    let plays = days.iter().flat_map(|(day, count)| {
        let at = |n| Moment::new(Date::new(2026, 5, *day), 9, 5 + n as u16);
        (0..*count).map(at).map(|at| play(&track, at))
    });
    PlayLog::new(plays.collect(), vec![recorded], Moment::new(today(), 12, 0))
}

pub fn listed<T>(period: Period, entries: Vec<Rc<T>>) -> Listed<T> {
    let mut now = ranking(today(), entries);
    now.period = period;
    Listed { now, earlier: None }
}

pub fn full() -> Music {
    Music {
        songs: Period::ALL.map(|period| listed(period, songs(7))).into(),
        artists: Period::ALL.map(|period| listed(period, artists(7))).into(),
        log: Some(log(&[(14, 2), (13, 4), (11, 1)], 9)),
        today: today(),
        genres: true,
        sample: false,
    }
}

pub fn nothing() -> Music {
    Music {
        songs: vec![],
        artists: vec![],
        log: None,
        ..full()
    }
}

pub fn draw(music: &Music) -> Widget {
    widget(music, &Preferences::default(), Language::En).expect("there is music")
}

pub fn view<'a>(widget: &'a Widget, name: &str) -> &'a View {
    let found = widget.views.iter().find(|view| view.name == name);
    found.unwrap_or_else(|| panic!("no {name} in {:?}", names(widget)))
}

pub fn names(widget: &Widget) -> Vec<&str> {
    widget.views.iter().map(|view| view.name.as_str()).collect()
}

/// Every part of a design, also the ones inside others.
pub fn all(parts: &[Part]) -> Vec<&Part> {
    let mut found = Vec::new();
    for part in parts {
        found.push(part);
        found.extend(all(&part.parts));
    }
    found
}

pub fn at(view: &View, width: u32, height: u32) -> &Design {
    fitting(&view.designs, width, height)
}

pub fn has(design: &Design, kind: Kind) -> bool {
    all(&design.parts).iter().any(|part| part.kind == kind)
}

pub fn part(design: &Design, kind: Kind) -> &Part {
    let found = all(&design.parts)
        .into_iter()
        .find(|part| part.kind == kind);
    found.unwrap_or_else(|| panic!("no {kind:?} in {design:?}"))
}

/// Everything a design says, one part in a line. The numbers at the end are its pictures.
pub fn outline(widget: &Widget, design: &Design) -> Vec<String> {
    let line = |part: &Part| {
        let rank = part.rank.map(|rank| format!("{rank}."));
        let texts = [&part.title, &part.detail, &part.label];
        let texts = texts.into_iter().flatten().cloned();
        let seeds = part.pictures.iter().map(|&at| widget.pictures[at].seed);
        let mut words = vec![format!("{:?}", part.kind)];
        words.extend(rank);
        words.push(texts.collect::<Vec<_>>().join(" / "));
        words.extend(seeds.map(|seed| seed.to_string()));
        words.extend(part.fits.map(|fits| format!("fits {fits}")));
        words.retain(|word| !word.is_empty());
        words.join(" ")
    };
    all(&design.parts).into_iter().map(line).collect()
}

pub fn shown(widget: &Widget, name: &str, size: (u32, u32)) -> Vec<String> {
    outline(widget, at(view(widget, name), size.0, size.1))
}

pub fn choose(change: impl FnOnce(&mut Preferences)) -> Preferences {
    let mut prefs = Preferences::default();
    change(&mut prefs);
    prefs
}
