//! The drawn pictures look the same as in the app. `drawn.txt` holds what Chrome made of the SVG in
//! `placeholder` of `crates/ui`: for each number the colours, then the picture as 24 by 24 letters.
//! Where an edge is near stands a question mark, because every program smooths edges differently.

use analytify_widget::poster;
use std::collections::{BTreeMap, BTreeSet};

const SIZE: usize = 240;

/// One pixel of the file, as red, green and blue.
fn pixel(file: &[u8], x: usize, y: usize) -> [u8; 3] {
    let at = 54 + ((SIZE - 1 - y) * SIZE + x) * 3;
    [file[at + 2], file[at + 1], file[at]]
}

fn colour(hex: &str) -> [u8; 3] {
    [1, 3, 5].map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
}

#[test]
fn every_shape_looks_as_in_the_app() {
    let mut shapes = BTreeSet::new();
    for drawn in include_str!("drawn.txt").split("\n\n") {
        let (seed, rest) = drawn.trim().split_once('\n').unwrap();
        let seed: u32 = seed.strip_prefix("seed ").unwrap().parse().unwrap();
        let (names, rows): (Vec<_>, Vec<_>) = rest.lines().partition(|line| line.contains('#'));
        let names: BTreeMap<_, _> = names.iter().map(|l| (&l[..1], colour(&l[2..]))).collect();
        assert_eq!(rows.len(), 24);
        let file = poster(seed);
        for (row, letters) in rows.iter().enumerate() {
            assert_eq!(letters.len(), 24);
            for column in 0..24 {
                let Some(wanted) = names.get(&letters[column..=column]) else {
                    continue;
                };
                let seen = pixel(&file, column * 10 + 5, row * 10 + 5);
                let close = seen.iter().zip(wanted).all(|(a, b)| a.abs_diff(*b) <= 1);
                assert!(close, "{seed} at {column}, {row}: {seen:?}, not {wanted:?}");
            }
        }
        shapes.insert(seed / 17 % 5);
    }
    assert_eq!(shapes.len(), 5);
}
