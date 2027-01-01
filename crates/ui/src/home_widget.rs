//! What someone wants to see on the widget of the home screen.

use crate::Language;
use analytify_core::Period;
use serde::{Deserialize, Serialize};

/// A list that the widget can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetList {
    Songs,
    Artists,
    Genres,
    Plays,
}

impl WidgetList {
    pub const ALL: [Self; 4] = [Self::Songs, Self::Artists, Self::Genres, Self::Plays];

    pub fn name(self, l: Language) -> &'static str {
        match self {
            Self::Songs => l.t("Top-Songs", "Top songs"),
            Self::Artists => l.t("Top-Artists", "Top artists"),
            Self::Genres => l.t("Top-Genres", "Top genres"),
            Self::Plays => l.t("Zuletzt gehört", "Last played"),
        }
    }
}

/// Core uses no library, so its names for saving stand here.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Period")]
enum SavedPeriod {
    FourWeeks,
    SixMonths,
    OneYear,
}

/// The names are saved, so never rename one.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeWidget {
    songs: bool,
    artists: bool,
    genres: bool,
    plays: bool,
    /// The period it starts with.
    #[serde(with = "SavedPeriod")]
    pub period: Period,
}

impl Default for HomeWidget {
    fn default() -> Self {
        Self {
            songs: true,
            artists: true,
            genres: true,
            plays: true,
            period: Period::FourWeeks,
        }
    }
}

impl HomeWidget {
    pub fn shows(&self, list: WidgetList) -> bool {
        match list {
            WidgetList::Songs => self.songs || !(self.artists || self.genres || self.plays),
            WidgetList::Artists => self.artists,
            WidgetList::Genres => self.genres,
            WidgetList::Plays => self.plays,
        }
    }

    /// The lists in their order. There is always one.
    pub fn lists(&self) -> Vec<WidgetList> {
        let all = WidgetList::ALL.into_iter();
        all.filter(|list| self.shows(*list)).collect()
    }

    pub fn show(&mut self, list: WidgetList, on: bool) {
        match list {
            WidgetList::Songs => self.songs = on,
            WidgetList::Artists => self.artists = on,
            WidgetList::Genres => self.genres = on,
            WidgetList::Plays => self.plays = on,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Palette, Preferences};

    #[test]
    fn a_choice_comes_back_unchanged() {
        for period in Period::ALL {
            let mut prefs = Preferences::default();
            prefs.widget.show(WidgetList::Artists, false);
            prefs.widget.period = period;
            assert_eq!(Preferences::parse(&prefs.to_text()), prefs);
            let rest = [WidgetList::Songs, WidgetList::Genres, WidgetList::Plays];
            assert_eq!(prefs.widget.lists(), rest);
        }
    }

    #[test]
    fn whoever_never_chose_sees_everything() {
        let prefs = Preferences::parse(r#"{"palette":"Iris"}"#);
        assert_eq!(prefs.widget.lists(), WidgetList::ALL);
        assert_eq!(prefs.widget.period, Period::FourWeeks);
    }

    #[test]
    fn an_unknown_choice_does_not_lose_the_rest() {
        for odd in [r#"{"period":"Ever"}"#, r#"{"songs":3}"#, "[]", "null"] {
            let prefs = Preferences::parse(&format!(r#"{{"palette":"Iris","widget":{odd}}}"#));
            assert_eq!(prefs.palette, Palette::Iris, "{odd}");
            assert_eq!(prefs.widget, HomeWidget::default(), "{odd}");
        }
    }

    #[test]
    fn songs_only_step_in_for_nothing_at_all() {
        for kept in WidgetList::ALL {
            let mut choice = HomeWidget::default();
            for list in WidgetList::ALL {
                choice.show(list, list == kept);
            }
            assert_eq!(choice.lists(), [kept]);
        }
    }

    #[test]
    fn every_list_has_a_name() {
        let names = WidgetList::ALL.map(|list| list.name(Language::En));
        let wanted = ["Top songs", "Top artists", "Top genres", "Last played"];
        assert_eq!(names, wanted);
        assert_eq!(WidgetList::Plays.name(Language::De), "Zuletzt gehört");
    }

    #[test]
    fn one_list_always_stays() {
        let mut choice = HomeWidget::default();
        for list in WidgetList::ALL {
            choice.show(list, false);
        }
        assert_eq!(choice.lists(), [WidgetList::Songs]);
        choice.show(WidgetList::Plays, true);
        assert_eq!(choice.lists(), [WidgetList::Plays]);
        choice.show(WidgetList::Songs, true);
        assert_eq!(choice.lists(), [WidgetList::Songs, WidgetList::Plays]);
    }
}
