use crate::{Artist, Date, Track};
use std::{collections::HashMap, rc::Rc};

/// How far back a ranking looks. This is independent of the day it was saved.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Period {
    #[default]
    FourWeeks,
    SixMonths,
    OneYear,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::FourWeeks, Self::SixMonths, Self::OneYear];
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

/// A complete list as it was on one day. The first entry is number one.
#[derive(Clone, PartialEq, Debug)]
pub struct Ranking<T> {
    pub period: Period,
    pub date: Date,
    pub entries: Vec<Rc<T>>,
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
    Up { from: usize, by: usize },
    Down { from: usize, by: usize },
    Same,
    New,
}

/// Compares every entry of `now` with an earlier list.
pub fn movements<T: Ranked>(now: &Ranking<T>, earlier: &Ranking<T>) -> Vec<Movement> {
    let before: HashMap<_, _> = earlier
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.key(), i + 1))
        .collect();
    now.entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let rank = i + 1;
            match before.get(entry.key()) {
                None => Movement::New,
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
        .collect()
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
            date: Date::new(2026, 5, 14),
            entries: keys.iter().map(|k| Rc::new(Item(k))).collect(),
        }
    }
    fn up(by: usize) -> Movement {
        Movement::Up { from: by + 1, by }
    }

    #[test]
    fn smaller_rank_is_an_improvement() {
        let result = movements(&list(&["c", "b", "d", "a"]), &list(&["a", "b", "c"]));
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
    fn flames_go_to_the_three_biggest_climbs_and_ties() {
        let moves = [up(12), up(30), up(9), up(12), up(20), Movement::New];
        assert_eq!(climbers(&moves), [true, true, false, true, true, false]);
        assert_eq!(climbers(&[up(9), up(10)]), [false, true]);
        assert_eq!(climbers(&[]), Vec::<bool>::new());
    }
}
