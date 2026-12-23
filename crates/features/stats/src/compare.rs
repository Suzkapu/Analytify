use analytify_core::Date;
use analytify_ui::CompareStart;

/// The day Stats should compare with when it opens.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suggestion {
    Off,
    /// There is no earlier ranking at all.
    Nothing,
    Day(Date),
    /// The wanted day was not saved. The nearest earlier one needs to be confirmed.
    Missing {
        wanted: Date,
        nearest: Option<Date>,
    },
}

/// Finds the earlier day for `current` among the saved days, which are sorted oldest first.
pub fn suggest(start: CompareStart, current: Date, saved: &[Date]) -> Suggestion {
    let previous = nearest_before(saved, current);
    let wanted = match start {
        CompareStart::Off => return Suggestion::Off,
        CompareStart::Previous => {
            return previous.map_or(Suggestion::Nothing, Suggestion::Day);
        }
        CompareStart::WeekEarlier => current.plus(-7),
        CompareStart::MonthEarlier => current.plus_months(-1),
    };
    if previous.is_none() {
        Suggestion::Nothing
    } else if saved.contains(&wanted) {
        Suggestion::Day(wanted)
    } else {
        Suggestion::Missing {
            wanted,
            nearest: nearest_before(saved, wanted),
        }
    }
}

/// The last saved day before `date`.
pub fn nearest_before(saved: &[Date], date: Date) -> Option<Date> {
    saved.iter().rev().find(|d| **d < date).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn may(day: u32) -> Date {
        Date::new(2026, 5, day)
    }

    #[test]
    fn previous_is_the_last_saved_day_before() {
        let saved = [may(7), may(12), may(14)];
        let at = |d| suggest(CompareStart::Previous, d, &saved);
        assert_eq!(at(may(14)), Suggestion::Day(may(12)));
        assert_eq!(at(may(7)), Suggestion::Nothing);
    }

    #[test]
    fn a_missing_day_is_never_replaced_silently() {
        let saved = [may(3), may(12), may(14)];
        assert_eq!(
            suggest(CompareStart::WeekEarlier, may(14), &saved),
            Suggestion::Missing {
                wanted: may(7),
                nearest: Some(may(3)),
            }
        );
        assert_eq!(
            suggest(CompareStart::WeekEarlier, may(19), &saved),
            Suggestion::Day(may(12))
        );
    }

    #[test]
    fn a_month_earlier_ends_on_the_last_day_of_a_short_month() {
        let saved = [Date::new(2026, 2, 28), Date::new(2026, 3, 31)];
        assert_eq!(
            suggest(CompareStart::MonthEarlier, saved[1], &saved),
            Suggestion::Day(saved[0])
        );
    }
}
