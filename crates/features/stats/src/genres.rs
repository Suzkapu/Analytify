use analytify_core::{Artist, Ranked, Ranking};
use std::{cmp::Reverse, collections::BTreeMap, rc::Rc};

/// Share of one genre among the top artists. `name: None` collects artists without any genre.
#[derive(Clone, PartialEq, Debug)]
pub struct GenreShare {
    pub name: Option<String>,
    /// Exact share between 0 and 1. Used for sorting and bars.
    pub exact: f64,
    /// Rounded for display. All genres of a day add up to 100.
    pub percent: u32,
    pub artists: Vec<Rc<Artist>>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum GenreShares {
    Complete(Vec<GenreShare>),
    Empty,
    /// The source did not answer for some artists, so no total can be given.
    Incomplete {
        missing: usize,
    },
}

/// Counts every artist once and splits that one unit equally across their genres.
pub fn genre_shares(ranking: &Ranking<Artist>) -> GenreShares {
    let mut artists: BTreeMap<&str, &Rc<Artist>> = BTreeMap::new();
    for artist in &ranking.entries {
        artists.entry(artist.key()).or_insert(artist);
    }
    let missing = artists.values().filter(|a| a.genres.is_none()).count();
    if missing > 0 {
        return GenreShares::Incomplete { missing };
    }
    if artists.is_empty() {
        return GenreShares::Empty;
    }

    let mut units: BTreeMap<Option<&str>, (f64, Vec<Rc<Artist>>)> = BTreeMap::new();
    for artist in ranking.entries.iter().filter(|a| {
        // Keep the order of the ranking, but skip repeated entries.
        artists
            .get(a.key())
            .is_some_and(|first| Rc::ptr_eq(first, a))
    }) {
        let mut genres: Vec<_> = artist.genres.iter().flatten().map(String::as_str).collect();
        genres.sort_unstable();
        genres.dedup();
        if genres.is_empty() {
            let entry = units.entry(None).or_default();
            entry.0 += 1.0;
            entry.1.push(artist.clone());
        }
        for genre in &genres {
            let entry = units.entry(Some(genre)).or_default();
            entry.0 += 1.0 / genres.len() as f64;
            entry.1.push(artist.clone());
        }
    }

    let total = artists.len() as f64;
    let mut shares: Vec<_> = units
        .into_iter()
        .map(|(name, (units, artists))| {
            let exact = units / total;
            GenreShare {
                name: name.map(str::to_owned),
                exact,
                percent: (exact * 100.0).floor() as u32,
                artists,
            }
        })
        .collect();
    round_to_hundred(&mut shares);
    shares.sort_by(|a, b| b.exact.total_cmp(&a.exact).then(a.name.cmp(&b.name)));
    GenreShares::Complete(shares)
}

/// The shares of an earlier day, or `None` if they can't be compared with `now`.
pub fn earlier_shares(now: &Ranking<Artist>, before: &Ranking<Artist>) -> Option<Vec<GenreShare>> {
    if !now.comparable(before) {
        return None;
    }
    match genre_shares(before) {
        GenreShares::Complete(shares) => Some(shares),
        GenreShares::Empty => Some(Vec::new()),
        GenreShares::Incomplete { .. } => None,
    }
}

/// Gives the points lost by rounding down to the largest remainders.
fn round_to_hundred(shares: &mut [GenreShare]) {
    let rest = |s: &GenreShare| s.exact * 100.0 - f64::from(s.percent);
    let missing = 100_u32.saturating_sub(shares.iter().map(|s| s.percent).sum());
    let mut order: Vec<_> = (0..shares.len()).collect();
    // Rounded, so that floating point noise never decides between equal shares.
    order.sort_by_key(|&index| {
        let share = &shares[index];
        (Reverse((rest(share) * 1e6).round() as i64), &share.name)
    });
    let order: Vec<_> = order.into_iter().take(missing as usize).collect();
    for index in order {
        shares[index].percent += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{Art, Date, Period};

    fn ranking(artists: &[(&str, Option<&[&str]>)]) -> Ranking<Artist> {
        let artist = |(id, genres): &(&str, Option<&[&str]>)| Artist {
            id: id.to_string(),
            name: id.to_string(),
            genres: genres.map(|g| g.iter().map(|s| s.to_string()).collect()),
            art: Art::default(),
            url: None,
        };
        Ranking {
            period: Period::FourWeeks,
            captured: analytify_core::Moment::new(Date::new(2026, 5, 14), 12, 0),
            source: analytify_core::SourceId::Sample,
            completeness: analytify_core::Completeness::Complete,
            basis: analytify_core::Basis::Reported,
            entries: artists.iter().map(|a| Rc::new(artist(a))).collect(),
        }
    }
    fn percents(shares: GenreShares) -> Vec<(String, u32)> {
        let GenreShares::Complete(shares) = shares else {
            panic!("expected a complete result, got {shares:?}");
        };
        shares
            .into_iter()
            .map(|s| (s.name.unwrap_or("?".into()), s.percent))
            .collect()
    }

    #[test]
    fn the_largest_remainder_wins_even_if_all_are_below_one_half() {
        let of = |genre: &'static [&'static str], ids: &[&'static str]| -> Vec<_> {
            ids.iter().map(|&id| (id, Some(genre))).collect()
        };
        let artists = [
            of(&["Techno"], &["1", "2", "3", "4"]),
            of(&["Pop"], &["5", "6", "7"]),
            of(&["Jazz"], &["8", "9"]),
        ]
        .concat();
        // 44.4, 33.3 and 22.2 percent. The name must not decide here.
        assert_eq!(
            percents(genre_shares(&ranking(&artists))),
            [
                ("Techno".into(), 45),
                ("Pop".into(), 33),
                ("Jazz".into(), 22)
            ]
        );
    }

    #[test]
    fn equal_shares_get_their_missing_point_by_name() {
        // Six sixths add up to a little less than one. That must not decide anything.
        let six = ["a", "b", "c", "d", "e", "f"];
        let mut artists: Vec<(String, &[&str])> = vec![("whole".into(), &["z"])];
        artists.extend((0..6).map(|n| (n.to_string(), &six[..])));
        let artists = artists
            .iter()
            .map(|(id, genres)| (id.as_str(), Some(*genres)));
        let mut shares = percents(genre_shares(&ranking(&artists.collect::<Vec<_>>())));
        shares.sort();
        let points: Vec<_> = shares.iter().map(|(_, percent)| *percent).collect();
        assert_eq!(points, [15, 15, 14, 14, 14, 14, 14], "{shares:?}");
    }

    #[test]
    fn follows_the_documented_example() {
        let result = genre_shares(&ranking(&[
            ("a", Some(&["Pop", "Rock"])),
            ("b", Some(&["Pop"])),
            ("c", Some(&[])),
        ]));
        assert_eq!(
            percents(result),
            [("Pop".into(), 50), ("?".into(), 33), ("Rock".into(), 17)]
        );
    }

    #[test]
    fn a_missing_answer_is_not_the_same_as_no_genre() {
        let result = genre_shares(&ranking(&[("a", Some(&["Pop"])), ("b", None)]));
        assert_eq!(result, GenreShares::Incomplete { missing: 1 });
        assert_eq!(genre_shares(&ranking(&[])), GenreShares::Empty);
    }

    /// Otherwise every genre would look new next to a day that was saved without genres.
    #[test]
    fn an_earlier_day_without_all_genres_is_not_compared() {
        let now = ranking(&[("a", Some(&["Pop"]))]);
        assert_eq!(earlier_shares(&now, &ranking(&[("a", None)])), None);
        assert_eq!(earlier_shares(&now, &ranking(&[])), Some(vec![]));
        let before = earlier_shares(&now, &ranking(&[("b", Some(&["Jazz"]))])).unwrap();
        assert_eq!(before[0].name.as_deref(), Some("Jazz"));
        let mut other = ranking(&[("a", Some(&["Pop"]))]);
        other.period = Period::OneYear;
        assert_eq!(earlier_shares(&now, &other), None);
    }

    #[test]
    fn always_adds_up_to_one_hundred() {
        let genres = ["a", "b", "c", "d", "e", "f", "g"];
        for count in 1..=genres.len() {
            let list: Vec<_> = (0..count)
                .map(|i| (genres[i], Some(&genres[..=i])))
                .collect();
            let total: u32 = percents(genre_shares(&ranking(&list)))
                .iter()
                .map(|p| p.1)
                .sum();
            assert_eq!(total, 100);
        }
    }

    #[test]
    fn repeated_artists_and_genres_count_once() {
        let result = genre_shares(&ranking(&[
            ("a", Some(&["Pop", "Pop"])),
            ("a", Some(&["Pop"])),
            ("b", Some(&["Jazz"])),
        ]));
        assert_eq!(percents(result), [("Jazz".into(), 50), ("Pop".into(), 50)]);
    }
}
