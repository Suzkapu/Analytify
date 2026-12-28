use super::use_turn;
use dioxus::prelude::*;
use std::fmt::Write;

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

/// Places tried for every dot. The one with the most room around it wins.
const TRIES: usize = 12;

/// Points a layer passes on its way around while someone reads.
const STOPS: usize = 5;

/// Numbers between 0 and 1 that follow from the seed. The seed is chosen anew on every start.
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        // Its last step only changes digits that are cut off here.
        (n >> 40) as f32 / (1u64 << 24) as f32
    }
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

    /// Every layer has its own numbers.
    fn chance(&self, seed: u64) -> Chance {
        Chance(seed ^ self.reach.to_bits() as u64)
    }

    /// One dot per cell of a grid, so that no part of the screen stays empty. Inside its cell it
    /// keeps away from the dots around it, so that chance does not bunch them up.
    fn dots(&self, seed: u64) -> Vec<Dot> {
        let mut chance = self.chance(seed);
        let first = chance.next();
        let columns = (self.screens() * COLUMNS).ceil() as usize;
        let mut dots: Vec<Dot> = Vec::with_capacity(columns * ROWS);
        for cell in 0..columns * ROWS {
            let (column, row) = (cell / ROWS, cell % ROWS);
            // Steps of the golden ratio spread the sizes, so large dots don't meet in one place.
            let share = (cell as f32).mul_add(0.618_034, first).fract();
            // Only the cells next to this one are near enough to matter. The first of them is one
            // column back and one row up.
            let near = &dots[cell.saturating_sub(ROWS + 1)..];
            let (dot, _) = (0..TRIES)
                .map(|_| {
                    let dot = Dot {
                        x: (column as f32 + chance.next()) / COLUMNS,
                        y: (row as f32 + chance.next()) / ROWS as f32,
                        size: 2.0 + (self.size - 2.0) * share,
                    };
                    let room = near.iter().map(|n| apart(&dot, n)).fold(1.0, f32::min);
                    (dot, room)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .expect("there is at least one try");
            dots.push(dot);
        }
        dots
    }

    /// The way of the layer in rem, as a closed round of stops. They lie on a star around the
    /// middle, so that every part is about equally long and none leads straight back.
    fn way(&self, seed: u64) -> [[f32; 2]; STOPS] {
        let mut chance = self.chance(!seed);
        let turn = chance.next();
        std::array::from_fn(|stop| {
            let angle = (turn + (stop * 2) as f32 / STOPS as f32 + chance.next() * 0.08)
                * std::f32::consts::TAU;
            let far = 0.85 + 0.3 * chance.next();
            [angle.cos() * far, angle.sin() * far]
        })
    }

    fn style(&self, seed: u64) -> String {
        let mut out = format!("--reach:{};width:{}%", self.reach, self.screens() * 100.0);
        for (stop, [x, y]) in self.way(seed).into_iter().enumerate() {
            let _ = write!(out, ";--stop-{stop}:{x:.2}rem,{y:.2}rem");
        }
        out
    }
}

/// How far two dots are apart, in cells.
fn apart(a: &Dot, b: &Dot) -> f32 {
    ((a.x - b.x) * COLUMNS).hypot((a.y - b.y) * ROWS as f32)
}

/// Small dots behind all pages. Every page has its own place in the same field, and every start has
/// another field.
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

/// Never changes until the next start, so moving to another page does not touch a single dot.
#[component]
fn Field() -> Element {
    let seed = use_hook(|| {
        let [a, b, c, d, e, f, g, h, ..] = analytify_platform::random_bytes();
        u64::from_le_bytes([a, b, c, d, e, f, g, h])
    });
    rsx! {
        for layer in LAYERS {
            div {
                class: "{layer.name}",
                style: layer.style(seed),
                for dot in layer.dots(seed) {
                    i { style: "left:{dot.x / layer.screens() * 100.0:.2}%;top:{dot.y * 100.0:.1}%;--size:{dot.size:.1}px" }
                }
            }
        }
        // The trails of the near dots light up all at once while these rush.
        Trails { seed }
    }
}

/// One surface for all trails. Stretching every dot by itself would need one for each.
#[component]
fn Trails(seed: u64) -> Element {
    let near = &LAYERS[LAYERS.len() - 1];
    rsx! {
        div {
            class: "trails",
            style: near.style(seed),
            for dot in near.dots(seed).into_iter().filter(|d| d.size > TRAIL_FROM) {
                i { style: "left:{dot.x / near.screens() * 100.0:.2}%;top:{dot.y * 100.0:.1}%;--size:{dot.size:.1}px" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Enough starts to find a rule that only holds by luck.
    const STARTS: std::ops::Range<u64> = 0..200;

    /// The first numbers of SplitMix64 for this seed, as its author published them.
    #[test]
    fn chance_is_a_known_and_tested_way_to_shuffle() {
        let mut chance = Chance(1_234_567);
        let known = [
            6_457_827_717_110_365_317_u64,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
        ];
        for number in known {
            let share = number as f64 / 2_f64.powi(64);
            assert!((f64::from(chance.next()) - share).abs() < 1e-7);
        }
    }

    #[test]
    fn every_start_has_its_own_field_and_its_own_ways() {
        for layer in &LAYERS {
            assert_eq!(layer.dots(1), layer.dots(1));
            let (one, other) = (layer.dots(1), layer.dots(2));
            let moved = one.iter().zip(&other).filter(|(a, b)| a != b).count();
            assert!(moved > one.len() * 9 / 10, "{}: {moved}", layer.name);
            assert_eq!(layer.way(1), layer.way(1));
            assert_ne!(layer.way(1), layer.way(2));
        }
    }

    /// Worked out from the same rules by a second program, so that no rule changes by accident.
    #[test]
    fn a_start_always_looks_the_same() {
        let close = |a: f32, b: f32| (a - b).abs() < 0.002;
        let dots = LAYERS[1].dots(7);
        assert_eq!(dots.len(), 85);
        let known = [
            (0, [0.320, 0.124, 4.413]),
            (1, [0.101, 0.282, 3.458]),
            (30, [2.328, 0.193, 3.265]),
            // Here the dot one column back and one row up makes the difference.
            (13, [0.668, 0.671, 4.499]),
            (84, [5.630, 0.960, 4.200]),
        ];
        for (at, [x, y, size]) in known {
            let dot = &dots[at];
            let same = close(dot.x, x) && close(dot.y, y) && close(dot.size, size);
            assert!(same, "{at}: {dot:?}");
        }
        let known = [
            [0.523, -0.764],
            [-0.002, 0.875],
            [-0.701, -0.547],
            [0.860, 0.096],
            [-1.054, 0.430],
        ];
        let way = LAYERS[1].way(7);
        let mut stops = way.iter().flatten().zip(known.iter().flatten());
        assert!(stops.all(|(a, b)| close(*a, *b)), "{way:?}");
    }

    #[test]
    fn a_distance_counts_cells_in_both_directions() {
        let dot = |x, y| Dot { x, y, size: 1.0 };
        let cell = (1.0 / COLUMNS, 1.0 / ROWS as f32);
        let from = dot(0.5, 0.5);
        let apart =
            |right: f32, down: f32| apart(&from, &dot(0.5 + right * cell.0, 0.5 + down * cell.1));
        for (right, down, expected) in [
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 1.0),
            (0.0, -2.0, 2.0),
            (3.0, 4.0, 5.0),
        ] {
            assert!((apart(right, down) - expected).abs() < 1e-4);
        }
    }

    #[test]
    fn layers_do_not_repeat_each_other() {
        let [far, middle, near] = LAYERS.each_ref().map(|l| (l.dots(1), l.way(1)));
        assert!(far.0[0] != middle.0[0] && middle.0[0] != near.0[0]);
        assert!(far.1 != middle.1 && middle.1 != near.1 && far.1 != near.1);
    }

    #[test]
    fn dots_never_bunch_up() {
        for seed in STARTS {
            for layer in &LAYERS {
                let dots = layer.dots(seed);
                for (i, a) in dots.iter().enumerate() {
                    for b in &dots[..i] {
                        let gap = apart(a, b);
                        assert!(gap > 0.35, "{} {seed}: {gap} of a cell", layer.name);
                    }
                }
            }
        }
    }

    #[test]
    fn every_place_shows_dots_all_over_the_screen() {
        for seed in STARTS {
            for layer in &LAYERS {
                let dots = layer.dots(seed);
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
    }

    #[test]
    fn dots_differ_in_size_and_never_get_large() {
        for seed in STARTS {
            for layer in &LAYERS {
                let sizes: Vec<_> = layer.dots(seed).iter().map(|d| d.size).collect();
                assert!(sizes.iter().all(|s| (2.0..=layer.size).contains(s)));
                assert!(sizes.iter().any(|s| *s < layer.size * 0.75));
            }
        }
    }

    #[test]
    fn near_dots_are_large_enough_to_notice() {
        assert!(LAYERS[2].size >= 6.0);
        assert!(LAYERS.windows(2).all(|l| l[0].size < l[1].size));
    }

    #[test]
    fn every_place_has_some_trails_but_not_from_every_dot() {
        for seed in STARTS {
            let near = LAYERS[2].dots(seed);
            for place in 0..PLACES {
                let left = place as f32 * LAYERS[2].reach;
                let shown = near.iter().filter(|d| (left..left + 1.0).contains(&d.x));
                let (long, short): (Vec<_>, Vec<_>) = shown.partition(|d| d.size > TRAIL_FROM);
                assert!(
                    long.len() >= 3 && short.len() >= 3,
                    "{seed} {place}: {}",
                    long.len()
                );
            }
        }
    }

    #[test]
    fn near_dots_cross_most_of_the_screen() {
        assert!(LAYERS[2].reach > 0.75);
        assert!(LAYERS.windows(2).all(|l| l[0].reach < l[1].reach));
    }

    /// The style sheet moves a layer from one stop to the next in 40 steps. A step of more than a
    /// pixel would look like a jump, and a layer that stands still would look broken.
    #[test]
    fn every_way_keeps_moving_in_steps_of_a_pixel() {
        for seed in STARTS {
            for layer in &LAYERS {
                let way = layer.way(seed);
                for (i, [x, y]) in way.iter().enumerate() {
                    let [to_x, to_y] = way[(i + 1) % way.len()];
                    let pixels = (to_x - x).hypot(to_y - y) * 16.0;
                    assert!((12.0..=40.0).contains(&pixels), "{seed}: {pixels}");
                }
            }
        }
    }
}
