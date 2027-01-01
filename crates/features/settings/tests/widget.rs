//! The way to the widget. It only exists on a device that has a home screen for it.

mod around;

use analytify_core::{Capabilities, Period};
use analytify_platform::pretend::{HomeScreen, home_screen, use_home_screen};
use analytify_stage::{Page, Shelf, Stage, everything};
use analytify_ui::{Language, WidgetList};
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

#[test]
fn each_list_can_be_left_out() {
    use_home_screen(HomeScreen::default());
    for list in WidgetList::ALL {
        let mut page = appearance();
        let name = list.name(Language::En);
        assert!(page.prefs().widget.shows(list));
        page.press(name);
        assert!(!page.prefs().widget.shows(list), "{name}");
        assert_eq!(page.prefs().widget.lists().len(), 3);
        page.press(name);
        assert!(page.prefs().widget.shows(list), "{name}");
    }
}

/// A widget that shows nothing would look broken.
#[test]
fn the_last_list_stays() {
    use_home_screen(HomeScreen::default());
    for kept in WidgetList::ALL {
        let mut page = appearance();
        for list in WidgetList::ALL {
            if list != kept {
                page.press(list.name(Language::En));
            }
        }
        assert_eq!(page.prefs().widget.lists(), [kept]);
        assert!(!page.can_press(kept.name(Language::En)));
        assert!(page.text().contains("One list always stays"));
        let other = WidgetList::ALL.into_iter().find(|list| *list != kept);
        page.press(other.unwrap().name(Language::En));
        assert!(page.can_press(kept.name(Language::En)));
        assert!(!page.text().contains("One list always stays"));
    }
}

#[test]
fn it_starts_with_the_chosen_period() {
    use_home_screen(HomeScreen::default());
    let mut page = appearance();
    assert_eq!(page.prefs().widget.period, Period::FourWeeks);
    page.press("1 year");
    assert_eq!(page.prefs().widget.period, Period::OneYear);
}

/// Only plays have no period, so there is nothing to choose.
#[test]
fn without_a_ranking_there_is_no_period() {
    use_home_screen(HomeScreen::default());
    let mut page = appearance();
    for list in [WidgetList::Songs, WidgetList::Artists, WidgetList::Genres] {
        assert!(page.can_press("1 year"));
        page.press(list.name(Language::En));
    }
    assert!(!page.can_press("1 year"));
}

/// A source that may not show genres has no switch for them, and they do not count as a list.
#[test]
fn genres_are_only_offered_where_they_may_be_shown() {
    use_home_screen(HomeScreen::default());
    let can = Capabilities {
        genres: false,
        ..everything()
    };
    let shelf = Shelf::default().that_can(can);
    let mut page = Stage::new(|| settings("appearance", ""), &shelf).open();
    assert!(!page.can_press("Top genres"));
    page.press("Top artists");
    page.press("Last played");
    assert!(!page.can_press("Top songs"));
}
