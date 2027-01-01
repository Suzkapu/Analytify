//! The way to the widget. It only exists on a device that has a home screen for it.

mod around;

use analytify_platform::pretend::{HomeScreen, home_screen, use_home_screen};
use analytify_stage::{Page, Shelf, Stage};
use around::settings;

const ADD: &str = "Add to home screen";

fn appearance() -> Page {
    Stage::new(|| settings("appearance", ""), &Shelf::default()).open()
}

#[test]
fn a_computer_offers_no_widget() {
    assert!(!appearance().text().contains("Widget"));
}

#[test]
fn a_press_puts_it_on_the_home_screen() {
    use_home_screen(HomeScreen::default());
    let mut page = appearance();
    assert!(page.text().contains("Widget"));
    page.press(ADD);
    assert!(home_screen().placed);
    assert_eq!(page.message(), "");
}

#[test]
fn a_home_screen_that_refuses_gets_an_explanation() {
    use_home_screen(HomeScreen {
        refuses: true,
        ..Default::default()
    });
    let mut page = appearance();
    page.press(ADD);
    assert!(!home_screen().placed);
    assert!(
        page.message().contains("Hold a free spot"),
        "{}",
        page.message()
    );
}

#[test]
fn it_speaks_german() {
    use_home_screen(HomeScreen::default());
    let page = Stage::new(|| settings("appearance", ""), &Shelf::default())
        .german()
        .open();
    assert!(page.can_press("Zum Startbildschirm hinzufügen"));
}
