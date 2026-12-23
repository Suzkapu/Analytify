use crate::{Feature, Language};

/// Something a feature could notify about. The key is saved, so never rename one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub key: &'static str,
    de: &'static str,
    en: &'static str,
}

impl Event {
    pub fn name(self, l: Language) -> &'static str {
        l.t(self.de, self.en)
    }
}

const fn event(key: &'static str, de: &'static str, en: &'static str) -> Event {
    Event { key, de, en }
}

/// The events of a feature, as listed in docs/reference/notifications.md.
pub fn events(feature: Feature) -> &'static [Event] {
    const COLLECTION: &[Event] = &[
        event(
            "stats.failed",
            "Erfassung fehlgeschlagen",
            "Collection failed",
        ),
        event(
            "stats.reconnect",
            "Spotify neu verbinden",
            "Spotify needs reconnecting",
        ),
    ];
    const PLAYLISTS: &[Event] = &[event(
        "playlists.copy",
        "Kopie konnte nicht aktualisiert werden",
        "A copy could not update",
    )];
    const COMPARE: &[Event] = &[
        event("compare.invitation", "Einladung", "Invitation"),
        event("compare.changed", "Auswahl geändert", "Selection changed"),
        event("compare.ready", "Ergebnis fertig", "Result ready"),
    ];
    const FRIENDS: &[Event] = &[
        event("friends.request", "Neue Anfrage", "New request"),
        event("friends.accepted", "Anfrage angenommen", "Request accepted"),
    ];
    const SHARING: &[Event] = &[
        event("sharing.invitation", "Neue Freigabe", "New invitation"),
        event("sharing.request", "Zugriff angefragt", "Access requested"),
        event("sharing.ended", "Zugriff beendet", "Access ended"),
    ];
    const LEAGUE: &[Event] = &[
        event("league.invitation", "Einladung", "Invitation"),
        event("league.round", "Neue Runde", "New round"),
        event("league.reminder", "Erinnerung an den Pick", "Pick reminder"),
        event("league.results", "Ergebnisse", "Results"),
    ];
    match feature {
        Feature::Stats | Feature::History => COLLECTION,
        Feature::Playlists => PLAYLISTS,
        Feature::Compare => COMPARE,
        Feature::Friends => FRIENDS,
        Feature::Sharing => SHARING,
        Feature::League => LEAGUE,
    }
}
