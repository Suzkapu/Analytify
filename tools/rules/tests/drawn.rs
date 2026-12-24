//! `deploy/drawn.sh` notices a part of a picture that does not have the colour it should have.

use std::{
    fmt::Write as _,
    io::Write as _,
    process::{Command, Stdio},
};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/drawn.sh");

/// Checks a picture of a hundred pixels, of which `drawn` have the colour of the logo.
fn passes(drawn: usize) -> bool {
    let mut picture = String::from("# ImageMagick pixel enumeration: 100,1,0,255,srgb\n");
    for x in 0..100 {
        // Half transparent edges and the compression change a colour a little.
        let color = if x < drawn {
            "(35,210,99)"
        } else {
            "(27,27,27)"
        };
        let _ = writeln!(picture, "{x},0: {color}  #000000  srgb{color}");
    }
    check(&picture)
}

fn check(picture: &str) -> bool {
    let mut child = Command::new("bash")
        .args([SCRIPT, "30,215,96", "10"])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(picture.as_bytes())
        .unwrap();
    child.wait().unwrap().success()
}

#[test]
fn a_part_with_enough_of_its_colour_passes() {
    assert!(passes(10));
    assert!(passes(60));
}

#[test]
fn a_part_that_is_missing_fails() {
    assert!(!passes(0));
    assert!(!passes(9));
}

#[test]
fn a_picture_that_could_not_be_read_fails() {
    assert!(!check(""));
}
