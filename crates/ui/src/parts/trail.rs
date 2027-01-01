use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Open,
    Replace,
    Back,
}

/// The way from one page to another, as places in the row of the visited pages.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub back: bool,
}

/// The visited pages up to the current one. The history of the router doesn't tell what comes before.
#[derive(Default)]
struct Pages(Vec<String>);

impl Pages {
    fn previous(&self) -> Option<&str> {
        let before = self.0.len().checked_sub(2)?;
        Some(&self.0[before])
    }

    /// Without a step the browser changed the page on its own. Opening or closing details stays on the
    /// same page, so there is nothing to tell about it.
    fn arrive(&mut self, page: &str, step: Option<Step>) -> Option<Move> {
        let Some(from) = self.0.len().checked_sub(1) else {
            self.0.push(page.into());
            return None;
        };
        let left = self.0[from].clone();
        if left == page {
            return None;
        }
        let earlier = self.0[..from].iter().rposition(|p| p == page);
        let step = match step {
            None if from > 0 && earlier == Some(from - 1) => Step::Back,
            None => Step::Open,
            Some(step) => step,
        };
        match step {
            Step::Open => self.0.push(page.into()),
            Step::Replace => self.0[from] = page.into(),
            Step::Back => {
                // Pressing Back twice can arrive as one change.
                self.0.truncate(earlier.map_or(from.max(1), |at| at + 1));
                let last = self.0.len() - 1;
                self.0[last] = page.into();
            }
        }
        (bare(&left) != bare(page)).then_some(Move {
            from,
            to: self.0.len() - 1,
            back: step == Step::Back,
        })
    }
}

/// The address without open details.
fn bare(page: &str) -> &str {
    page.split("?open=").next().unwrap_or_default()
}

/// Knows which page comes before the current one, see [`super::Link`].
#[derive(Clone, Default)]
pub struct Trail {
    pages: Rc<RefCell<Pages>>,
    step: Rc<RefCell<Option<Step>>>,
}

impl Trail {
    /// Call once inside the router, then report every address with [`Trail::arrive`].
    pub fn provide() -> Self {
        use_context_provider(Self::default)
    }

    /// Takes the current address and says how the page was reached if it is another one than before.
    pub fn arrive(&self, page: &str) -> Option<Move> {
        // The browser goes back a moment later. Until then the step waits.
        if self
            .pages
            .borrow()
            .0
            .last()
            .is_some_and(|last| last == page)
        {
            return None;
        }
        let step = self.step.take();
        self.pages.borrow_mut().arrive(page, step)
    }
}

fn mark(step: Step) {
    if let Some(trail) = try_consume_context::<Trail>() {
        trail.step.replace(Some(step));
    }
}

pub fn open_page(to: impl Into<String>) {
    mark(Step::Open);
    navigator().push(to.into());
}

pub fn replace_page(to: impl Into<String>) {
    mark(Step::Replace);
    navigator().replace(to.into());
}

pub fn go_back() {
    mark(Step::Back);
    navigator().go_back();
}

/// Leads to the page above. If that one was open before, this is the same as going back, so the page
/// stands where it was left. Otherwise it takes the place of this page, so that Back doesn't return.
pub fn go_up(to: impl Into<String>) {
    let to = to.into();
    let came_from = try_consume_context::<Trail>()
        .is_some_and(|trail| trail.pages.borrow().previous() == Some(&to));
    if came_from && navigator().can_go_back() {
        go_back();
    } else {
        replace_page(to);
    }
}

/// Goes back to wherever the person came from, or to `home` if the app started here.
pub fn leave_page(home: &str) {
    let previous = try_consume_context::<Trail>()
        .and_then(|trail| trail.pages.borrow().previous().map(str::to_string));
    go_up(previous.unwrap_or(home.into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moved(from: usize, to: usize, back: bool) -> Option<Move> {
        Some(Move { from, to, back })
    }

    #[test]
    fn a_page_opens_after_the_last_one_and_back_leads_to_the_one_before() {
        let mut pages = Pages::default();
        assert_eq!(pages.arrive("/stats", None), None);
        assert_eq!(
            pages.arrive("/playlists", Some(Step::Open)),
            moved(0, 1, false)
        );
        assert_eq!(
            pages.arrive("/playlists/night", Some(Step::Open)),
            moved(1, 2, false)
        );
        assert_eq!(pages.previous(), Some("/playlists"));
        assert_eq!(
            pages.arrive("/playlists", Some(Step::Back)),
            moved(2, 1, true)
        );
        assert_eq!(pages.previous(), Some("/stats"));
        // The page above takes the place of one that was opened from elsewhere.
        assert_eq!(
            pages.arrive("/friends", Some(Step::Replace)),
            moved(1, 1, false)
        );
        assert_eq!(pages.previous(), Some("/stats"));
    }

    #[test]
    fn details_belong_to_the_page_below_them() {
        let mut pages = Pages::default();
        pages.arrive("/stats", None);
        assert_eq!(pages.arrive("/stats?open=a", Some(Step::Open)), None);
        assert_eq!(
            pages.arrive("/history", Some(Step::Open)),
            moved(1, 2, false)
        );
        assert_eq!(
            pages.arrive("/stats?open=a", Some(Step::Back)),
            moved(2, 1, true)
        );
        assert_eq!(pages.arrive("/stats", Some(Step::Back)), None);
        assert_eq!(pages.previous(), None);
        assert_eq!(
            pages.arrive("/settings/legal", Some(Step::Open)),
            moved(0, 1, false)
        );
        assert_eq!(
            pages.arrive("/settings/legal?terms", Some(Step::Open)),
            moved(1, 2, false)
        );
    }

    /// Only the browser knows that its own button was used.
    #[test]
    fn an_arrival_at_the_page_before_counts_as_the_way_back() {
        let mut pages = Pages::default();
        for page in ["/stats", "/playlists", "/playlists/night"] {
            pages.arrive(page, Some(Step::Open));
        }
        assert_eq!(pages.arrive("/playlists", None), moved(2, 1, true));
        assert_eq!(pages.arrive("/playlists/night", None), moved(1, 2, false));
        // A link to the page before opens it once more.
        assert_eq!(
            pages.arrive("/playlists", Some(Step::Open)),
            moved(2, 3, false)
        );
        assert_eq!(pages.previous(), Some("/playlists/night"));
    }

    #[test]
    fn the_browser_can_lead_on_from_the_first_page() {
        let mut pages = Pages::default();
        pages.arrive("/stats", None);
        assert_eq!(pages.arrive("/playlists", None), moved(0, 1, false));
        assert_eq!(pages.previous(), Some("/stats"));
    }

    #[test]
    fn staying_on_a_page_changes_nothing() {
        let mut pages = Pages::default();
        pages.arrive("/stats", None);
        assert_eq!(pages.arrive("/stats", Some(Step::Open)), None);
        assert_eq!(pages.previous(), None);
        assert_eq!(pages.arrive("/stats", None), None);
        assert_eq!(pages.arrive("/stats", Some(Step::Back)), None);
        assert_eq!(pages.previous(), None);
    }
}
