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
            Self::Evergreen => 0x6bebbd,
            Self::Ember => 0xffa276,
            Self::Ocean => 0x7fcaff,
            Self::Iris => 0xccadff,
        })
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
    /// Selected surface with a little of the accent.
    pub tint: Rgb,
    /// Where the light falls on the current tab, and the accent that is readable there.
    pub glow: Rgb,
    pub bright: Rgb,
    /// Main action and the text on it.
    pub fill: Rgb,
    pub on_fill: Rgb,
    /// The dots behind everything.
    pub dot: Rgb,
    light: bool,
    /// How much glass covers what is behind it, in percent.
    cover: u8,
}

const AAA: f32 = 7.0;

/// How much a card covers what is behind it.
const VEIL: f32 = 0.7;

/// How pure the colour of the dots and of dark accents is.
const PURE: f32 = 0.7;

impl Theme {
    pub fn new(palette: Palette, background: Background) -> Self {
        let [page, surface, raised, divider, border, text, quiet] = background.neutrals();
        let light = background == Background::Light;
        let seed = palette.seed();
        let strong = seed.strong();
        let tint = surface.mix(seed, if light { 0.16 } else { 0.06 });
        // On the middle grey of Ash more colour would leave no accent that is readable on it.
        let shine = match background {
            Background::Light => 0.42,
            Background::Ash => 0.16,
            Background::Dark | Background::Onyx => 0.22,
        };
        let glow = surface.mix(seed, shine);
        // Move the accent towards black or white until it is readable on every surface. A dark one
        // starts from the strong colour, or it turns grey. A light one gets as bright as its colour
        // allows before any white is mixed in.
        let (from, end) = if light {
            (strong, Rgb::hex(0x000000))
        } else {
            (seed.brightest(), Rgb::hex(0xffffff))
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
        let bright = readable(&[surface, raised, tint, glow]);
        let (fill, on_fill) = if light {
            (accent, Rgb::hex(0xffffff))
        } else {
            (seed, Rgb::hex(0x06120b))
        };
        Self {
            page,
            surface,
            raised,
            divider,
            border,
            text,
            quiet,
            accent,
            tint,
            glow,
            bright,
            fill,
            on_fill,
            // Dark enough to stand out on a light page.
            dot: if light { strong.mix(end, 0.25) } else { strong },
            light,
            // On white and on a middle grey it has to cover more, so that its text stays readable.
            cover: match background {
                Background::Light => 86,
                Background::Ash => 88,
                Background::Dark | Background::Onyx => 74,
            },
        }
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
            ("mark", theme.accent),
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
                "--rim:rgb(0 0 0/.1),rgb(0 0 0/.22) 45%,rgb(0 0 0/.14);--behind:blur(16px) saturate(1.6);--shade:rgb(255 255 255/.15)"
            } else {
                "--rim:rgb(255 255 255/.42),rgb(255 255 255/.1) 32%,rgb(255 255 255/.07) 65%,rgb(255 255 255/.26);--behind:blur(16px) saturate(1.7);--shade:rgb(0 0 0/.4)"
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
            ("tint", self.tint),
            ("glow", self.glow),
            ("bright", self.bright),
            ("fill", self.fill),
            ("on-fill", self.on_fill),
            ("dot", self.dot),
        ] {
            let _ = write!(out, "--{name}:{};", color.css());
        }
        let _ = write!(out, "--cover:{}%;", self.cover);
        // Cards let the dots behind them through and still have the colour of their role.
        for (name, color) in [("veil-lit", self.raised), ("veil", self.surface)] {
            let [r, g, b] = color.through(self.page, VEIL).0;
            let _ = write!(out, "--{name}:rgb({r} {g} {b}/{VEIL});");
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

    /// The same colour with less grey in it, about as pure as the green of Spotify.
    fn strong(self) -> Self {
        let most = self.0.into_iter().fold(0.0, f32::max);
        let least = self.0.into_iter().fold(255.0, f32::min);
        let stretch = (PURE * most / (most - least)).max(1.0);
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
                // The lit end of the current tab, where its name gets a brighter accent.
                for surface in [t.glow, t.tint, t.raised] {
                    check("lit accent", t.bright, surface, 7.0);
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
        // The current tab is greener than in the sketches (#22432e), which looked washed out.
        assert_eq!(t.glow.css(), "#244d33");
    }

    #[test]
    fn a_veil_keeps_the_colour_of_the_card() {
        for background in Background::ALL {
            let t = Theme::new(Palette::Spotify, background);
            for role in [t.surface, t.raised] {
                let shown = t.page.mix(role.through(t.page, VEIL), VEIL);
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
            (Background::Light, 86),
            (Background::Ash, 88),
            (Background::Dark, 74),
            (Background::Onyx, 74),
        ] {
            let css = Theme::new(Palette::Spotify, background).css();
            assert!(
                css.contains(&format!("--cover:{cover}%;")),
                "{background:?}"
            );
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
                    let behind = t.dot.mix(role.through(t.page, VEIL), VEIL);
                    let ratio = t.text.contrast(behind);
                    assert!(ratio >= 4.5, "{palette:?} {background:?}: {ratio:.2}");
                }
            }
        }
    }

    #[test]
    fn the_brightest_version_keeps_the_tone() {
        assert_eq!(Rgb::hex(0x1ed760).brightest().css(), "#24ff72");
        assert_eq!(Rgb::hex(0xffa276).brightest().css(), "#ffa276");
    }

    /// Pale accents looked washed out: white mixed into the green on Ash, grey into the rest on
    /// Light.
    #[test]
    fn accents_keep_their_colour_on_light_and_ash() {
        let ash = Theme::new(Palette::Spotify, Background::Ash).accent;
        assert!(ash.saturation() >= 0.6, "{:.2}", ash.saturation());
        for palette in Palette::ALL {
            let light = Theme::new(palette, Background::Light);
            for color in [light.accent, light.fill] {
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
