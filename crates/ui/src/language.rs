use analytify_core::{Date, Owner, Period, Playlist};
use serde::{Deserialize, Serialize};

/// Both languages stand next to each other in the code: `l.t("Verlauf", "History")`.
/// A text can't be forgotten in one language this way.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Language {
    De,
    En,
}

impl Language {
    /// Picks the language for a code such as `de-AT`.
    pub fn from_code(code: &str) -> Self {
        if code.to_lowercase().starts_with("de") {
            Self::De
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        self.t("de", "en")
    }

    pub fn t(self, de: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::De => de,
            Self::En => en,
        }
    }

    /// Picks the right word for a count and puts the number in front.
    pub fn count(
        self,
        n: usize,
        de: (&'static str, &'static str),
        en: (&'static str, &'static str),
    ) -> String {
        let (one, many) = match self {
            Self::De => de,
            Self::En => en,
        };
        format!("{} {}", self.number(n), if n == 1 { one } else { many })
    }

    pub fn songs(self, n: usize) -> String {
        self.count(n, ("Song", "Songs"), ("song", "songs"))
    }

    /// Places in a ranking.
    pub fn places(self, n: usize) -> String {
        self.count(n, ("Platz", "Plätze"), ("place", "places"))
    }

    pub fn quoted(self, text: &str) -> String {
        match self {
            Self::De => format!("„{text}“"),
            Self::En => format!("“{text}”"),
        }
    }

    pub fn number(self, n: usize) -> String {
        let digits = n.to_string();
        let mut out = String::new();
        for (i, digit) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push_str(self.t(".", ","));
            }
            out.push(digit);
        }
        out
    }

    pub fn month(self, month: u32) -> &'static str {
        const DE: [&str; 12] = [
            "Jänner",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ];
        const EN: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let i = (month as usize - 1).min(11);
        self.t(DE[i], EN[i])
    }

    pub fn weekday(self, weekday: u32) -> &'static str {
        const DE: [&str; 7] = [
            "Montag",
            "Dienstag",
            "Mittwoch",
            "Donnerstag",
            "Freitag",
            "Samstag",
            "Sonntag",
        ];
        const EN: [&str; 7] = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ];
        let i = (weekday as usize).min(6);
        self.t(DE[i], EN[i])
    }

    /// `14. Mai` or `14 May`.
    pub fn day(self, date: Date) -> String {
        let dot = self.t(".", "");
        format!("{}{dot} {}", date.day(), self.month(date.month()))
    }

    /// `14. Mai 2026` or `14 May 2026`.
    pub fn full_day(self, date: Date) -> String {
        format!("{} {}", self.day(date), date.year())
    }

    pub fn weekday_and_day(self, date: Date) -> String {
        format!("{}, {}", self.weekday(date.weekday()), self.day(date))
    }

    pub fn period(self, period: Period) -> &'static str {
        match period {
            Period::FourWeeks => self.t("4 Wochen", "4 weeks"),
            Period::SixMonths => self.t("6 Monate", "6 months"),
            Period::OneYear => self.t("1 Jahr", "1 year"),
        }
    }

    /// The favourites have a fixed name in each language, whatever the source calls them.
    pub fn playlist(self, playlist: &Playlist) -> String {
        if playlist.favourites {
            self.t("Lieblingssongs", "Favourite tracks").to_string()
        } else {
            playlist.name.clone()
        }
    }

    pub fn owner(self, owner: &Owner) -> String {
        match owner {
            Owner::Me => self.t("Von dir", "By you").to_string(),
            Owner::Other(name) => format!("{} {name}", self.t("Von", "By")),
            Owner::SharedBy(name) => format!("{} {name}", self.t("Geteilt von", "Shared by")),
        }
    }

    /// `3:07` for a song, `14 Std. 5 Min.` for a playlist.
    pub fn duration(self, seconds: u32) -> String {
        if seconds < 3600 {
            return format!("{}:{:02}", seconds / 60, seconds % 60);
        }
        let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
        match self {
            Self::De => format!("{hours} Std. {minutes} Min."),
            Self::En => format!("{hours} h {minutes} min"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_follow_the_language() {
        let date = Date::new(2026, 5, 14);
        assert_eq!(Language::De.weekday_and_day(date), "Donnerstag, 14. Mai");
        assert_eq!(Language::En.full_day(date), "14 May 2026");
        assert_eq!(Language::De.number(5_200), "5.200");
        assert_eq!(Language::En.number(1_234_567), "1,234,567");
        assert_eq!(Language::En.number(999), "999");
        assert_eq!(Language::De.songs(1), "1 Song");
        assert_eq!(Language::En.duration(187), "3:07");
    }

    #[test]
    fn quotes_and_places_follow_the_language() {
        assert_eq!(Language::De.quoted("Nacht"), "„Nacht“");
        assert_eq!(Language::En.quoted("Night"), "“Night”");
        assert_eq!(Language::De.places(1), "1 Platz");
        assert_eq!(Language::De.places(2), "2 Plätze");
        assert_eq!(Language::En.places(1), "1 place");
        assert_eq!(Language::En.places(12), "12 places");
    }

    #[test]
    fn only_german_devices_start_in_german() {
        assert_eq!(Language::from_code("de-AT"), Language::De);
        assert_eq!(Language::from_code("fr"), Language::En);
        assert_eq!(Language::from_code(""), Language::En);
    }
}
