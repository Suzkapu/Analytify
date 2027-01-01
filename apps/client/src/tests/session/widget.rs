//! The widget on the home screen: what the app puts there, and that nothing stays of someone who left.

use super::world::{World, open_settings, signed_in, song, start};
use analytify_platform::{
    Store,
    pretend::{self, HomeScreen, home_screen, use_home_screen},
    write,
};
use analytify_stage::Page;
use serde_json::{Value, json};

fn with_widget() {
    use_home_screen(HomeScreen {
        placed: true,
        ..Default::default()
    });
}

fn shown() -> String {
    home_screen().content.unwrap_or_default()
}

/// A song with a cover at this address.
fn with_cover(id: &str, name: &str, cover: &str) -> Value {
    let mut song = song(id, name);
    song["album"]["images"] = json!([{"url": cover, "width": 300, "height": 300}]);
    song
}

fn top(world: &World, songs: &[Value]) {
    let list = json!({"items": songs, "next": null, "total": songs.len()});
    world.answers("GET /v1/me/top/tracks", Some((200, list.to_string())));
}

fn come_back(page: &mut Page) {
    page.meanwhile(pretend::come_back);
}

#[test]
fn it_shows_the_music_of_whoever_signs_in() {
    let _world = World::new();
    with_widget();
    let _page = signed_in();
    for text in ["Hafenkran", "Lina Nord", "4 weeks", "Last played", "11:00"] {
        assert!(shown().contains(text), "{text}: {}", shown());
    }
    // There is no cover, so one is drawn.
    let pictures = home_screen().pictures;
    assert!(!pictures.is_empty());
    assert!(pictures.values().all(|file| file.starts_with(b"BM")));
}

#[test]
fn without_a_widget_nobody_is_asked_for_it() {
    let world = World::new();
    use_home_screen(HomeScreen::default());
    let mut page = signed_in();
    let asked = world.asked();
    assert!(
        !asked.iter().any(|q| q.contains("top/artists")),
        "{asked:?}"
    );
    assert_eq!(home_screen().content, None);
    // It was put there while the app was in the background.
    with_widget();
    come_back(&mut page);
    assert!(shown().contains("Hafenkran"));
}

#[test]
fn signing_out_leaves_nothing_on_the_home_screen() {
    let _world = World::new();
    with_widget();
    let mut page = signed_in();
    assert!(!shown().is_empty());
    open_settings(&mut page, "Account");
    page.press("Sign out");
    assert_eq!(home_screen().content, None);
    assert!(home_screen().pictures.is_empty());
}

#[test]
fn a_cover_that_arrives_after_signing_out_is_not_shown() {
    let world = World::new();
    with_widget();
    top(
        &world,
        &[with_cover("s1", "Hafenkran", "https://i.example/one")],
    );
    world.answers("PICTURE", Some((200, "jpeg".into())));
    world.slow_covers.set(true);
    let mut page = signed_in();
    assert!(world.asked().iter().any(|q| q.starts_with("PICTURE")));
    assert_eq!(home_screen().content, None);
    open_settings(&mut page, "Account");
    page.press("Sign out");
    page.meanwhile(pretend::let_go);
    assert_eq!(home_screen().content, None);
}

#[test]
fn the_next_start_clears_what_was_left() {
    let _world = World::new();
    use_home_screen(HomeScreen {
        placed: true,
        content: Some("from someone else".into()),
        ..Default::default()
    });
    let _page = start("/");
    assert_eq!(home_screen().content, None);
}

#[test]
fn invented_music_says_that_it_is_invented() {
    let _world = World::new();
    with_widget();
    write(Store::Tab, "sample", "1").unwrap();
    let _page = start("/stats");
    assert!(shown().contains("Sample"), "{}", shown());
    assert!(!shown().contains("4 weeks"));
}

