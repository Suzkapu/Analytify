use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Palette {
    #[default]
    Spotify,
    Evergreen,
    Ember,
    Ocean,
    Iris,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Background {
    Light,
    Ash,
    #[default]
    Dark,
    Onyx,
}

impl Palette {
    pub const ALL: [Self; 5] = [
        Self::Spotify,
        Self::Evergreen,
        Self::Ember,
        Self::Ocean,
        Self::Iris,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Spotify => "Spotify",
            Self::Evergreen => "Evergreen",
            Self::Ember => "Ember",
            Self::Ocean => "Ocean",
            Self::Iris => "Iris",
        }
    }

    fn seed(self) -> Rgb {
        Rgb::hex(match self {
            Self::Spotify => 0x1ed760,
            Self::Evergreen => 0x00d9b0,
            Self::Ember => 0xff7d24,
            Self::Ocean => 0x1fa8ff,
            Self::Iris => 0xc27dff,
        })
    }

    /// The neighbouring tone that the colour moves to when text needs more light. Orange turns to
    /// amber and blue to sky, because white would only make them pale.
    fn lighter(self) -> Rgb {
        match self {
            Self::Ember => Rgb::hex(0xffc21a),
            Self::Ocean => Rgb::hex(0x5ce1ff),
            _ => self.seed().brightest(),
        }
    }

    pub fn swatch(self) -> String {
        self.seed().css()
    }
}

impl Background {
    pub const ALL: [Self; 4] = [Self::Light, Self::Ash, Self::Dark, Self::Onyx];

    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Ash => "Ash",
            Self::Dark => "Dark",
            Self::Onyx => "Onyx",
        }
    }

    pub fn swatch(self) -> String {
        self.neutrals()[0].css()
    }

    /// Page, surface, raised surface, divider, control border, text, quiet text.
    fn neutrals(self) -> [Rgb; 7] {
        match self {
            Self::Light => [
                0xf4f4f2, 0xffffff, 0xeaeae7, 0xd6d6d2, 0x7a7a76, 0x161616, 0x434343,
            ],
            Self::Ash => [
                0x343434, 0x3d3d3d, 0x464646, 0x565656, 0xa4a4a4, 0xffffff, 0xe9e9e9,
            ],
            Self::Dark => [
                0x1c1c1c, 0x262626, 0x2d2d2d, 0x3d3d3d, 0x838383, 0xfafafa, 0xc4c4c4,
            ],
            Self::Onyx => [
                0x000000, 0x0e0e0e, 0x1a1a1a, 0x2b2b2b, 0x767676, 0xfafafa, 0xbcbcbc,
            ],
        }
        .map(Rgb::hex)
    }
}

/// Every colour of the interface. Screens only use these roles, never a fixed value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub page: Rgb,
    pub surface: Rgb,
    pub raised: Rgb,
    pub divider: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub quiet: Rgb,
    /// Accent for text, icons, chart marks and focus.
    pub accent: Rgb,
    /// Accent for the logo, icons, marks and lines, which need less contrast than text.
    pub mark: Rgb,
    /// Selected surface with a little of the accent.
    pub tint: Rgb,
    /// Where the light falls on the first place.
    pub glow: Rgb,
    /// Where the light falls on the current choice, and the accent that is readable there. With more
    /// colour in it only a pale accent would be.
    pub choice: Rgb,
    pub bright: Rgb,
    /// Main action and the text on it.
    pub fill: Rgb,
    pub on_fill: Rgb,
    /// The dots behind everything.
    pub dot: Rgb,
    light: bool,
    /// How much glass covers what is behind it, in percent.
    cover: u8,
    /// How much a card covers with full glass.
    full_veil: f32,
}

const AAA: f32 = 7.0;

/// How much a card covers what is behind it.
const VEIL: f32 = 0.7;

/// The same for full glass, as far as titles stay readable with a dot behind them. Ash has the least
/// room for that, and on a light page white can't get any whiter.
const fn full_veil(background: Background) -> f32 {
    match background {
        Background::Light => 0.62,
        Background::Ash => VEIL,
        Background::Dark | Background::Onyx => 0.56,
    }
}

/// How far the middle of a card goes from its own colour to that of the page.
const SOFT_CLEAR: f32 = 0.4;
const FULL_CLEAR: f32 = 0.8;

