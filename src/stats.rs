use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Item {
    pub name: String,
    pub subtitle: String,
    pub image: String,
    pub url: String,
    pub played: String,
    pub share: Option<u32>,
}

pub fn movement(before: usize, now: usize) -> String {
    match before.cmp(&now) {
        std::cmp::Ordering::Greater => format!("↑ {}", before - now),
        std::cmp::Ordering::Less => format!("↓ {}", now - before),
        _ => "—".into(),
    }
}

// A multi-tag artist contributes one unit split equally across distinct tags.
pub fn genres(artists: &[(&str, &[&str])]) -> Vec<Item> {
    let mut totals = BTreeMap::new();
    for (artist, tags) in artists {
        let mut unique: BTreeSet<_> = tags.iter().copied().collect();
        if unique.is_empty() {
            unique.insert("Unknown");
        }
        for tag in &unique {
            let (weight, names) = totals.entry(*tag).or_insert((0.0_f64, Vec::new()));
            *weight += 1.0 / unique.len() as f64;
            names.push(*artist);
        }
    }
    let mut values: Vec<_> = totals
        .into_iter()
        .map(|(name, (weight, names))| {
            let percent = weight * 100.0 / artists.len() as f64;
            (name, names.join(", "), percent, percent.floor() as u32)
        })
        .collect();
    values.sort_by(|a, b| b.2.fract().total_cmp(&a.2.fract()));
    let remainder = 100 - values.iter().map(|v| v.3).sum::<u32>();
    for row in values.iter_mut().take(remainder as usize) {
        row.3 += 1;
    }
    values.sort_by(|a, b| b.2.total_cmp(&a.2));
    values
        .into_iter()
        .map(|(name, subtitle, _, share)| Item {
            name: name.into(),
            subtitle,
            share: Some(share),
            ..Item::default()
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
pub fn sample(category: usize, period: usize, day: usize) -> Vec<Item> {
    let names = [
        "Uferlicht",
        "After Hours",
        "Slow Rain",
        "Eclipse",
        "Morning Air",
        "Echoes",
        "Silhouette",
        "New Places",
        "Past Lives",
        "Orbit",
        "All Blue",
        "Half Moon",
    ];
    let artists = [
        "Mira Vale",
        "Nordlicht",
        "June",
        "Luna West",
        "Park Atlas",
        "Sol Ray",
        "Karo",
        "Sia North",
        "Alex Bay",
        "Fjord",
        "Rene",
        "Maya Fields",
    ];
    let mut rows: Vec<_> = (0..12)
        .map(|i| {
            let j = if category == 3 { i / 2 } else { i };
            Item {
                name: if category == 1 { artists[j] } else { names[j] }.into(),
                subtitle: if category == 1 {
                    String::new()
                } else {
                    artists[j].into()
                },
                played: if category == 3 {
                    format!("2026-05-{:02} {:02}:32", 14 - i / 6, 20 - i % 6)
                } else {
                    String::new()
                },
                ..Item::default()
            }
        })
        .collect();
    if category == 3 {
        return rows;
    }
    rows.rotate_left((period * 3 + day * 2) % 12);
    if category == 2 {
        let tags: [&[&str]; 6] = [
            &["Indie pop", "Pop"],
            &["Rock"],
            &["Pop"],
            &["Electronic"],
            &["Soul", "Pop"],
            &["Jazz"],
        ];
        return genres(
            &rows
                .iter()
                .take(9)
                .enumerate()
                .map(|(i, r)| (r.subtitle.as_str(), tags[(i + day + period) % 6]))
                .collect::<Vec<_>>(),
        );
    }
    rows
}

pub fn same_account(expected: &str, id: &str) -> bool {
    !id.is_empty() && (expected.is_empty() || expected == id)
}
pub fn previous(day: usize, len: usize) -> Option<usize> {
    (day + 1 < len).then_some(day + 1)
}
pub fn select(current: Option<usize>, next: usize) -> Option<usize> {
    (current != Some(next)).then_some(next)
}
#[cfg(test)]
mod tests {
    #[test]
    fn account_bound() {
        assert!(same_account("", "first"));
        assert!(same_account("first", "first"));
        assert!(!same_account("first", "second"));
        assert!(!same_account("", ""));
    }
    #[test]
    fn earlier_date_only() {
        assert_eq!(previous(0, 4), Some(1));
        assert_eq!(previous(3, 4), None);
        assert_eq!(previous(0, 0), None);
    }
    #[test]
    fn toggle_details() {
        assert_eq!(select(None, 3), Some(3));
        assert_eq!(select(Some(3), 3), None);
        assert_eq!(select(Some(3), 4), Some(4));
    }
    use super::*;
    #[test]
    fn changes() {
        assert_eq!(movement(18, 6), "↑ 12");
        assert_eq!(movement(2, 4), "↓ 2");
        assert_eq!(movement(4, 4), "—");
    }
    #[test]
    fn split_and_round() {
        let rows = genres(&[("a", &["Pop", "Rock", "Rock"]), ("b", &["Pop"]), ("c", &[])]);
        assert_eq!(
            rows.iter().map(|r| r.share.unwrap()).collect::<Vec<_>>(),
            [50, 33, 17]
        );
        assert_eq!(rows[1].name, "Unknown");
        assert!(genres(&[]).is_empty());
    }
}
#[cfg(test)]
mod graph_tests {
    use super::*;
    #[test]
    fn axes_scale_from_the_series() {
        assert_eq!(point(0, 5, 1, 100), (0., 0.));
        assert_eq!(point(4, 5, 100, 100), (1., 1.));
        assert_eq!(point(1, 3, 3, 5), (0.5, 0.5));
        assert_eq!(point(0, 1, 1, 1), (0.5, 0.));
    }
}
pub fn point(index: usize, count: usize, rank: usize, worst: usize) -> (f64, f64) {
    let x = if count < 2 {
        0.5
    } else {
        index as f64 / (count - 1) as f64
    };
    let y = (rank - 1) as f64 / worst.saturating_sub(1).max(1) as f64;
    (x, y)
}
