//! Android draws every kind of part with a layout of its own. Nothing else notices a missing one before
//! the home screen says that the widget can't be shown.

use analytify_widget::Kind;
use std::{collections::BTreeSet, fs, path::PathBuf};

fn read(file: &str) -> String {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let file = folder.join("../../apps/client/android").join(file);
    fs::read_to_string(&file).unwrap_or_else(|_| panic!("{}", file.display()))
}

fn name(kind: Kind) -> String {
    let name = serde_json::to_string(&kind).unwrap();
    name.trim_matches('"').to_string()
}

fn layout(name: &str) -> String {
    read(&format!("widget/res/layout/widget_{name}.xml"))
}

#[test]
fn every_kind_has_a_layout() {
    let class = read("widget/java/Widget.kt");
    for kind in Kind::ALL.map(name) {
        let branch = format!("\"{kind}\" -> R.layout.widget_{kind}\n");
        assert!(class.contains(&branch), "{kind}");
        assert!(!layout(&kind).is_empty());
    }
    for frame in ["bare", "slim", "card"] {
        assert!(class.contains(&format!("R.layout.widget_{frame}\n")));
        assert!(layout(frame).contains("@android:id/background"));
        assert!(layout(frame).contains("@+id/widget_parts"));
    }
}

/// A place for a text or picture that no layout has would be left out without a word.
#[test]
fn every_layout_has_places_for_what_it_gets() {
    let places = |kind: Kind| -> &'static [&'static str] {
        match kind {
            Kind::Cover | Kind::Stacked | Kind::Shelf | Kind::Mosaic => &["picture"],
            Kind::Line | Kind::Poster => &["picture", "title", "detail"],
            Kind::LineWide => &["picture", "title", "detail", "label", "parts"],
            Kind::Heading => &["title", "detail", "logo"],
            Kind::Subheading => &["title"],
            Kind::Hero => &["picture", "title", "detail", "rank", "tint"],
            Kind::Row => &["picture", "title", "detail", "rank"],
            Kind::RowText => &["title", "detail", "rank"],
            Kind::Recent => &["picture", "title", "detail", "label"],
            Kind::Artists | Kind::Columns | Kind::Column => &["parts"],
            Kind::Artist => &["picture", "title"],
            Kind::ArtistRow => &["picture", "title", "rank"],
        }
    };
    for kind in Kind::ALL {
        let layout = layout(&name(kind));
        let ids = layout.split("@+id/widget_").skip(1);
        let ids: BTreeSet<_> = ids.map(|rest| rest.split('"').next().unwrap()).collect();
        let expected: BTreeSet<_> = places(kind).iter().copied().collect();
        assert_eq!(ids, expected, "{kind:?}");
    }
}

/// Android refuses the whole widget for any other view.
#[test]
fn layouts_only_use_views_that_a_widget_may_have() {
    let kinds = Kind::ALL.map(name).into_iter();
    let frames = ["bare", "slim", "card", "empty"].map(String::from);
    for name in kinds.chain(frames) {
        let layout = layout(&name);
        for tag in layout.split('<').skip(1) {
            let tag = tag.split([' ', '\n', '>']).next().unwrap();
            let allowed = ["FrameLayout", "LinearLayout", "ImageView", "TextView"];
            assert!(
                allowed.contains(&tag.trim_start_matches('/')),
                "{name}: {tag}"
            );
        }
    }
}

#[test]
fn the_texts_of_the_widget_exist_in_both_languages() {
    let names = |file: &str| -> BTreeSet<String> {
        let text = read(file);
        let found = text.split("<string name=\"").skip(1);
        let found = found.map(|rest| rest.split('"').next().unwrap().to_string());
        found.collect()
    };
    let english = names("widget/res/values/widget.xml");
    assert!(!english.is_empty());
    assert_eq!(english, names("widget/res/values-de/widget.xml"));
}

#[test]
fn the_package_contains_the_widget() {
    let script = read("../../../deploy/android.sh");
    let copied = script
        .find("cp -r apps/client/android/widget/.")
        .expect("copied");
    assert!(copied < script.find("assembleRelease").unwrap());
    let manifest = read("widget/AndroidManifest.xml");
    // The app calls the class by this name.
    assert!(manifest.contains("dev.dioxus.main.Widget\""));
    assert!(read("../../../crates/platform/src/android.rs").contains("\"dev.dioxus.main.Widget\""));
}

/// The list of widgets shows this picture. An empty or tiny one would look like a broken widget.
#[test]
fn the_list_of_widgets_shows_a_real_picture() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let picture = folder.join("../../apps/client/android/widget/res/drawable/widget_preview.png");
    let picture = fs::read(picture).unwrap();
    let number = |at: usize| u32::from_be_bytes(picture[at..at + 4].try_into().unwrap());
    assert!(picture.starts_with(b"\x89PNG"));
    let (width, height) = (number(16), number(20));
    assert!(width >= 500 && height >= 300, "{width}x{height}");
    assert!(
        (5_000..60_000).contains(&picture.len()),
        "{}",
        picture.len()
    );
    assert!(read("widget/res/xml/widget.xml").contains("@drawable/widget_preview"));
}
