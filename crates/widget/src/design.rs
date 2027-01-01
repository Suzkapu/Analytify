use analytify_core::{Art, Artist, Date, Period, Play, Track};
use analytify_ui::{Language, Preferences, Theme};
use serde::Serialize;
use std::rc::Rc;

/// What there is to show.
pub struct Music {
    pub songs: Vec<Rc<Track>>,
    pub artists: Vec<Rc<Artist>>,
    /// Newest first.
    pub plays: Vec<Play>,
    pub period: Period,
    pub today: Date,
    /// Whether everything is invented.
    pub sample: bool,
}

/// What stands around all parts of a design.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// Nothing, only the parts.
    Bare,
    Card,
    /// A card for a single narrow column.
    Slim,
}

/// How a part looks. Each system draws every kind in its own way.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One picture over all the room there is.
    Cover,
    /// One of several pictures below each other.
    Stacked,
    /// A picture with a title beside it.
    Line,
    /// The same with a label above the title.
    LineWide,
    /// A picture at the end of a line.
    Shelf,
    /// A large picture with a title below it.
    Poster,
    /// The first picture twice as large as five others around it.
    Mosaic,
    /// Carries the logo if it has a detail.
    Heading,
    Subheading,
    /// The first place, on a coloured surface.
    Hero,
    Row,
    RowText,
    /// A play with its time.
    Recent,
    /// Artists beside each other.
    Artists,
    Artist,
    /// An artist below others.
    ArtistRow,
    /// Columns beside each other.
    Columns,
    Column,
}

impl Kind {
    pub const ALL: [Self; 18] = [
        Self::Cover,
        Self::Stacked,
        Self::Line,
        Self::LineWide,
        Self::Shelf,
        Self::Poster,
        Self::Mosaic,
        Self::Heading,
        Self::Subheading,
        Self::Hero,
        Self::Row,
        Self::RowText,
        Self::Recent,
        Self::Artists,
        Self::Artist,
        Self::ArtistRow,
        Self::Columns,
        Self::Column,
    ];
}

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Part {
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<usize>,
    /// Places in [`Widget::pictures`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
}

/// One look, for every place that has at least this much room.
#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Design {
    /// In the units of the system that do not depend on the screen.
    pub width: u32,
    pub height: u32,
    pub frame: Frame,
    pub parts: Vec<Part>,
}

impl Design {
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).expect("only texts and numbers")
    }
}

/// A picture that has to lie next to the description.
#[derive(Clone, PartialEq, Debug)]
pub struct Picture {
    pub file: String,
    /// Where it comes from. Without that it is drawn from `seed`.
    pub url: Option<String>,
    pub seed: u32,
}

impl Picture {
    fn new(art: &Art) -> Self {
        let mut picture = Self {
            file: String::new(),
            url: None,
            seed: art.seed,
        };
        picture.give_up();
        let safe = art.image.as_ref().filter(|url| url.starts_with("https://"));
        if let Some(url) = safe {
            picture.file = format!("cover-{:016x}", mark(url));
            picture.url = Some(url.clone());
        }
        picture
    }

    /// The picture can't be loaded, so a drawn one takes its place.
    pub fn give_up(&mut self) {
        self.url = None;
        self.file = format!("drawn-{:08x}", self.seed);
    }
}

/// A short name that always stays the same for the same text.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[derive(Clone, PartialEq, Debug, Serialize)]
struct Colors {
    surface: String,
    rim: String,
    text: String,
    quiet: String,
    accent: String,
    /// Below the first place, and the accent that is readable there.
    tint: String,
    bright: String,
}

impl Colors {
    fn new(prefs: &Preferences, dark: bool) -> Self {
        let theme = Theme::new(prefs.palette, prefs.active_background(dark));
        Self {
            surface: theme.surface.css(),
            rim: theme.divider.css(),
            text: theme.text.css(),
            quiet: theme.quiet.css(),
            accent: theme.accent.css(),
            tint: theme.choice.css(),
            bright: theme.bright.css(),
        }
    }
}

/// Everything a system needs to draw the widget in any size.
#[derive(Clone, PartialEq, Debug)]
pub struct Widget {
    light: Colors,
    dark: Colors,
    pub pictures: Vec<Picture>,
    pub designs: Vec<Design>,
}

impl Widget {
    pub fn to_text(&self) -> String {
        let files: Vec<_> = self.pictures.iter().map(|p| &p.file).collect();
        serde_json::json!({
            "colors": { "light": self.light, "dark": self.dark },
            "pictures": files,
            "designs": self.designs,
        })
        .to_string()
    }
}

