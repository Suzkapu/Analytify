use analytify_core::Date;
use std::collections::HashMap;

/// Days between the start of a round and its last scoring day, the fourth Friday after it.
const ROUND_LIFE: i32 = 28;

/// The daily four-week top songs of one member: song ID to rank, and how long the list was.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct DayList {
    pub size: usize,
    pub ranks: HashMap<String, usize>,
}

impl DayList {
    pub fn new<'a>(songs: impl IntoIterator<Item = &'a str>) -> Self {
        let mut ranks = HashMap::new();
        let mut size = 0;
        for id in songs {
            size += 1;
            ranks.entry(id.to_owned()).or_insert(size);
        }
        Self { size, ranks }
    }
}

/// The Friday on which the round of this day began.
pub fn round_start(day: Date) -> Date {
    // Monday is 0, so Friday is 4.
    day.plus(-((day.weekday() as i32 + 3) % 7))
}

/// All picks of a round finish together, no matter on which day they were made.
pub fn last_scoring_day(round: Date) -> Date {
    round.plus(ROUND_LIFE)
}

/// Why a song can't be picked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejection {
    /// Someone has it in their top 20.
    TooHigh { rank: usize },
    /// Not enough lists are missing the song.
    TooKnown { missing_from: usize, needed: usize },
    /// Nobody else has a ranking, so nothing says whether they know the song.
    Unproven { without_ranking: usize },
}

/// Checks a song against the lists the others had when the round began.
///
/// The song has to be missing from more than half of them and must not be in anyone's top 20.
/// Whoever has no list gives no points and does not count here either.
pub fn check(song: &str, others: &[Option<&DayList>]) -> Result<(), Rejection> {
    let lists: Vec<_> = others.iter().flatten().collect();
    if lists.is_empty() && !others.is_empty() {
        return Err(Rejection::Unproven {
            without_ranking: others.len(),
        });
    }
    let needed = lists.len() / 2 + 1;
    let mut missing_from = 0;
    for list in lists {
        match list.ranks.get(song) {
            None => missing_from += 1,
            Some(&rank) if rank <= 20 => return Err(Rejection::TooHigh { rank }),
            Some(_) => {}
        }
    }
    if missing_from >= needed {
        Ok(())
    } else {
        Err(Rejection::TooKnown {
            missing_from,
            needed,
        })
    }
}

/// First place in a list of 50 is worth 50 points, the last place 1.
pub fn points(size: usize, rank: usize) -> usize {
    (size + 1).saturating_sub(rank)
}

/// One entry in someone's list that earned points.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Point {
    pub date: Date,
    pub member: usize,
    pub size: usize,
    pub rank: usize,
    pub points: usize,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Score {
    pub entries: Vec<Point>,
    /// Days on which a member's ranking is missing. That is not the same as zero points.
    pub missing: Vec<(Date, usize)>,
}

impl Score {
    pub fn total(&self) -> usize {
        self.entries.iter().map(|e| e.points).sum()
    }
}

/// Counts from the day after the pick until the round ends or `today`, whichever comes first.
/// The own list is never looked at.
pub fn score<'a>(
    song: &str,
    picked: Date,
    owner: usize,
    members: usize,
    today: Date,
    list: impl Fn(usize, Date) -> Option<&'a DayList>,
) -> Score {
    let last = last_scoring_day(round_start(picked)).min(today);
    let mut result = Score::default();
    let mut date = picked.plus(1);
    while date <= last {
        for member in (0..members).filter(|&m| m != owner) {
            match list(member, date) {
                None => result.missing.push((date, member)),
                Some(list) => {
                    if let Some(&rank) = list.ranks.get(song) {
                        result.entries.push(Point {
                            date,
                            member,
                            size: list.size,
                            rank,
                            points: points(list.size, rank),
                        });
                    }
                }
            }
        }
        date = date.plus(1);
    }
    result
}

/// Places for totals sorted from high to low. Equal totals share a place: 1, 2, 2, 4.
pub fn places(totals: &[usize]) -> Vec<usize> {
    let first_with = |total| totals.iter().position(|t| *t == total).unwrap_or(0) + 1;
    totals.iter().map(|&total| first_with(total)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list where `song` has the given rank.
    fn list(song: &str, rank: usize, size: usize) -> DayList {
        let ids: Vec<_> = (1..=size)
            .map(|i| {
                if i == rank {
                    song.into()
                } else {
                    format!("other-{i}")
                }
            })
            .collect();
        DayList::new(ids.iter().map(String::as_str))
    }

    #[test]
    fn rounds_start_on_friday() {
        let friday = Date::new(2026, 5, 8);
        assert_eq!(round_start(friday), friday);
        assert_eq!(round_start(Date::new(2026, 5, 14)), friday);
        assert_eq!(round_start(Date::new(2026, 5, 15)), Date::new(2026, 5, 15));
        assert_eq!(last_scoring_day(friday), Date::new(2026, 6, 5));
    }

    #[test]
    fn eligibility_follows_the_examples() {
        let without = list("other", 1, 50);
        let twelfth = list("song", 12, 50);
        let fortieth = list("song", 40, 50);
        let (no, high, low) = (Some(&without), Some(&twelfth), Some(&fortieth));
        assert_eq!(check("song", &[no, no, no, low]), Ok(()));
        assert_eq!(
            check("song", &[no, no, no, high]),
            Err(Rejection::TooHigh { rank: 12 })
        );
        assert_eq!(
            check("song", &[no, no, low, low]),
            Err(Rejection::TooKnown {
                missing_from: 2,
                needed: 3
            })
        );
    }

    #[test]
    fn someone_without_a_list_does_not_count_when_a_song_is_checked() {
        let without = list("other", 1, 50);
        let fortieth = list("song", 40, 50);
        let (no, low) = (Some(&without), Some(&fortieth));
        assert_eq!(check("song", &[no, no, None, low]), Ok(()));
        assert_eq!(check("song", &[no, None, None, None]), Ok(()));
        assert_eq!(
            check("song", &[no, None, None, low]),
            Err(Rejection::TooKnown {
                missing_from: 1,
                needed: 2
            })
        );
        // Without a single list nobody can say anything about the song.
        assert_eq!(
            check("song", &[None, None]),
            Err(Rejection::Unproven { without_ranking: 2 })
        );
    }

    #[test]
    fn points_follow_the_table() {
        assert_eq!(points(100, 35), 66);
        assert_eq!(points(50, 1), 50);
        assert_eq!(points(50, 50), 1);
    }

    #[test]
    fn scoring_starts_the_day_after_and_ignores_the_own_list() {
        let list = list("song", 50, 50);
        let lists = |member: usize, _: Date| (member != 2).then_some(&list);
        let thursday = Date::new(2026, 5, 14);
        let result = score("song", thursday, 0, 3, thursday.plus(1), lists);
        assert_eq!(result.total(), 1);
        assert_eq!(result.entries[0].member, 1);
        assert_eq!(result.missing, [(thursday.plus(1), 2)]);
        assert_eq!(
            score("song", thursday, 0, 3, thursday, lists),
            Score::default()
        );
        // From 15 May until 5 June inclusive.
        let whole = score("song", thursday, 0, 2, thursday.plus(90), lists);
        assert_eq!(whole.entries.len(), 22);
    }

    #[test]
    fn equal_totals_share_a_place() {
        assert_eq!(places(&[90, 70, 70, 12]), [1, 2, 2, 4]);
    }
}
