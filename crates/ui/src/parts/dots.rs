use super::use_turn;
use dioxus::prelude::*;

/// How many places lie side by side: Login, seven features and Settings.
const PLACES: usize = 9;

struct Layer {
    name: &'static str,
    /// How much of a screen this layer moves from one place to the next.
    reach: f32,
    /// Side of the largest dot in pixels.
    size: f32,
}

const LAYERS: [Layer; 3] = [
    Layer {
        name: "far",
        reach: 0.3,
        size: 3.0,
    },
    Layer {
        name: "middle",
        reach: 0.55,
        size: 4.5,
    },
    Layer {
        name: "near",
        reach: 0.85,
        size: 6.5,
    },
];

/// Smaller dots leave no trail, so that the screen stays calm enough to read.
const TRAIL_FROM: f32 = 4.5;

/// Cells per screen from left to right, and from top to bottom.
const COLUMNS: f32 = 3.0;
const ROWS: usize = 5;

/// The same number between 0 and 1 for the same cell on every start.
fn scatter(cell: usize, salt: usize) -> f32 {
    let mut n =
        (cell as u32 + 1).wrapping_mul(0x9e37_79b9) ^ (salt as u32).wrapping_mul(0x85eb_ca6b);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// Position in screens from the left and in parts of the height.
#[derive(Debug, PartialEq)]
struct Dot {
    x: f32,
    y: f32,
    size: f32,
}

impl Layer {
    /// Screens this layer needs, so that every place is filled.
    fn screens(&self) -> f32 {
        1.0 + self.reach * (PLACES - 1) as f32
    }

    /// One dot per cell of a grid, moved inside its cell so that no pattern shows.
    fn dots(&self) -> Vec<Dot> {
        let columns = (self.screens() * COLUMNS).ceil() as usize;
        let mut dots = Vec::new();
        for column in 0..columns {
            for row in 0..ROWS {
                let chance = |salt| scatter(column * ROWS + row, salt + self.name.len());
                dots.push(Dot {
                    x: (column as f32 + chance(1)) / COLUMNS,
                    y: (row as f32 + chance(2)) / ROWS as f32,
                    size: 2.0 + (self.size - 2.0) * chance(3),
                });
            }
        }
        dots
    }
}

/// Small accent dots behind all pages. Every page has its own place in the same field.
#[component]
pub fn Dots(
    /// Place from left to right, beginning with Login.
    across: usize,
    /// Pages below a feature lie deeper.
    deep: usize,
) -> Element {
    let way = use_turn((across, deep));
    rsx! {
        div {
            class: "dots {way}",
            "aria-hidden": "true",
            style: "--across:{across.min(PLACES - 1)};--deep:{deep.min(1)}",
            Field {}
        }
    }
}

/// Never changes, so moving to another page does not touch a single dot.
#[component]
fn Field() -> Element {
    rsx! {
        for layer in LAYERS {
            div {
                class: "{layer.name}",
                style: "--reach:{layer.reach};width:{layer.screens() * 100.0}%",
                for dot in layer.dots() {
                    i { style: "left:{dot.x / layer.screens() * 100.0:.2}%;top:{dot.y * 100.0:.1}%;--size:{dot.size:.1}px" }
                }
            }
        }
        // The trails of the near dots light up all at once while these rush.
        Trails {}
    }
}

/// One surface for all trails. Stretching every dot by itself would need one for each.
#[component]
fn Trails() -> Element {
    let near = &LAYERS[LAYERS.len() - 1];
    rsx! {
        div {
            class: "trails",
            style: "--reach:{near.reach};width:{near.screens() * 100.0}%",
            for dot in near.dots().into_iter().filter(|d| d.size > TRAIL_FROM) {
                i { style: "left:{dot.x / near.screens() * 100.0:.2}%;top:{dot.y * 100.0:.1}%;--size:{dot.size:.1}px" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_shows_dots_all_over_the_screen() {
        for layer in &LAYERS {
            let dots = layer.dots();
            for place in 0..PLACES {
                let left = place as f32 * layer.reach;
                let shown: Vec<_> = dots
                    .iter()
                    .filter(|d| (left..left + 1.0).contains(&d.x))
                    .collect();
                assert!((10..=20).contains(&shown.len()), "{} {place}", layer.name);
                for (from, to) in [(0.0, 0.5), (0.5, 1.0)] {
                    let part = shown.iter().filter(|d| (from..to).contains(&d.y)).count();
                    assert!(part >= 2, "{} {place} has {part}", layer.name);
                }
            }
        }
    }

    #[test]
    fn dots_differ_in_size_and_never_get_large() {
        for layer in &LAYERS {
            let sizes: Vec<_> = layer.dots().iter().map(|d| d.size).collect();
            assert!(sizes.iter().all(|s| (2.0..=layer.size).contains(s)));
            assert!(sizes.iter().any(|s| *s < layer.size * 0.75));
        }
    }

    #[test]
    fn near_dots_are_large_enough_to_notice() {
        assert!(LAYERS[2].size >= 6.0);
        assert!(LAYERS.windows(2).all(|l| l[0].size < l[1].size));
    }

    #[test]
    fn every_place_has_some_trails_but_not_from_every_dot() {
        let near = LAYERS[2].dots();
        for place in 0..PLACES {
            let left = place as f32 * LAYERS[2].reach;
            let shown = near.iter().filter(|d| (left..left + 1.0).contains(&d.x));
            let (long, short): (Vec<_>, Vec<_>) = shown.partition(|d| d.size > TRAIL_FROM);
            assert!(
                long.len() >= 3 && short.len() >= 3,
                "{place}: {}",
                long.len()
            );
        }
    }

    #[test]
    fn near_dots_cross_most_of_the_screen() {
        assert!(LAYERS[2].reach > 0.75);
        assert!(LAYERS.windows(2).all(|l| l[0].reach < l[1].reach));
    }
}
