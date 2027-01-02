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

/// The places of these are in the frames.
const HOLDERS: [Kind; 3] = [Kind::List, Kind::Columns, Kind::Column];
const FRAMES: [&str; 6] = [
    "slim",
    "card",
    "slim_list",
    "card_list",
    "card_split",
    "card_columns",
];

fn drawn() -> impl Iterator<Item = Kind> {
    let all = Kind::ALL.iter().copied();
    all.filter(|kind| !HOLDERS.contains(kind))
}

#[test]
fn every_kind_has_a_layout() {
    let class = read("widget/java/Widget.kt");
    for kind in drawn().map(name) {
        let branch = format!("\"{kind}\" -> R.layout.widget_{kind}\n");
        assert!(class.contains(&branch), "{kind}");
        assert!(!layout(&kind).is_empty());
    }
    for frame in FRAMES {
        assert!(class.contains(&format!("R.layout.widget_{frame}\n")));
        assert!(layout(frame).contains("@android:id/background"));
        let places = ["@+id/widget_parts", "@+id/widget_right"];
        assert!(places.iter().any(|place| layout(frame).contains(place)));
    }
}

/// A place for a text or picture that no layout has would be left out without a word.
#[test]
fn every_layout_has_places_for_what_it_gets() {
    let places = |kind: Kind| -> &'static [&'static str] {
        match kind {
            Kind::Cover | Kind::Stacked | Kind::Shelf | Kind::Mosaic => &["picture"],
            Kind::Caption => &["title", "logo"],
            Kind::Line => &["picture", "title", "detail", "label"],
            Kind::LineWide => &["picture", "title", "detail", "label", "parts"],
            Kind::Poster | Kind::PosterTop => &["picture", "title", "detail"],
            Kind::Heading => &["title", "detail", "logo"],
            Kind::Subheading => &["title"],
            Kind::Hero => &[
                "open", "picture", "title", "detail", "label", "rank", "tint",
            ],
            Kind::Row => &["open", "picture", "title", "detail", "label", "rank"],
            Kind::RowText => &["open", "title", "detail", "label", "rank"],
            Kind::Tile => &["open", "picture", "title"],
            Kind::Day => &["picture", "title", "label"],
            Kind::Tiles => &["parts"],
            Kind::List | Kind::Columns | Kind::Column => &[],
        }
    };
    for kind in &drawn().collect::<Vec<_>>() {
        let layout = layout(&name(*kind));
        let ids = layout.split("@+id/widget_").skip(1);
        let ids: BTreeSet<_> = ids.map(|rest| rest.split('"').next().unwrap()).collect();
        let expected: BTreeSet<_> = places(*kind).iter().copied().collect();
        assert_eq!(ids, expected, "{kind:?}");
    }
}

/// Android refuses the whole widget for any other view.
#[test]
fn layouts_only_use_views_that_a_widget_may_have() {
    let kinds = drawn().map(name);
    let frames = FRAMES.into_iter().chain(["empty"]).map(String::from);
    for name in kinds.chain(frames) {
        let layout = layout(&name);
        for tag in layout.split('<').skip(1) {
            let tag = tag.split([' ', '\n', '>']).next().unwrap();
            let allowed = [
                "FrameLayout",
                "LinearLayout",
                "ImageView",
                "TextView",
                "ListView",
            ];
            assert!(
                allowed.contains(&tag.trim_start_matches('/')),
                "{name}: {tag}"
            );
        }
    }
}

/// Many home screens draw a widget in the background. A list inside an added part then stays empty, so
/// lists may only stand in the frames.
#[test]
fn lists_only_stand_in_frames() {
    for kind in drawn().map(name) {
        assert!(!layout(&kind).contains("<ListView"), "{kind}");
    }
    let class = read("widget/java/Widget.kt");
    for (frame, count) in FRAMES.into_iter().zip([0, 0, 1, 1, 1, 2]) {
        let layout = layout(frame);
        assert_eq!(layout.matches("<ListView").count(), count, "{frame}");
        // Older systems fill the place beside each of them.
        assert_eq!(layout.matches("@+id/widget_still").count(), count);
        for id in layout.split("@+id/").skip(1) {
            let id = id.split('"').next().unwrap();
            assert!(class.contains(&format!("R.id.{id}")), "{frame}: {id}");
        }
    }
}

/// The words of a heading are small, and a finger is not. Clear areas over them reach to the edges of the
/// widget and take the touches, so that nothing looks larger.
#[test]
fn a_finger_hits_every_heading() {
    for (frame, areas) in [
        ("card", &["turn", "span"][..]),
        ("card_list", &["turn", "span"]),
        ("card_split", &["turn", "span"]),
        ("card_columns", &["turn", "span", "right"]),
    ] {
        let layout = layout(frame);
        // What comes last in a frame lies on top of the rest.
        let (_, top) = layout.rsplit_once("<LinearLayout").unwrap();
        assert!(top.contains("android:layout_width=\"match_parent\""));
        assert!(top.contains("android:layout_height=\"48dp\""), "{frame}");
        assert!(!top.contains("padding") && !top.contains("margin"));
        let found = top.split("@+id/widget_touch_").skip(1);
        let found: Vec<_> = found.map(|rest| rest.split('"').next().unwrap()).collect();
        assert_eq!(found, areas, "{frame}");
    }
    // This one reaches over the end of the list above it instead.
    let heading = layout("subheading");
    assert!(heading.contains("android:minHeight=\"40dp\""));
    assert!(heading.contains("android:layout_marginTop=\"-12dp\""));
    assert!(heading.contains("android:paddingTop=\"12dp\""));
    let below = layout("card_list");
    let (_, below) = below.split_once("@+id/widget_below").unwrap();
    let below = below.split("/>").next().unwrap();
    assert!(below.contains("android:layout_marginTop=\"-12dp\""));
    assert!(below.contains("android:paddingTop=\"12dp\""));
}

/// Android draws a new view over the one before. An area that only the one before needed would otherwise
/// keep taking touches there and lead to the wrong list.
#[test]
fn touch_areas_start_hidden_in_every_drawing() {
    let class = read("widget/java/Widget.kt");
    let hidden = class
        .find("for (id in TOUCHES) views.setViewVisibility(id, View.GONE)")
        .expect("hidden");
    assert!(hidden < class.find("turns(views, it,").unwrap());
    let (_, all) = class.split_once("TOUCHES = listOf(").unwrap();
    let all = all.split(')').next().unwrap();
    for area in ["turn", "span", "right"] {
        assert!(all.contains(&format!("R.id.widget_touch_{area}")), "{area}");
    }
}

/// The class counts how many rows fit, and the sizes in Rust do too.
#[test]
fn rows_are_as_high_as_everyone_counts() {
    for kind in ["row", "row_text"] {
        assert!(layout(kind).contains("android:layout_height=\"42dp\""));
        // A list ignores the height, and the rows would touch each other.
        assert!(layout(kind).contains("android:minHeight=\"42dp\""));
    }
    assert!(read("widget/java/Widget.kt").contains("const val ROW = 42\n"));
}

/// A class that the manifest does not name can't be opened, and another app must not open it.
#[test]
fn links_are_opened_by_a_class_of_the_app_alone() {
    let class = read("widget/java/Widget.kt");
    assert!(class.contains("class WidgetLink : Activity()"));
    let manifest = read("widget/AndroidManifest.xml");
    let entry = manifest
        .split("<activity")
        .find(|entry| entry.contains("dev.dioxus.main.WidgetLink\""));
    let entry = entry.expect("named").split("/>").next().unwrap();
    assert!(entry.contains("android:exported=\"false\""));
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