/// How much of its own grey full glass has. It is clear, so its shade keeps text readable.
const FULL_COVER: f32 = 0.35;
const FULL_MENU_COVER: f32 = 0.5;

/// How strongly full glass shades what is behind a bar. Menus have quieter text and need more.
const BAR_SHADE: f32 = 0.62;

/// How pure dark accents are at least.
const PURE: f32 = 0.86;

/// Contrast for icons, marks and lines.
const MARK: f32 = 3.0;

impl Theme {
    pub fn new(palette: Palette, background: Background) -> Self {
        let [page, surface, raised, divider, border, text, quiet] = background.neutrals();
        let light = background == Background::Light;
        let seed = palette.seed();
        let strong = seed.strong(PURE);
        let tint = surface.mix(seed, if light { 0.2 } else { 0.06 });
        // On the middle grey of Ash more colour would leave no accent that is readable on it.
        let (shine, lit) = match background {
            Background::Light => (0.55, 0.42),
            Background::Ash => (0.22, 0.16),
            Background::Dark | Background::Onyx => (0.3, 0.22),
        };
        let glow = surface.mix(seed, shine);
        let choice = surface.mix(seed, lit);
        // Move the accent towards black or white until it is readable on every surface. A dark one
        // starts from the strong colour, or it turns grey. A light one gets as bright as its colour
        // allows before any white is mixed in.
        let (from, end) = if light {
            (strong, Rgb::hex(0x000000))
        } else {
            (palette.lighter(), Rgb::hex(0xffffff))
        };
        let steps = |a: Rgb, b: Rgb| (0..=50).map(move |step| a.mix(b, step as f32 / 50.0));
        let readable = |surfaces: &[Rgb]| {
            let brighter = steps(seed, from).filter(|_| !light);
            brighter
                .chain(steps(from, end))
                .find(|color| surfaces.iter().all(|s| color.contrast(*s) >= AAA))
                .unwrap_or(end)
        };
        let accent = readable(&[page, surface, raised, tint]);
        let bright = readable(&[surface, raised, tint, choice]);
        // Everything that is no text stays closer to the colour itself.
        let mark = [seed]
            .into_iter()
            .chain(steps(from, end))
            .find(|color| {
                let on = [page, surface, raised, tint];
                on.iter().all(|s| color.contrast(*s) >= MARK)
            })
            .unwrap_or(accent);
        Self {
            page,
            surface,
            raised,
            divider,
            border,
            text,
            quiet,
            accent,
            mark,
            tint,
            glow,
            choice,
            bright,
            fill: seed,
            on_fill: Rgb::hex(0x0a0a0a),
            dot: if light { mark } else { seed.strong(0.7) },
            light,
            full_veil: full_veil(background),
            // On white and on a middle grey it has to cover more, so that its text stays readable.
            cover: match background {
                Background::Light => 88,
                Background::Ash => 89,
                Background::Dark | Background::Onyx => 78,
            },
        }
    }

    /// What full glass with this much grey and shade looks like over something else.
    fn full_glass(&self, behind: Rgb, cover: f32, shade: f32) -> Rgb {
        let toward = Rgb::hex(if self.light { 0xffffff } else { 0x000000 });
        behind.mix(toward, shade).mix(self.raised, cover)
    }

    /// The middle of a glass card. In the dark it is closer to the page than its corners. A light card
    /// stays white, or it would be lost on the page.
    fn clear_card(&self, clear: f32) -> Rgb {
        let clear = if self.light { 0.0 } else { clear };
        self.surface.mix(self.page, clear)
    }

    /// The least shade that keeps quiet text and links in a menu readable over white and black.
    fn menu_shade(&self) -> f32 {
        let readable = |shade: &f32| {
            [0xffffff, 0x000000]
                .map(Rgb::hex)
                .into_iter()
                .all(|behind| {
                    let glass = self.full_glass(behind, FULL_MENU_COVER, *shade);
                    [self.quiet, self.accent]
                        .iter()
                        .all(|c| c.contrast(glass) >= AAA)
                })
        };
        let mut steps = (80..100).map(|step| step as f32 / 100.0);
        steps.find(readable).unwrap_or(1.0)
    }

