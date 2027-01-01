//! What a widget is made of.

use analytify_core::Art;
use analytify_ui::{Preferences, Theme};
use serde::Serialize;

/// What stands around all parts of a design.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    Card,
    /// A card for a single narrow column.
    Slim,
}

macro_rules! kinds {
    ($($(#[$doc:meta])* $kind:ident),* $(,)?) => {
        /// How a part looks. Each system draws every kind in its own way.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Kind {
            $($(#[$doc])* $kind),*
        }

        impl Kind {
            pub const ALL: &[Self] = &[$(Self::$kind),*];
        }
    };
}

kinds! {
    /// One picture over all the room there is.
    Cover,
    /// The logo with a word or two, where a heading has no room.
    Caption,
    /// One of several pictures below each other.
    Stacked,
    /// A picture with texts beside it.
    Line,
    /// The same with more room.
    LineWide,
    /// A picture at the end of a line.
    Shelf,
    /// A large picture with its name below. It takes all the room.
    Poster,
    /// The same above a list. Its size is limited.
    PosterTop,
    /// The first picture twice as large as five others around it, above a list. Its size is limited.
    Mosaic,
    /// What the widget shows.
    Heading,
    /// What the parts below it show.
    Subheading,
    /// The first place, on a coloured surface.
    Hero,
    Row,
    /// The same without a picture.
    RowText,
    /// Rows or pictures that can be scrolled. It takes the room that the others leave.
    List,
    /// Pictures beside each other.
    Tiles,
    Tile,
    /// One of the last days, as a bar with a number above and its name below.
    Day,
    /// Columns beside each other. They take all the room.
    Columns,
    Column,
}

/// A graphic in place of a picture. It has one colour, so that it follows light and dark.
#[derive(Clone, PartialEq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Chart {
    /// A circle of parts that add up to 1, from the strongest colour to the weakest.
    Donut(Vec<f64>),
    /// One share of a circle.
    Ring(f64),
    /// A bar, as a share of the longest one.
    Bar(f64),
}

fn is_false(value: &bool) -> bool {
    !value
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart: Option<Chart>,
    /// Whether the pictures are round.
    #[serde(skip_serializing_if = "is_false")]
    pub round: bool,
    /// A heading with the logo belongs to the whole widget.
    #[serde(skip_serializing_if = "is_false")]
    pub logo: bool,
    /// The view that a touch on the title leads to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    /// The view that a touch on the detail leads to, with another period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<String>,
    /// The page at the provider that a touch opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// How many parts of a list fit into the smallest place of its design, for systems that can't
    /// scroll.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fits: Option<usize>,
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

/// One list in one period, in every size. A touch on the widget leads from one view to the next.
#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct View {
    pub name: String,
    pub designs: Vec<Design>,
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
    pub(crate) fn new(art: &Art) -> Self {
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
pub struct Colors {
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
    pub(crate) fn new(prefs: &Preferences, dark: bool) -> Self {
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
    pub(crate) light: Colors,
    pub(crate) dark: Colors,
    pub pictures: Vec<Picture>,
    /// The first one shows until someone touches the widget.
    pub views: Vec<View>,
}

impl Widget {
    pub fn to_text(&self) -> String {
        let files: Vec<_> = self.pictures.iter().map(|p| &p.file).collect();
        serde_json::json!({
            "colors": { "light": self.light, "dark": self.dark },
            "pictures": files,
            "views": self.views,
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
    pub(crate) fn new(kind: Kind) -> Self {
        Self {
            kind,
            title: None,
            detail: None,
            label: None,
            rank: None,
            pictures: Vec::new(),
            chart: None,
            round: false,
            logo: false,
            turn: None,
            span: None,
            link: None,
            fits: None,
            parts: Vec::new(),
        }
    }

    pub(crate) fn titled(kind: Kind, title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::new(kind)
        }
    }

    pub(crate) fn holding(kind: Kind, parts: Vec<Part>) -> Self {
        Self {
            parts,
            ..Self::new(kind)
        }
    }
}