#[test]
fn each_cover_is_loaded_once() {
    let world = World::new();
    with_widget();
    let first = with_cover("s1", "Hafenkran", "https://i.example/one");
    top(
        &world,
        &[
            first.clone(),
            with_cover("s2", "Regenbogen", "https://i.example/one"),
        ],
    );
    world.answers("PICTURE", Some((200, "jpeg".into())));
    let mut page = signed_in();
    let covers = |world: &World| {
        let asked = world.asked().into_iter();
        asked.filter(|q| q.starts_with("PICTURE")).count()
    };
    assert_eq!(covers(&world), 1);
    let pictures = home_screen().pictures;
    assert_eq!(pictures.values().filter(|file| *file == b"jpeg").count(), 1);
    come_back(&mut page);
    assert_eq!(covers(&world), 0);
    assert_eq!(home_screen().pictures, pictures);
}

#[test]
fn a_cover_that_fails_is_drawn_and_asked_for_again() {
    for reply in [
        None,
        Some((404, "gone".into())),
        Some((200, String::new())),
        Some((200, "x".repeat(3_000_000))),
    ] {
        let world = World::new();
        with_widget();
        top(
            &world,
            &[with_cover("s1", "Hafenkran", "https://i.example/one")],
        );
        world.answers("PICTURE", reply);
        let mut page = signed_in();
        assert!(shown().contains("Hafenkran"));
        assert!(
            home_screen()
                .pictures
                .values()
                .all(|file| file.starts_with(b"BM"))
        );
        world.answers("PICTURE", Some((200, "jpeg".into())));
        come_back(&mut page);
        assert!(home_screen().pictures.values().any(|file| file == b"jpeg"));
    }
}

#[test]
fn without_an_answer_the_last_songs_stay() {
    let world = World::new();
    world.refuses("GET /v1/me/top/tracks", 500);
    let mut page = signed_in();
    use_home_screen(HomeScreen {
        placed: true,
        content: Some("from yesterday".into()),
        ..Default::default()
    });
    world.asked();
    come_back(&mut page);
    let asked = world.asked();
    assert!(asked.iter().any(|q| q.contains("top/tracks")), "{asked:?}");
    assert_eq!(shown(), "from yesterday");
}

/// Someone who just started with Spotify has no top songs. An empty card would look broken, so the
/// home screen keeps asking to open the app.
#[test]
fn a_new_listener_gets_no_empty_card() {
    let world = World::new();
    with_widget();
    top(&world, &[]);
    let _page = signed_in();
    assert!(world.asked().iter().any(|q| q.contains("top/artists")));
    assert_eq!(home_screen().content, None);
}

#[test]
fn songs_show_even_if_artists_and_plays_are_missing() {
    let world = World::new();
    with_widget();
    world.refuses("GET /v1/me/top/artists", 500);
    world.refuses("GET /v1/me/player/recently-played", 500);
    let _page = signed_in();
    assert!(shown().contains("Hafenkran"));
    assert!(!shown().contains("Top artists") && !shown().contains("Last played"));
}

#[test]
fn a_new_colour_reaches_the_home_screen() {
    let _world = World::new();
    with_widget();
    let mut page = signed_in();
    let before = shown();
    open_settings(&mut page, "Appearance");
    page.press("Iris");
    let colours = |text: &str| serde_json::from_str::<Value>(text).unwrap()["colors"].clone();
    assert_ne!(colours(&before), colours(&shown()));
}

#[test]
fn a_full_device_only_leaves_the_widget_as_it_is() {
    let _world = World::new();
    with_widget();
    let mut page = signed_in();
    let before = shown();
    assert!(!before.is_empty());
    pretend::refuse_saving(true);
    open_settings(&mut page, "Appearance");
    page.press("Iris");
    assert_eq!(shown(), before);
}

#[test]
fn the_settings_put_it_on_the_home_screen() {
    let _world = World::new();
    use_home_screen(HomeScreen::default());
    let mut page = signed_in();
    open_settings(&mut page, "Appearance");
    page.press("Add to home screen");
    assert!(home_screen().placed);
    assert!(shown().contains("Hafenkran"));
}

/// Someone can take a while to answer Android. The music is there by then.
#[test]
fn the_music_waits_for_the_widget() {
    let _world = World::new();
    use_home_screen(HomeScreen {
        hesitates: true,
        ..Default::default()
    });
    let mut page = signed_in();
    open_settings(&mut page, "Appearance");
    page.press("Add to home screen");
    assert!(!home_screen().placed);
    assert!(shown().contains("Hafenkran"));
}