    /// The colours of the animation while the app loads, as CSS variables: page, logo, its bright
    /// edge and the bolt, bars, and the light around them.
    pub(crate) fn start(palette: Palette, background: Background) -> String {
        let theme = Self::new(palette, background);
        let seed = palette.seed();
        let (white, black) = (Rgb::hex(0xffffff), Rgb::hex(0x000000));
        // On a light page a bright bolt would disappear.
        let (hot, bars) = if theme.light {
            (seed.mix(black, 0.2), seed.mix(white, 0.5))
        } else {
            (seed.mix(white, 0.75), seed.mix(black, 0.43))
        };
        let mut out = String::new();
        for (name, color) in [
            ("page", theme.page),
            ("mark", theme.mark),
            ("hot", hot),
            ("bars", bars),
            ("light", seed),
        ] {
            let _ = write!(out, "--start-{name}:{};", color.css());
        }
        out
    }

    /// The roles as CSS variables for the root element.
    pub fn css(&self) -> String {
        let mut out = format!(
            "color-scheme:{};--shadow:{};--shine:{};{};",
            if self.light { "light" } else { "dark" },
            if self.light {
                "rgb(0 0 0/.16)"
            } else {
                "rgb(0 0 0/.5)"
            },
            if self.light {
                "rgb(255 255 255/.9)"
            } else {
                "rgb(255 255 255/.16)"
            },
            // The edge of glass from its lit corner to the shaded middle and the far corner.
            if self.light {
                "--rim:rgb(0 0 0/.1),rgb(0 0 0/.22) 45%,rgb(0 0 0/.14);--behind:blur(12px) saturate(1.5);--shade:rgb(255 255 255/.15)"
            } else {
                "--rim:rgb(255 255 255/.36),rgb(255 255 255/.1) 32%,rgb(255 255 255/.07) 65%,rgb(255 255 255/.26);--behind:blur(12px) saturate(1.5);--shade:rgb(0 0 0/.4)"
            },
        );
        for (name, color) in [
            ("page", self.page),
            ("surface", self.surface),
            ("raised", self.raised),
            ("divider", self.divider),
            ("border", self.border),
            ("text", self.text),
            ("quiet", self.quiet),
            ("accent", self.accent),
            ("mark", self.mark),
            ("tint", self.tint),
            ("glow", self.glow),
            ("choice", self.choice),
            ("bright", self.bright),
            ("fill", self.fill),
            ("on-fill", self.on_fill),
            ("dot", self.dot),
        ] {
            let _ = write!(out, "--{name}:{};", color.css());
        }
        let _ = write!(out, "--cover:{}%;", self.cover);
        let toward = if self.light { "255 255 255" } else { "0 0 0" };
        let _ = write!(
            out,
            "--full-cover:{}%;--full-menu-cover:{}%;--full-shade:rgb({toward}/{BAR_SHADE});--full-menu-shade:rgb({toward}/{});",
            FULL_COVER * 100.0,
            FULL_MENU_COVER * 100.0,
            self.menu_shade()
        );
        out += if self.light {
            "--full-rim:rgb(255 255 255),rgb(0 0 0/.3) 30%,rgb(0 0 0/.12) 65%,rgb(255 255 255/.95);--full-shine:rgb(255 255 255/.95);--full-lift:1;\
             --gloss:inset 1px 1px 0 rgb(255 255 255),inset -1px -1px 0 rgb(0 0 0/.09);\
             --full-gloss:inset 1.5px 1.5px 0 rgb(255 255 255),inset -1.5px -2.5px 0 rgb(0 0 0/.16);\
             --glint:rgb(255 255 255);--glint-low:rgb(0 0 0/.1);--full-glint:rgb(255 255 255);--full-glint-low:rgb(0 0 0/.24);\
             --sheen:50%;--full-sheen:90%;"
        } else {
            "--full-rim:rgb(255 255 255/.85),rgb(255 255 255/.2) 30%,rgb(255 255 255/.1) 65%,rgb(255 255 255/.6);--full-shine:rgb(255 255 255/.3);--full-lift:1.9;\
             --gloss:inset 1px 1px 0 rgb(255 255 255/.22),inset -1px -1px 0 rgb(255 255 255/.08);\
             --full-gloss:inset 1.5px 1.5px 0 rgb(255 255 255/.45),inset -1px -1px 0 rgb(255 255 255/.22);\
             --glint:rgb(255 255 255/.3);--glint-low:rgb(255 255 255/.14);--full-glint:rgb(255 255 255/.65);--full-glint-low:rgb(255 255 255/.32);\
             --sheen:14%;--full-sheen:30%;"
        };
        // Cards let the dots behind them through and still have the colour of their role.
        for (name, color, veil) in [
            ("veil-lit", self.raised, VEIL),
            ("veil", self.surface, VEIL),
            ("full-veil-lit", self.raised, self.full_veil),
            ("full-veil", self.surface, self.full_veil),
        ] {
            let [r, g, b] = color.through(self.page, veil).0;
            let _ = write!(out, "--{name}:rgb({r} {g} {b}/{veil});");
        }
        for (name, clear, veil) in [
            ("body", SOFT_CLEAR, VEIL),
            ("full-body", FULL_CLEAR, self.full_veil),
        ] {
            let [r, g, b] = self.clear_card(clear).through(self.page, veil).0;
            let _ = write!(out, "--{name}:rgb({r} {g} {b}/{veil});");
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb([f32; 3]);

impl Rgb {
    const fn hex(value: u32) -> Self {
        Self([
            (value >> 16 & 255) as f32,
            (value >> 8 & 255) as f32,
            (value & 255) as f32,
        ])
    }

    fn mix(self, other: Self, amount: f32) -> Self {
        let mut out = self.0;
        for (a, b) in out.iter_mut().zip(other.0) {
            *a = (*a + (b - *a) * amount).round();
        }
        Self(out)
    }

    /// The same colour with less grey in it. The green of Spotify has a purity of 0.86.
    fn strong(self, pure: f32) -> Self {
        let most = self.0.into_iter().fold(0.0, f32::max);
        let least = self.0.into_iter().fold(255.0, f32::min);
        let stretch = (pure * most / (most - least)).max(1.0);
        Self(self.0.map(|v| (most - (most - v) * stretch).round()))
    }

    /// The same colour with as much light as it can have.
    fn brightest(self) -> Self {
        let most = self.0.into_iter().fold(0.0, f32::max);
        Self(self.0.map(|v| (v * 255.0 / most).round()))
    }

    /// From 0 for grey to 1 for a pure colour.
    #[cfg(test)]
    fn saturation(self) -> f32 {
        let most = self.0.into_iter().fold(0.0, f32::max);
        let least = self.0.into_iter().fold(255.0, f32::min);
        (most - least) / most
    }

    /// The colour that looks like `self` when it covers `behind` only by `amount`.
    fn through(self, behind: Self, amount: f32) -> Self {
        let mut out = self.0;
        for (a, b) in out.iter_mut().zip(behind.0) {
            *a = ((*a - b * (1.0 - amount)) / amount)
                .round()
                .clamp(0.0, 255.0);
        }
        Self(out)
    }

    pub fn bytes(self) -> [u8; 3] {
        self.0.map(|v| v as u8)
    }

    pub fn css(self) -> String {
        let [r, g, b] = self.bytes();
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    fn luminance(self) -> f32 {
        let [r, g, b] = self.0.map(|v| {
            let v = v / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Contrast ratio as defined by WCAG.
    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_follows_wcag() {
        let ratio = Rgb::hex(0x000000).contrast(Rgb::hex(0xffffff));
        assert!((ratio - 21.0).abs() < 0.01);
    }

    #[test]
    fn all_twenty_combinations_are_readable() {
        for palette in Palette::ALL {
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                let check = |name: &str, a: Rgb, b: Rgb, least: f32| {
                    let ratio = a.contrast(b);
                    assert!(
                        ratio >= least,
                        "{palette:?} {background:?} {name}: {ratio:.2}"
                    );
                };
                for surface in [t.page, t.surface, t.raised, t.tint] {
                    check("text", t.text, surface, 7.0);
                    check("quiet text", t.quiet, surface, 7.0);
                    check("accent", t.accent, surface, 7.0);
                }
                check("main action", t.on_fill, t.fill, 7.0);
                // The name of the current choice, from its lit corner to the other end.
                for surface in [t.choice, t.tint, t.raised] {
                    check("current choice", t.bright, surface, 7.0);
                }
                // The logo, icons, marks and lines are no text and may have more colour.
                for surface in [t.page, t.surface, t.raised, t.tint] {
                    check("mark", t.mark, surface, 3.0);
                }
                for surface in [t.page, t.surface, t.raised] {
                    check("control border", t.border, surface, 3.0);
                }
            }
        }
    }

    /// Measured in the sketches: the page, a panel on it and the brand green on both.
    #[test]
    fn the_starting_look_matches_the_sketches() {
        let t = Theme::new(Palette::default(), Background::default());
        assert_eq!(t.page.css(), "#1c1c1c");
        assert_eq!(t.surface.css(), "#262626");
        assert_eq!(t.accent.css(), "#1ed760");
        // The lit corner of the current choice is greener than in the sketches (#22432e), which looked
        // washed out.
        assert_eq!(t.choice.css(), "#244d33");
        assert_eq!(t.bright.css(), "#24fd71");
        assert_eq!(t.fill.css(), "#1ed760");
    }

    #[test]
    fn a_veil_keeps_the_colour_of_the_card() {
        for background in Background::ALL {
            let t = Theme::new(Palette::Spotify, background);
            for (role, veil) in [
                (t.surface, VEIL),
                (t.raised, VEIL),
                (t.surface, full_veil(background)),
                (t.raised, full_veil(background)),
            ] {
                let shown = t.page.mix(role.through(t.page, veil), veil);
                let off = shown.0.iter().zip(role.0).map(|(a, b)| (a - b).abs());
                // White is the end of the scale, so a card on the light page stays a little darker.
                assert!(off.fold(0.0, f32::max) <= 5.0, "{background:?} {shown:?}");
            }
        }
    }

    /// The browser tests measure that names in the navigation stay readable with these values.
    #[test]
    fn glass_covers_more_where_text_has_less_contrast() {
        for (background, cover) in [
            (Background::Light, 88),
            (Background::Ash, 89),
            (Background::Dark, 78),
            (Background::Onyx, 78),
        ] {
            let css = Theme::new(Palette::Spotify, background).css();
            assert!(
                css.contains(&format!("--cover:{cover}%;")),
                "{background:?}"
            );
        }
    }

    /// Soft lies between the weak level of the first version (6 px) and the first strong one (16 px).
    #[test]
    fn soft_glass_blurs_less_than_the_first_strong_one() {
        for background in Background::ALL {
            let css = Theme::new(Palette::Spotify, background).css();
            assert!(css.contains("--behind:blur(12px)"), "{background:?}");
        }
    }

    /// Clear cards are lit at two corners and closer to the page between them, never brighter than
    /// the surfaces that text was checked on.
    #[test]
    fn clear_cards_keep_their_text_readable() {
        for palette in Palette::ALL {
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                for clear in [SOFT_CLEAR, FULL_CLEAR] {
                    let card = t.clear_card(clear);
                    assert_ne!(card == t.surface, !t.light, "{background:?} {clear}");
                    for color in [t.text, t.quiet, t.accent] {
                        let ratio = color.contrast(card);
                        assert!(ratio >= AAA, "{palette:?} {background:?}: {ratio:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn cards_let_more_through_with_full_glass_where_text_allows_it() {
        assert_eq!(full_veil(Background::Ash), VEIL);
        for background in [Background::Light, Background::Dark, Background::Onyx] {
            assert!(full_veil(background) < VEIL, "{background:?}");
        }
    }

    /// Full glass covers little, so its shade alone has to keep text readable, whatever lies behind.
    #[test]
    fn text_on_full_glass_is_readable_over_white_and_black() {
        for palette in Palette::ALL {
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                for behind in [Rgb::hex(0xffffff), Rgb::hex(0x000000)] {
                    let bar = t.text.contrast(t.full_glass(behind, FULL_COVER, BAR_SHADE));
                    assert!(bar >= AAA, "{palette:?} {background:?} bar: {bar:.2}");
                    for color in [t.quiet, t.accent] {
                        let menu =
                            color.contrast(t.full_glass(behind, FULL_MENU_COVER, t.menu_shade()));
                        assert!(menu >= AAA, "{palette:?} {background:?} menu: {menu:.2}");
                    }
                    assert!(
                        t.menu_shade() < 1.0,
                        "{palette:?} {background:?}: no glass left"
                    );
                }
            }
        }
    }

    /// A layer below the glass gives the same look as a filter for the brightness, and leaves the
    /// browser one step less to compute for every picture.
    #[test]
    fn glass_is_shaded_by_a_layer_and_not_by_a_filter() {
        for (background, shade) in [
            (Background::Light, "255 255 255/.15"),
            (Background::Ash, "0 0 0/.4"),
            (Background::Dark, "0 0 0/.4"),
            (Background::Onyx, "0 0 0/.4"),
        ] {
            let css = Theme::new(Palette::Spotify, background).css();
            assert!(!css.contains("brightness"), "{background:?}");
            assert!(
                css.contains(&format!("--shade:rgb({shade});")),
                "{background:?}"
            );
        }
    }

    /// Pale palettes looked washed out, so the colour itself is strong in all twenty combinations.
    #[test]
    fn every_palette_is_pure_in_every_background() {
        for palette in Palette::ALL {
            let seed = palette.seed();
            // Violet needs some light in it, or dark text on it becomes hard to read.
            let least = if palette == Palette::Iris { 0.5 } else { 0.85 };
            assert!(seed.saturation() >= least, "{palette:?}");
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                assert_eq!(t.fill, seed, "{palette:?} {background:?}: buttons");
                let mark = t.mark.saturation();
                assert!(mark >= least, "{palette:?} {background:?}: {mark:.2}");
                assert!(t.css().contains(&format!("--mark:{};", t.mark.css())));
            }
            for background in [Background::Dark, Background::Onyx] {
                assert_eq!(Theme::new(palette, background).mark, seed, "{palette:?}");
            }
        }
    }

    /// Orange and blue used to turn pale on their way to readable text.
    #[test]
    fn accents_for_text_keep_their_colour_in_the_dark() {
        for palette in [
            Palette::Spotify,
            Palette::Evergreen,
            Palette::Ember,
            Palette::Ocean,
        ] {
            for background in [Background::Dark, Background::Onyx] {
                let t = Theme::new(palette, background);
                let strong = t.accent.saturation();
                assert!(strong >= 0.7, "{palette:?} {background:?}: {strong:.2}");
                let chosen = t.bright.saturation();
                assert!(chosen >= 0.55, "{palette:?} {background:?}: {chosen:.2}");
            }
        }
    }

    /// Dots are no text, so nothing has to pull their colour towards white or black.
    #[test]
    fn dots_have_a_strong_colour_in_every_combination() {
        for palette in Palette::ALL {
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                let strong = t.dot.saturation();
                assert!(strong >= 0.6, "{palette:?} {background:?}: {strong:.2}");
                let seen = t.dot.contrast(t.page);
                assert!(seen >= 2.2, "{palette:?} {background:?}: {seen:.2}");
                assert!(t.css().contains(&format!("--dot:{};", t.dot.css())));
            }
        }
    }

    /// The nearest dots are not transparent, so only the card lies between them and a title.
    #[test]
    fn titles_stay_readable_with_a_dot_behind_the_card() {
        for palette in Palette::ALL {
            for background in Background::ALL {
                let t = Theme::new(palette, background);
                for role in [t.surface, t.raised] {
                    for veil in [VEIL, full_veil(background)] {
                        let behind = t.dot.mix(role.through(t.page, veil), veil);
                        let ratio = t.text.contrast(behind);
                        assert!(ratio >= 4.5, "{palette:?} {background:?}: {ratio:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_brightest_version_keeps_the_tone() {
        assert_eq!(Rgb::hex(0x1ed760).brightest().css(), "#24ff72");
        assert_eq!(Rgb::hex(0xff7d24).brightest().css(), "#ff7d24");
    }

    /// Pale accents looked washed out: white mixed into the green on Ash, grey into the rest on
    /// Light.
    #[test]
    fn accents_keep_their_colour_on_light_and_ash() {
        let ash = Theme::new(Palette::Spotify, Background::Ash).accent;
        assert!(ash.saturation() >= 0.6, "{:.2}", ash.saturation());
        for palette in Palette::ALL {
            let light = Theme::new(palette, Background::Light);
            for color in [light.accent, light.mark] {
                let strong = color.saturation();
                assert!(strong >= 0.6, "{palette:?}: {strong:.2}");
            }
        }
    }

    #[test]
    fn no_palette_borrows_the_green_of_another() {
        for background in Background::ALL {
            let green = Theme::new(Palette::Spotify, background);
            let iris = Theme::new(Palette::Iris, background);
            assert_ne!(green.accent, iris.accent);
            assert_ne!(green.fill, iris.fill);
            assert_ne!(green.tint, iris.tint);
        }
    }
}
