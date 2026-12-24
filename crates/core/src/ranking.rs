use crate::{Artist, Date, Moment, SourceId, Track};
use std::{collections::HashMap, rc::Rc};

/// How far back a ranking looks. This is independent of the day it was saved.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Period {
    #[default]
    FourWeeks,
    SixMonths,
    OneYear,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::FourWeeks, Self::SixMonths, Self::OneYear];

    /// The first day that belongs to a period ending with this day.
    pub fn first_day(self, last: Date) -> Date {
        match self {
            Self::FourWeeks => last.plus(-27),
            Self::SixMonths => last.plus(1).plus_months(-6),
            Self::OneYear => last.plus(1).plus_months(-12),
        }
    }
}

/// Something that can have a place in a ranking.
pub trait Ranked {
    fn key(&self) -> &str;
}
impl Ranked for Track {
    fn key(&self) -> &str {
        &self.id
    }
}
impl Ranked for Artist {
    fn key(&self) -> &str {
        &self.id
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Completeness {
    Complete,
    Partial,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Basis {
    Reported,
    Calculated,
}

/// One capture. The first entry is number one.
#[derive(Clone, PartialEq, Debug)]
pub struct Ranking<T> {
    pub period: Period,
    pub captured: Moment,
    pub source: SourceId,
    pub completeness: Completeness,
    pub basis: Basis,
    pub entries: Vec<Rc<T>>,
}

impl<T> Ranking<T> {
    /// The places in both lists mean the same.
    pub fn comparable(&self, other: &Self) -> bool {
        self.source == other.source && self.period == other.period && self.basis == other.basis
    }

    /// Whether an item that is not in the list really had no place in it.
    pub fn proves_absence(&self) -> bool {
        self.completeness == Completeness::Complete
    }
}

impl<T: Ranked> Ranking<T> {
    pub fn rank_of(&self, key: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.key() == key)
            .map(|i| i + 1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Movement {
    Up {
        from: usize,
        by: usize,
    },
    Down {
        from: usize,
        by: usize,
    },
    Same,
    New,
    /// Not in the earlier list, but that list may have been cut short.
    Unknown,
}

/// Compares every entry of `now` with an earlier list.
pub fn movements<T: Ranked>(now: &Ranking<T>, earlier: &Ranking<T>) -> Option<Vec<Movement>> {
    if !now.comparable(earlier) {
        return None;
    }
    let before: HashMap<_, _> = earlier
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.key(), i + 1))
        .collect();
    Some(
        now.entries
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let rank = i + 1;
                match before.get(entry.key()) {
                    None if earlier.proves_absence() => Movement::New,
                    None => Movement::Unknown,
                    Some(&from) if from > rank => Movement::Up {
                        from,
                        by: from - rank,
                    },
                    Some(&from) if from < rank => Movement::Down {
                        from,
                        by: rank - from,
                    },
                    Some(_) => Movement::Same,
                }
            })
            .collect(),
    )
}

/// Marks the entries that earn a flame: at least ten places up and among the three biggest climbs.
/// Everyone who ties with the third place gets one too.
pub fn climbers(movements: &[Movement]) -> Vec<bool> {
    let climb = |m: &Movement| match m {
        Movement::Up { by, .. } if *by >= 10 => Some(*by),
        _ => None,
    };
    let mut climbs: Vec<_> = movements.iter().filter_map(climb).collect();
    climbs.sort_unstable_by(|a, b| b.cmp(a));
    let limit = climbs.get(2).or(climbs.last()).copied();
    movements
        .iter()
        .map(|m| climb(m).is_some_and(|by| Some(by) >= limit))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Item(&'static str);
    impl Ranked for Item {
        fn key(&self) -> &str {
            self.0
        }
    }
    fn list(keys: &[&'static str]) -> Ranking<Item> {
        Ranking {
            period: Period::FourWeeks,
            captured: Moment::new(crate::Date::new(2026, 5, 14), 12, 0),
            source: SourceId::Sample,
            completeness: Completeness::Complete,
            basis: Basis::Reported,
            entries: keys.iter().map(|k| Rc::new(Item(k))).collect(),
        }
    }
    fn up(by: usize) -> Movement {
        Movement::Up { from: by + 1, by }
    }

    #[test]
    fn smaller_rank_is_an_improvement() {
        let result = movements(&list(&["c", "b", "d", "a"]), &list(&["a", "b", "c"])).unwrap();
        assert_eq!(
            result,
            [
                Movement::Up { from: 3, by: 2 },
                Movement::Same,
                Movement::New,
                Movement::Down { from: 1, by: 3 },
            ]
        );
    }

    #[test]
    fn comparisons_require_the_same_source_period_and_basis() {
        let now = list(&["a"]);
        let mut earlier = list(&["b"]);
        earlier.basis = Basis::Calculated;
        assert!(movements(&now, &earlier).is_none());
        earlier.basis = Basis::Reported;
        earlier.source = SourceId::Spotify;
        assert!(movements(&now, &earlier).is_none());
        earlier.source = SourceId::Sample;
        earlier.period = Period::OneYear;
        assert!(movements(&now, &earlier).is_none());
        earlier.period = now.period;
        assert!(movements(&now, &earlier).is_some());
    }

    #[test]
    fn only_a_complete_earlier_list_proves_that_something_is_new() {
        let now = list(&["b", "x"]);
        let mut earlier = list(&["a", "b"]);
        let up = Movement::Up { from: 2, by: 1 };
        assert_eq!(movements(&now, &earlier).unwrap(), [up, Movement::New]);
        for state in [Completeness::Partial, Completeness::Unknown] {
            earlier.completeness = state;
            assert_eq!(movements(&now, &earlier).unwrap(), [up, Movement::Unknown]);
        }
    }

    #[test]
    fn flames_go_to_the_three_biggest_climbs_and_ties() {
        let moves = [up(12), up(30), up(9), up(12), up(20), Movement::New];
        assert_eq!(climbers(&moves), [true, true, false, true, true, false]);
        assert_eq!(climbers(&[up(9), up(10)]), [false, true]);
        assert_eq!(climbers(&[]), Vec::<bool>::new());
    }
}
