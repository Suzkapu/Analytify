//! The only file in here that knows Spotify.

use crate::{Keep, Provider, office::local};
use analytify_core::{Account, MusicSource, Pending};
use analytify_spotify::{Addresses, Clock, Grant, Unattended, whose};
use std::rc::Rc;

pub struct Spotify(Addresses);

impl Spotify {
    /// With an address it asks a stand-in on this computer. `None` if that is somewhere else.
    pub fn new(stand_in: Option<&str>) -> Option<Self> {
        let addresses = stand_in.map_or(Some(Addresses::default()), Addresses::on_this_computer);
        addresses.map(Self)
    }
}

impl Provider for Spotify {
    fn whose(&self, access: String) -> Pending<Account> {
        let addresses = self.0.clone();
        Box::pin(async move { whose(&addresses, &access).await })
    }

    fn source(&self, grant: String, keep: Keep) -> Option<Rc<dyn MusicSource>> {
        let grant: Grant = serde_json::from_str(&grant).ok()?;
        let clock = Clock {
            now: crate::here,
            local,
        };
        let keep = Rc::new(move |grant: Grant| {
            keep(serde_json::to_string(&grant).expect("a grant always becomes JSON"))
        });
        let source = Unattended::new(self.0.clone(), clock, grant, keep);
        Some(Rc::new(source))
    }
}
