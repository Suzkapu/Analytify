use crate::{Ownership, PlaylistsState, Sort, arrange};
use analytify_core::Playlist;
use analytify_ui::{
    Check, Chip, Collection, Cover, Feature, Icon, Language, LoadState, Notice, PageHead, Popover,
    SearchField, Segmented, Steps, Symbol, shift, use_load, use_ui,
};
use dioxus::prelude::*;

fn ownership(o: Ownership, l: Language) -> &'static str {
    match o {
        Ownership::Mine => l.t("Von mir", "Mine"),
        Ownership::Saved => l.t("Von anderen gespeichert", "Saved from others"),
        Ownership::Shared => l.t("Mit mir geteilt", "Shared with me"),
    }
}

fn sort_name(sort: Sort, l: Language) -> &'static str {
    match sort {
        Sort::Custom => l.t("Eigene Reihenfolge", "Custom order"),
        Sort::Name => "Name",
        Sort::Count => l.t("Anzahl Songs", "Song count"),
    }
}

#[component]
pub fn LibraryScreen() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<PlaylistsState>();
    let playlists = use_load(|| (), |source, ()| source.playlists());
    let mut prefs = ui.prefs;
    let mut filter = use_signal(|| false);
    let sorting = use_signal(|| false);
    let mut arranging = use_signal(|| false);
    let data = playlists.data.read();
    let all: &[Playlist] = data.as_deref().unwrap_or_default();
    let owners = (state.owners)();
    let query = (state.query)();
    let sort = (state.sort)();
    let descending = (state.descending)();
    let filtered = !owners.is_empty() || !query.trim().is_empty();
    let found = arrange(
        all,
        &query,
        &owners,
        sort,
        descending,
        &prefs.read().playlist_order,
    );
    let note = data.is_some().then(|| {
        let total = l.count(
            all.len(),
            ("Playlist", "Playlists"),
            ("playlist", "playlists"),
        );
        match (filtered, l) {
            (false, _) => total,
            (true, Language::De) => format!("{} von {total}", found.len()),
            (true, Language::En) => format!("{} of {total}", found.len()),
        }
    });
    // Moving entries only makes sense while the whole list is visible in its own order.
    let movable = arranging() && sort == Sort::Custom && !filtered;
    let ids: Vec<_> = found.iter().map(|p| p.id.clone()).collect();
    let fixed = found.iter().filter(|p| p.favourites).count();
    let last = found.len();
    let mut move_entry = move |index: usize, down: bool, mut ids: Vec<String>| {
        let before = prefs.peek().playlist_order.clone();
        shift(&mut ids, index, down);
        prefs.write().playlist_order = ids;
        ui.say_with_undo(
            l.t("Reihenfolge geändert", "Order changed"),
            Callback::new(move |()| prefs.write().playlist_order = before.clone()),
        );
    };

    rsx! {
        PageHead { feature: Feature::Playlists, note: note.unwrap_or_default(),
            button { r#type: "button", onclick: move |_| playlists.retry(),
                Symbol { icon: Icon::Refresh }
                {l.t("Aktualisieren", "Refresh")}
            }
        }
        div { class: "toolbar",
            Popover {
                class: "start",
                title: l.t("Wem gehört die Playlist?", "Whose playlist is it?"),
                icon: Icon::User,
                text: "Filter",
                badge: owners.len(),
                open: filter,
                div {
                    for owner in Ownership::ALL {
                        Check {
                            key: "{owner:?}",
                            checked: owners.contains(&owner),
                            onclick: move |()| {
                                let mut owners = state.owners.write();
                                match owners.iter().position(|o| *o == owner) {
                                    Some(at) => {
                                        owners.remove(at);
                                    }
                                    None => owners.push(owner),
                                }
                            },
                            {ownership(owner, l)}
                        }
                    }
                }
                button { r#type: "button", class: "primary", onclick: move |_| filter.set(false),
                    {l.t("Fertig", "Done")}
                }
            }
            Popover {
                class: "start",
                title: l.t("Sortieren", "Sort"),
                icon: if descending && sort != Sort::Custom { Icon::Down } else { Icon::Up },
                text: sort_name(sort, l),
                open: sorting,
                div {
                    for option in [Sort::Custom, Sort::Name, Sort::Count] {
                        Check {
                            key: "{option:?}",
                            checked: option == sort,
                            onclick: move |()| state.sort.set(option),
                            {sort_name(option, l)}
                        }
                    }
                }
                if sort == Sort::Custom {
                    button {
                        r#type: "button",
                        disabled: filtered,
                        "aria-pressed": arranging(),
                        onclick: move |_| arranging.toggle(),
                        if arranging() {
                            {l.t("Reihenfolge fertig", "Finish arranging")}
                        } else {
                            {l.t("Reihenfolge ändern", "Change the order")}
                        }
                    }
                    if filtered {
                        p { class: "note",
                            {l.t("Entferne zuerst Suche und Filter.", "Clear search and filters first.")}
                        }
                    }
                } else {
                    Segmented {
                        label: l.t("Richtung", "Direction"),
                        options: vec![
                            (false, l.t("Aufsteigend", "Ascending").to_string()),
                            (true, l.t("Absteigend", "Descending").to_string()),
                        ],
                        value: descending,
                        onchange: move |down| state.descending.set(down),
                    }
                }
            }
            for owner in owners.iter().copied() {
                Chip {
                    key: "{owner:?}",
                    text: ownership(owner, l),
                    remove: l.t("Filter entfernen", "Remove filter"),
                    onremove: move |()| state.owners.write().retain(|o| *o != owner),
                }
            }
            if movable {
                button { class: "primary", r#type: "button", onclick: move |_| arranging.set(false),
                    {l.t("Reihenfolge fertig", "Finish arranging")}
                }
            }
            SearchField {
                label: l.t("Playlist suchen", "Search playlists"),
                value: query,
                oninput: move |text| state.query.set(text),
            }
        }
        LoadState { of: playlists }
        if data.is_some() && found.is_empty() {
            Notice {
                title: if filtered {
                    l.t("Keine Playlist passt dazu", "No playlist matches")
                } else {
                    l.t("Noch keine Playlists", "No playlists yet")
                },
                if filtered {
                    button { r#type: "button", onclick: move |_| state.show_everything(),
                        {l.t("Alle Playlists zeigen", "Show all playlists")}
                    }
                }
            }
        }
        Collection { feature: Feature::Playlists,
            for (index , playlist) in found.into_iter().enumerate() {
                li { key: "{playlist.id}", class: "item",
                    Cover {
                        art: playlist.art.clone(),
                        name: l.playlist(&playlist),
                        url: playlist.url.clone(),
                    }
                    Link { class: "entry", to: "/playlists/{playlist.id}",
                        strong { {l.playlist(&playlist)} }
                        small { {l.owner(&playlist.owner)} }
                    }
                    span { class: "aside",
                        if playlist.favourites {
                            span { class: "accent", title: l.t("Immer oben", "Always on top"),
                                Symbol { icon: Icon::Pin }
                            }
                        }
                        small { class: "numbers",
                            match playlist.count {
                                Some(count) => l.songs(count as usize),
                                None => l.t("Anzahl unbekannt", "Count unknown").to_string(),
                            }
                        }
                        if movable && !playlist.favourites {
                            Steps {
                                name: l.playlist(&playlist),
                                up: l.t("nach vorne", "move up"),
                                down: l.t("nach hinten", "move down"),
                                first: index == fixed,
                                last: index + 1 == last,
                                onmove: {
                                    let ids = ids.clone();
                                    move |down| move_entry(index, down, ids.clone())
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