/// The design that Android takes for a place: of those that fit the one closest to its size. If none
/// does, the smallest.
pub fn fitting(designs: &[Design], width: u32, height: u32) -> &Design {
    let fits = |d: &&Design| d.width <= width && d.height <= height;
    let distance = |d: &&Design| (width - d.width).pow(2) + (height - d.height).pow(2);
    let found = designs.iter().filter(fits).min_by_key(distance);
    found.unwrap_or(&designs[0])
}

impl Part {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            title: None,
            detail: None,
            label: None,
            rank: None,
            pictures: Vec::new(),
            parts: Vec::new(),
        }
    }

    fn titled(kind: Kind, title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::new(kind)
        }
    }

    fn holding(kind: Kind, parts: Vec<Part>) -> Self {
        Self {
            parts,
            ..Self::new(kind)
        }
    }
}

/// Puts the parts together and collects their pictures on the way.
struct Builder<'a> {
    music: &'a Music,
    l: Language,
    pictures: Vec<Picture>,
}

impl Builder<'_> {
    fn picture(&mut self, art: &Art) -> Vec<usize> {
        let picture = Picture::new(art);
        let known = self.pictures.iter().position(|p| p.file == picture.file);
        vec![known.unwrap_or_else(|| {
            self.pictures.push(picture);
            self.pictures.len() - 1
        })]
    }

    /// The songs from one place to another. There can be fewer.
    fn songs(&mut self, kind: Kind, from: usize, to: usize) -> Vec<Part> {
        let songs = self.music.songs.iter().enumerate();
        let songs = songs.skip(from - 1).take(to + 1 - from);
        songs
            .map(|(index, song)| Part {
                detail: Some(song.artist_names()),
                rank: Some(index + 1),
                pictures: self.picture(&song.album.art),
                ..Part::titled(kind, &song.title)
            })
            .collect()
    }

    /// Only covers. Their names are for screen readers.
    fn covers(&mut self, kind: Kind, from: usize, to: usize) -> Vec<Part> {
        let songs = self.songs(kind, from, to).into_iter();
        songs
            .map(|song| Part {
                title: song
                    .title
                    .zip(song.detail)
                    .map(|(t, by)| format!("{t}, {by}")),
                detail: None,
                rank: None,
                ..song
            })
            .collect()
    }

    fn artists(&mut self, kind: Kind, count: usize) -> Vec<Part> {
        let artists = self.music.artists.iter().take(count).enumerate();
        artists
            .map(|(index, artist)| Part {
                rank: (kind == Kind::ArtistRow).then_some(index + 1),
                pictures: self.picture(&artist.art),
                ..Part::titled(kind, &artist.name)
            })
            .collect()
    }

    /// The time for today, the day for anything before.
    fn plays(&mut self, count: usize) -> Vec<Part> {
        let plays = self.music.plays.iter().take(count);
        plays
            .map(|play| Part {
                detail: Some(play.track.artist_names()),
                label: Some(if play.at.date == self.music.today {
                    format!("{:02}:{:02}", play.at.minute / 60, play.at.minute % 60)
                } else {
                    self.l.day(play.at.date)
                }),
                pictures: self.picture(&play.track.album.art),
                ..Part::titled(Kind::Recent, &play.track.title)
            })
            .collect()
    }

    /// Invented music says so everywhere.
    fn origin(&self) -> &'static str {
        if self.music.sample {
            self.l.t("Beispiel", "Sample")
        } else {
            self.l.period(self.music.period)
        }
    }

    fn heading(&self) -> Part {
        Part {
            detail: Some(self.origin().into()),
            ..Part::titled(Kind::Heading, self.l.t("Top-Songs", "Top songs"))
        }
    }

    fn line_wide(&mut self) -> Part {
        let line = self.songs(Kind::LineWide, 1, 1).swap_remove(0);
        Part {
            label: Some(format!("#1 · {}", self.origin())),
            rank: None,
            ..line
        }
    }

    fn mosaic(&mut self) -> Part {
        let covers = self.covers(Kind::Mosaic, 1, 6).into_iter();
        Part {
            pictures: covers.flat_map(|cover| cover.pictures).collect(),
            ..Part::new(Kind::Mosaic)
        }
    }

    fn artists_beside(&mut self, count: usize) -> Vec<Part> {
        let artists = self.artists(Kind::Artist, count);
        if artists.is_empty() {
            return artists;
        }
        let title = self.l.t("Top-Artists", "Top artists");
        vec![
            Part::titled(Kind::Subheading, title),
            Part::holding(Kind::Artists, artists),
        ]
    }

    fn last_played(&mut self, count: usize) -> Vec<Part> {
        let mut plays = self.plays(count);
        if !plays.is_empty() {
            let title = self.l.t("Zuletzt gehört", "Last played");
            plays.insert(0, Part::titled(Kind::Subheading, title));
        }
        plays
    }

    /// Whatever is missing leaves its room to more songs.
    fn everything(&mut self, artists: usize) -> Vec<Part> {
        let whole = !self.music.artists.is_empty() && !self.music.plays.is_empty();
        let mut parts = self.ranking(if whole { 5 } else { 7 });
        parts.extend(self.artists_beside(artists));
        parts.extend(self.last_played(2));
        parts
    }

    /// The heading, the first place and the songs up to this one.
    fn ranking(&mut self, to: usize) -> Vec<Part> {
        let mut parts = vec![self.heading()];
        parts.extend(self.songs(Kind::Hero, 1, 1));
        parts.extend(self.songs(Kind::Row, 2, to));
        parts
    }

    fn songs_and_artists(&mut self) -> Vec<Part> {
        let mut songs = vec![self.heading()];
        songs.extend(self.songs(Kind::Row, 1, 5));
        let title = self.l.t("Top-Artists", "Top artists");
        let mut artists = vec![Part::titled(Kind::Heading, title)];
        artists.extend(self.artists(Kind::ArtistRow, 5));
        columns(songs, artists)
    }

    fn poster_beside_songs(&mut self, kind: Kind) -> Vec<Part> {
        let poster = self.songs(Kind::Poster, 1, 1);
        let songs = self.songs(kind, 2, 4);
        if songs.is_empty() {
            return poster;
        }
        columns(poster, songs)
    }
}

