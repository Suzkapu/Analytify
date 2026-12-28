use dioxus::prelude::*;
use std::{cell::Cell, cmp::Ordering, rc::Rc};

/// Remembers the last position and names the way to the new one, so that a style can move
/// accordingly. The names alternate, because an animation only starts again under another name.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Turn<T> {
    at: T,
    way: &'static str,
}

impl<T: PartialOrd + Copy> Turn<T> {
    fn to(self, at: T) -> Self {
        let again = !self.way.is_empty() && !self.way.ends_with("again");
        let way = match (at.partial_cmp(&self.at), again) {
            (Some(Ordering::Greater), false) => "ahead",
            (Some(Ordering::Greater), true) => "ahead again",
            (Some(Ordering::Less), false) => "back",
            (Some(Ordering::Less), true) => "back again",
            _ => return self,
        };
        Self { at, way }
    }
}

/// Empty until the position changes for the first time.
pub fn use_turn<T: PartialOrd + Copy + 'static>(at: T) -> &'static str {
    let last = use_hook(|| Rc::new(Cell::new(Turn { at, way: "" })));
    last.set(last.get().to(at));
    last.get().way
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_follows_the_direction_and_alternates() {
        let start = Turn { at: 2, way: "" };
        assert_eq!(start.to(2).way, "");
        let ahead = start.to(3);
        assert_eq!(ahead.way, "ahead");
        assert_eq!(ahead.to(3).way, "ahead");
        assert_eq!(ahead.to(5).way, "ahead again");
        assert_eq!(ahead.to(5).to(6).way, "ahead");
        assert_eq!(ahead.to(1).way, "back again");
        assert_eq!(ahead.to(1).to(0).way, "back");
    }
}
