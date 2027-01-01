//! Draws the same pictures as `placeholder` in `crates/ui`, but as files. The home screen can't draw
//! what a page can.

const SIZE: usize = 240;
/// Bytes before the first pixel.
const HEAD: usize = 54;

type Rgb = [u8; 3];

/// A colour as CSS writes it: `hsl(hue saturation% light%)`.
fn hsl(hue: u32, saturation: u32, light: u32) -> Rgb {
    let (hue, light) = (hue as f32 / 30.0, light as f32 / 100.0);
    let reach = saturation as f32 / 100.0 * light.min(1.0 - light);
    [0.0, 8.0, 4.0].map(|shift| {
        let at = (shift + hue) % 12.0;
        let part = light - reach * (at - 3.0).min(9.0 - at).clamp(-1.0, 1.0);
        (part * 255.0).round() as u8
    })
}

/// How high the wave `M-40 from Q20 pull middle at T140 end` stands at `x`.
fn wave(x: f32, [from, pull, at, middle, end]: [f32; 5]) -> f32 {
    let curve = |t: f32, a: f32, b: f32, c: f32| {
        (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c
    };
    // The second half mirrors the pull of the first one.
    let (xs, ys) = if x < at {
        ([-40.0, 20.0, at], [from, pull, middle])
    } else {
        (
            [at, 2.0 * at - 20.0, 140.0],
            [middle, 2.0 * middle - pull, end],
        )
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..12 {
        let t = (low + high) / 2.0;
        if curve(t, xs[0], xs[1], xs[2]) < x {
            low = t;
        } else {
            high = t;
        }
    }
    curve(low, ys[0], ys[1], ys[2])
}

/// A drawn picture for whatever has none, as a file that every system can open. The same number
/// always gives the same picture.
pub fn poster(seed: u32) -> Vec<u8> {
    let hue = seed % 360;
    let other = hue + 40 + seed / 360 % 150;
    let turn = (seed / 7 % 360) as f32;
    let size = (24 + seed / 11 % 22) as f32;
    let shift = (20 + seed / 13 % 60) as f32;
    let shape = seed / 17 % 5;
    let back = hsl(hue, 42, 26);
    let (sin, cos) = turn.to_radians().sin_cos();
    // In a square of 100 by 100, as in the app.
    let color = |x: f32, y: f32| -> Rgb {
        let (dx, dy) = (x - 50.0, y - 50.0);
        let (x, y) = (50.0 + dx * cos + dy * sin, 50.0 - dx * sin + dy * cos);
        let inside =
            |from: f32| (from..from + 60.0).contains(&x) && (from..from + 60.0).contains(&y);
        match shape {
            0 => match (x - shift).hypot(y - 62.0) {
                far if far < (size / 2.0).floor() => hsl(hue, 45, 24),
                far if far < size => hsl(other, 62, 62),
                _ => back,
            },
            1 => {
                let line = (y / 22.0).floor();
                let on = (0.0..5.0).contains(&line) && y - line * 22.0 < 10.0;
                match on && (-30.0..130.0).contains(&x) {
                    true => hsl(other, 55, 40 + line as u32 * 8),
                    false => back,
                }
            }
            2 if y > wave(x, [100.0, shift + 30.0, 60.0, 88.0, 80.0]) => hsl(other, 60, 66),
            2 if y > wave(x, [80.0, shift, 50.0, 70.0, 50.0]) => hsl(other, 55, 48),
            3 if inside(38.0) => hsl(hue, 50, 40),
            3 if inside(20.0) => hsl(other, 60, 60),
            4 => {
                let far = (x - 50.0).hypot(y - 50.0);
                let ring = (1..5).any(|i| (far - i as f32 * 12.0).abs() < 2.0);
                if ring { hsl(other, 65, 66) } else { back }
            }
            _ => back,
        }
    };

    let length = HEAD + SIZE * SIZE * 3;
    let mut file = Vec::with_capacity(length);
    file.extend(b"BM");
    for number in [length, 0, HEAD, 40, SIZE, SIZE] {
        file.extend((number as u32).to_le_bytes());
    }
    // One layer with three bytes for each pixel, nothing packed.
    file.extend([1, 0, 24, 0]);
    file.resize(HEAD, 0);
    let step = 100.0 / SIZE as f32;
    for row in (0..SIZE).rev() {
        for column in 0..SIZE {
            // Four looks at each pixel, so that edges are smooth.
            let mut sum = [0_u32; 3];
            for (right, down) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let seen = color((column as f32 + right) * step, (row as f32 + down) * step);
                for (sum, part) in sum.iter_mut().zip(seen) {
                    *sum += u32::from(part);
                }
            }
            let [red, green, blue] = sum.map(|sum| (sum / 4) as u8);
            file.extend([blue, green, red]);
        }
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(file: &[u8], x: usize, y: usize) -> [u8; 3] {
        // Lines go from the bottom to the top, colours from blue to red.
        let at = 54 + ((SIZE - 1 - y) * SIZE + x) * 3;
        [file[at + 2], file[at + 1], file[at]]
    }

    fn colours(file: &[u8]) -> usize {
        let mut seen: Vec<_> = file[54..].chunks(3).collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    }

    #[test]
    fn it_is_a_whole_file() {
        let file = poster(7);
        assert_eq!(&file[..2], b"BM");
        let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(number(2), file.len());
        assert_eq!(number(10), 54);
        assert_eq!((number(18), number(22)), (SIZE, SIZE));
        assert_eq!(file.len(), 54 + SIZE * SIZE * 3);
        assert_eq!(SIZE % 4, 0, "each line would need filling");
    }

    #[test]
    fn the_same_number_always_gives_the_same_picture() {
        assert_eq!(poster(42), poster(42));
        assert_ne!(poster(42), poster(43));
    }

    /// Shapes 0 to 4 follow from the seed. None may stay an empty square.
    #[test]
    fn every_shape_is_visible() {
        for shape in 0..5 {
            assert!(colours(&poster(shape * 17 + 3)) >= 3, "{shape}");
        }
    }

    #[test]
    fn colours_match_those_in_the_app() {
        assert_eq!(hsl(0, 100, 50), [255, 0, 0]);
        assert_eq!(hsl(120, 100, 25), [0, 128, 0]);
        assert_eq!(hsl(240, 100, 75), [128, 128, 255]);
        assert_eq!(hsl(300, 42, 26), [94, 38, 94]);
        assert_eq!(hsl(60, 0, 50), [128, 128, 128]);
        assert_eq!(hsl(180, 100, 50), [0, 255, 255]);
    }

    #[test]
    fn rings_stand_around_the_middle() {
        // Seed 4 * 17: four rings, no matter how it is turned.
        let file = poster(68);
        let (back, ring) = (hsl(68, 42, 26), hsl(108, 65, 66));
        let at = |part: usize| SIZE * part / 100;
        assert_eq!(pixel(&file, at(50), at(50)), back);
        assert_eq!(pixel(&file, at(62), at(50)), ring);
        assert_eq!(pixel(&file, at(56), at(50)), back);
        assert_eq!(pixel(&file, at(50), at(2)), pixel(&file, at(2), at(50)));
        // Both halves are the same, down to the smooth edges.
        for near in 0..SIZE / 2 {
            let far = SIZE - 1 - near;
            assert_eq!(pixel(&file, near, 120), pixel(&file, far, 120), "{near}");
            assert_eq!(pixel(&file, 120, near), pixel(&file, 120, far), "{near}");
        }
    }
}
