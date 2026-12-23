use analytify_core::{Owner, Playlist, matches};
use analytify_ui::Language;
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ownership {
    Mine,
    Saved,
    Shared,
}

impl Ownership {
    pub const ALL: [Self; 3] = [Self::Mine, Self::Saved, Self::Shared];

    pub fn of(playlist: &Playlist) -> Self {
        match playlist.owner {
            Owner::Me => Self::Mine,
            Owner::Other(_) => Self::Saved,
            Owner::SharedBy(_) => Self::Shared,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sort {
    #[default]
    Custom,
    Name,
    Count,
}

/// One line of the sort menu: what to sort by and in which direction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Arrangement {
    pub sort: Sort,
    pub descending: bool,
}

impl Default for Arrangement {
    fn default() -> Self {
        Self::ALL[0]
    }
}

impl Arrangement {
    pub const ALL: [Self; 5] = [
        Self::new(Sort::Custom, false),
        Self::new(Sort::Name, false),
        Self::new(Sort::Name, true),
        Self::new(Sort::Count, true),
        Self::new(Sort::Count, false),
    ];

    const fn new(sort: Sort, descending: bool) -> Self {
        Self { sort, descending }
    }

    /// Short enough for the button that opens the menu.
    pub fn short(self, l: Language) -> &'static str {
        match (self.sort, self.descending) {
            (Sort::Custom, _) => l.t("Eigene Reihenfolge", "Custom order"),
            (Sort::Name, false) => "A–Z",
            (Sort::Name, true) => "Z–A",
            (Sort::Count, true) => l.t("Meiste Songs", "Most songs"),
            (Sort::Count, false) => l.t("Wenigste Songs", "Fewest songs"),
        }
    }
}

/// The library as it is shown: searched, filtered and sorted, with the favourites on top.
///
/// `order` holds the IDs in manual order. Playlists it does not know follow in the order of the
/// source. Unknown counts stay last in both directions.
pub fn arrange(
    playlists: &[Playlist],
    query: &str,
    owners: &[Ownership],
    sort: Sort,
    descending: bool,
    order: &[String],
) -> Vec<Playlist> {
    let mut found: Vec<_> = playlists
        .iter()
        .filter(|p| matches(query, &[&p.name]))
        .filter(|p| owners.is_empty() || owners.contains(&Ownership::of(p)))
        .cloned()
        .collect();
    let direction = |order: Ordering| {
        if descending { order.reverse() } else { order }
    };
    let place = |p: &Playlist| order.iter().position(|id| *id == p.id);
    let names = |a: &Playlist, b: &Playlist| {
        let (x, y) = (a.name.to_lowercase(), b.name.to_lowercase());
        x.cmp(&y)
    };
    found.sort_by(|a, b| {
        let chosen = match sort {
            Sort::Custom => match (place(a), place(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            },
            Sort::Name => direction(names(a, b)).then_with(|| a.id.cmp(&b.id)),
            Sort::Count => match (a.count, b.count) {
                (Some(x), Some(y)) => direction(x.cmp(&y)),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
            .then_with(|| names(a, b))
            .then_with(|| a.id.cmp(&b.id)),
        };
        b.favourites.cmp(&a.favourites).then(chosen)
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::Art;

    fn list() -> Vec<Playlist> {
        let entry = |id: &str, name: &str, owner, count| Playlist {
            id: id.into(),
            name: name.into(),
            owner,
            count,
            favourites: id == "fav",
            art: Art::default(),
            url: None,
        };
        vec![
            entry("b", "Beta", Owner::Me, Some(5)),
            entry("x", "Unknown", Owner::Other("Someone".into()), None),
            entry("a", "alpha", Owner::SharedBy("Lena".into()), Some(5)),
            entry("c", "Gamma", Owner::Me, Some(90)),
            entry("fav", "Favourites", Owner::Me, Some(1)),
        ]
    }
    fn ids(owners: &[Ownership], sort: Sort, descending: bool, order: &[&str]) -> String {
        let order: Vec<_> = order.iter().map(|id| id.to_string()).collect();
        let found = arrange(&list(), "", owners, sort, descending, &order);
        found.iter().map(|p| p.id.as_str()).collect()
    }

    #[test]
    fn unknown_counts_stay_last_in_both_directions() {
        assert_eq!(ids(&[], Sort::Count, false, &[]), "favabcx");
        assert_eq!(ids(&[], Sort::Count, true, &[]), "favcabx");
    }

    #[test]
    fn names_ignore_case_and_favourites_stay_on_top() {
        assert_eq!(ids(&[], Sort::Name, false, &[]), "favabcx");
        assert_eq!(ids(&[], Sort::Name, true, &[]), "favxcba");
    }

    #[test]
    fn manual_order_comes_first_and_new_playlists_follow() {
        assert_eq!(
            ids(&[], Sort::Custom, false, &["c", "gone", "a"]),
            "favcabx"
        );
    }

    #[test]
    fn every_order_says_its_direction() {
        let names: Vec<_> = Arrangement::ALL.map(|a| a.short(Language::De)).to_vec();
        assert_eq!(
            names,
            [
                "Eigene Reihenfolge",
                "A–Z",
                "Z–A",
                "Meiste Songs",
                "Wenigste Songs"
            ]
        );
        assert_eq!(Arrangement::default(), Arrangement::ALL[0]);
    }

    #[test]
    fn owners_can_be_combined() {
        use Ownership::*;
        assert_eq!(ids(&[Saved, Shared], Sort::Name, false, &[]), "ax");
    }
}