fn columns(left: Vec<Part>, right: Vec<Part>) -> Vec<Part> {
    let sides = [left, right].map(|side| Part::holding(Kind::Column, side));
    vec![Part::holding(Kind::Columns, sides.into())]
}

/// Describes the widget. `None` if there is nothing to show yet.
pub fn widget(music: &Music, prefs: &Preferences, l: Language) -> Option<Widget> {
    if music.songs.is_empty() {
        return None;
    }
    let mut b = Builder {
        music,
        l,
        pictures: Vec::new(),
    };
    let mut designs = Vec::new();
    let mut add = |width, height, frame, parts| {
        designs.push(Design {
            width,
            height,
            frame,
            parts,
        });
    };
    // A cell is 57 to 74 wide and at least 85 high on most phones, see the tests.
    add(40, 40, Frame::Bare, b.covers(Kind::Cover, 1, 1));
    add(40, 150, Frame::Slim, b.covers(Kind::Stacked, 1, 3));
    add(40, 250, Frame::Slim, b.covers(Kind::Stacked, 1, 5));
    add(110, 40, Frame::Card, b.songs(Kind::Line, 1, 1));
    add(190, 40, Frame::Card, vec![b.line_wide()]);
    let mut shelf = b.line_wide();
    shelf.parts = b.covers(Kind::Shelf, 2, 3);
    add(300, 40, Frame::Card, vec![shelf]);
    add(110, 150, Frame::Card, b.songs(Kind::Poster, 1, 1));
    for (height, last) in [(250, 3), (350, 5), (450, 7)] {
        let mut poster = b.songs(Kind::Poster, 1, 1);
        poster.extend(b.songs(Kind::RowText, 2, last));
        add(110, height, Frame::Card, poster);
    }
    let mut top = vec![b.heading()];
    top.extend(b.songs(Kind::Row, 1, 3));
    add(190, 165, Frame::Card, top);
    add(260, 165, Frame::Card, b.poster_beside_songs(Kind::RowText));
    add(330, 165, Frame::Card, b.poster_beside_songs(Kind::Row));
    for (height, last) in [(250, 1), (370, 4), (460, 7)] {
        let mut mosaic = vec![b.mosaic()];
        mosaic.extend(b.songs(Kind::RowText, 1, last));
        add(190, height, Frame::Card, mosaic);
    }
    add(260, 250, Frame::Card, b.ranking(4));
    if !music.artists.is_empty() {
        add(330, 250, Frame::Card, b.songs_and_artists());
    }
    let mut big = b.ranking(if music.artists.is_empty() { 7 } else { 5 });
    big.extend(b.artists_beside(4));
    add(260, 375, Frame::Card, big);
    add(260, 475, Frame::Card, b.everything(4));
    add(330, 475, Frame::Card, b.everything(5));

    Some(Widget {
        light: Colors::new(prefs, false),
        dark: Colors::new(prefs, true),
        pictures: b.pictures,
        designs,
    })
}
