//! The look of the first moment, before the app itself can draw anything.

use crate::{Preferences, Theme};

/// A style sheet that gives the start the chosen colours. The app keeps a copy on the device, and the
/// page applies it at the next start. With "follow the system" both versions are in it, because only
/// the page knows at that moment what the system uses.
pub fn start_style(prefs: &Preferences) -> String {
    let colors = |dark| Theme::start(prefs.palette, prefs.active_background(dark));
    let mut out = format!(":root{{{}}}", colors(true));
    if prefs.follow_system {
        out += &format!(
            "@media (prefers-color-scheme:light){{:root{{{}}}}}",
            colors(false)
        );
    }
    if prefs.less_motion {
        out += "#splash,#splash *{animation:none!important}";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, Palette};

    #[test]
    fn the_start_has_the_chosen_colours() {
        let prefs = Preferences {
            palette: Palette::Iris,
            background: Background::Onyx,
            ..Default::default()
        };
        let style = start_style(&prefs);
        assert!(style.contains("--start-page:#000000;--start-mark:#ccadff;"));
        assert!(!style.contains("@media") && !style.contains("animation"));
    }

    #[test]
    fn following_the_system_brings_both_versions() {
        let prefs = Preferences {
            follow_system: true,
            day_background: Background::Light,
            night_background: Background::Ash,
            ..Default::default()
        };
        let style = start_style(&prefs);
        let (night, day) = style.split_once("@media").unwrap();
        assert!(night.contains("--start-page:#343434"), "{night}");
        assert!(day.contains("--start-page:#f4f4f2"), "{day}");
    }

    #[test]
    fn less_motion_shows_the_still_logo() {
        let prefs = Preferences {
            less_motion: true,
            ..Default::default()
        };
        assert!(start_style(&prefs).contains("animation:none"));
    }
}
