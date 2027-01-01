//! The pictures, the colours and the file that Android reads.

#[allow(dead_code)]
mod music;

use analytify_core::Period;
use analytify_ui::{Background, Language, Palette, Preferences, Theme};
use analytify_widget::{Music, widget};
use music::*;
use serde_json::Value;
use std::{collections::HashSet, rc::Rc};

#[test]
fn every_picture_is_named_once_and_found() {
    let widget = draw(&full());
    let files: HashSet<_> = widget.pictures.iter().map(|p| &p.file).collect();
    assert_eq!(files.len(), widget.pictures.len());
    for part in widget
        .views
        .iter()
        .flat_map(|v| &v.designs)
        .flat_map(|d| all(&d.parts))
    {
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
        songs: vec![listed(Period::FourWeeks, vec![Rc::new(one)])],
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
        songs: vec![listed(Period::FourWeeks, vec![Rc::new(one)])],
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
    assert!(!text.contains("null") && !text.contains("[]") && !text.contains("false"));
    let view = &json["views"][0];
    assert_eq!(view["name"], "Songs-FourWeeks");
    let small = &view["designs"][0];
    assert_eq!(small["frame"], "slim");
    assert_eq!(small["parts"][0]["kind"], "cover");
    assert_eq!(small["parts"][0]["pictures"][0], 0);
    let chart = &json["views"][6]["designs"][0]["parts"][0]["chart"];
    assert_eq!(chart["donut"].as_array().unwrap().len(), 3);
    assert!(text.contains(r#""chart":{"bar":"#) && text.contains(r#""chart":{"ring":"#));
    assert!(text.contains(r#""round":true"#) && text.contains(r#""logo":true"#));
    assert!(!json["pictures"][0].as_str().unwrap().is_empty());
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

/// A name that changed with an update would load every cover again, and two covers with the same
/// name would replace each other.
#[test]
fn a_cover_keeps_its_name() {
    let mut music = full();
    for (song, end) in music.songs[0].now.entries.iter_mut().zip(["a", "b"]) {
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
