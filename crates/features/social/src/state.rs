use crate::{Item, Social};
use dioxus::prelude::*;

/// What the share form starts with.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Draft {
    pub person: Option<String>,
    pub item: Option<Item>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SocialState {
    pub social: Signal<Social>,
    pub(crate) sharing: Signal<Option<Draft>>,
    pub(crate) requesting: Signal<Option<Draft>>,
    pub(crate) query: Signal<String>,
    pub(crate) open_friend: Signal<Option<String>>,
}

impl SocialState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            social: Signal::new(Social::default()),
            sharing: Signal::new(None),
            requesting: Signal::new(None),
            query: Signal::new(String::new()),
            open_friend: Signal::new(None),
        })
    }

    pub fn load(mut self, social: Social) {
        self.social.set(social);
        self.sharing.set(None);
        self.requesting.set(None);
        self.query.set(String::new());
        self.open_friend.set(None);
    }

    /// Opens the share form for something that was chosen on another screen.
    pub fn share(mut self, item: Item) {
        self.sharing.set(Some(Draft {
            person: None,
            item: Some(item),
        }));
    }

    pub(crate) fn share_with(mut self, person: &str) {
        self.sharing.set(Some(Draft {
            person: Some(person.to_owned()),
            item: None,
        }));
    }
}
