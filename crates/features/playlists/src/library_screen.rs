use crate::{Arrangement, Ownership, PlaylistsState, Sort, arrange};
use analytify_core::Playlist;
use analytify_ui::{
    Check, Chip, Choice, Collection, Cover, Feature, Icon, Language, Link, LoadState, Notice,
    PageHead, Popover, RefreshButton, SearchField, Steps, Symbol, shift, use_load, use_ui,
};
use dioxus::prelude::*;

fn ownership(o: Ownership, l: Language) -> &'static str {
    match o {
        Ownership::Mine => l.t("Meine Playlists", "My playlists"),
        Ownership::Saved => l.t("Von anderen gespeichert", "Saved from others"),
        Ownership::Shared => l.t("Mit mir geteilt", "Shared with me"),
    }
}

/// The full name inside the menu.
fn arrangement_name(a: Arrangement, l: Language) -> String {
    match a.sort {
        Sort::Custom => l.t("Eigene Reihenfolge", "Custom order").to_string(),
        Sort::Name => format!("Name {}", a.short(l)),
        Sort::Count => a.short(l).to_string(),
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
    let mut sorting = use_signal(|| false);
    let mut arranging = use_signal(|| false);
    let data = playlists.data.read();
    let all: &[Playlist] = data.as_deref().unwrap_or_default();
    let owners = (state.owners)();
    let query = (state.query)();
    let arrangement = (state.arrangement)();
    let Arrangement { sort, descending } = arrangement;
    let filtered = !owners.is_empty() || !query.trim().is_empty();
    let found = arrange(
        all,
        &query,
        &owners,
        sort,
        descending,
        &prefs.read().playlist_order,
    );
    let (liked, found): (Vec<_>, Vec<_>) = found.into_iter().partition(|p| p.favourites);
    let nothing = data.is_some() && liked.is_empty() && found.is_empty();
    let count = data.is_some().then(|| {
        let playlists = all.iter().filter(|p| !p.favourites).count();
        let total = l.count(
            playlists,
            ("Playlist", "Playlists"),
            ("playlist", "playlists"),
        );
        match (filtered, l) {
            (false, _) => total,
            (true, Language::De) => format!("{} von {playlists}", found.len()),
            (true, Language::En) => format!("{} of {playlists}", found.len()),
        }
    });
    let filter_name = match owners[..] {
        [] => l.t("Alle Playlists", "All playlists").to_string(),
        [owner] => ownership(owner, l).to_string(),
        _ => l.count(owners.len(), ("Filter", "Filter"), ("filter", "filters")),
    };
    // Moving entries only makes sense while the whole list is visible in its own order.
    let movable = arranging() && sort == Sort::Custom && !filtered;
    let ids: Vec<_> = found.iter().map(|p| p.id.clone()).collect();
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
        PageHead { feature: Feature::Playlists,
            RefreshButton { onclick: move |()| playlists.retry() }
        }
        for playlist in liked {
            Link { key: "{playlist.id}", class: "liked panel", to: "/playlists/{playlist.id}",
                span { class: "liked-mark", Symbol { icon: Icon::Heart } }
                strong { class: "grow", {l.playlist(&playlist)} }
                if let Some(count) = playlist.count {
                    small { class: "numbers", {l.songs(count as usize)} }
                }
                Symbol { icon: Icon::Forward }
            }
        }
        div { class: "controls",
            div { class: "toolbar library-bar",
                Popover {
                    class: "start",
                    title: l.t("Wem gehört die Playlist?", "Whose playlist is it?"),
                    icon: Icon::Down,
                    text: filter_name,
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
                small { class: "grow numbers", role: "status", {count.unwrap_or_default()} }
                if movable {
                    button { class: "primary", r#type: "button", onclick: move |_| arranging.set(false),
                        {l.t("Reihenfolge fertig", "Finish arranging")}
                    }
                }
                Popover {
                    class: "start",
                    title: l.t("Sortieren nach", "Sort by"),
                    icon: Icon::Sort,
                    text: arrangement.short(l),
                    open: sorting,
                    div {
                        for option in Arrangement::ALL {
                            Choice {
                                key: "{option:?}",
                                chosen: option == arrangement,
                                onclick: move |()| {
                                    sorting.set(false);
                                    if option == arrangement {
                                        return;
                                    }
                                    state.arrangement.set(option);
                                    ui.say_with_undo(
                                        l.t("Sortierung geändert", "Order changed"),
                                        Callback::new(move |()| state.arrangement.set(arrangement)),
                                    );
                                },
                                {arrangement_name(option, l)}
                            }
                        }
                    }
                    if sort == Sort::Custom {
                        button {
                            r#type: "button",
                            disabled: filtered,
                            "aria-pressed": arranging(),
                            onclick: move |_| {
                                arranging.toggle();
                                sorting.set(false);
                            },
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
                    }
                }
            }
            SearchField {
                label: l.t("Playlist suchen", "Search playlists"),
                value: query,
                oninput: move |text| state.query.set(text),
                for owner in owners.iter().copied() {
                    Chip {
                        key: "{owner:?}",
                        text: ownership(owner, l),
                        remove: l.t("Filter entfernen", "Remove filter"),
                        onremove: move |()| state.owners.write().retain(|o| *o != owner),
                    }
                }
            }
        }
        LoadState { of: playlists }
        if nothing {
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
        if last > 0 {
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
                        small { class: "numbers",
                            match playlist.count {
                                Some(count) => l.songs(count as usize),
                                None => l.t("Anzahl unbekannt", "Count unknown").to_string(),
                            }
                        }
                        if movable {
                            Steps {
                                name: l.playlist(&playlist),
                                up: l.t("nach vorne", "move up"),
                                down: l.t("nach hinten", "move down"),
                                first: index == 0,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners_are_named_from_the_view_of_the_listener() {
        let names = Ownership::ALL.map(|o| ownership(o, Language::En));
        assert_eq!(
            names,
            ["My playlists", "Saved from others", "Shared with me"]
        );
    }

    #[test]
    fn the_menu_names_every_order_in_full() {
        let names = Arrangement::ALL.map(|a| arrangement_name(a, Language::En));
        assert_eq!(
            names,
            [
                "Custom order",
                "Name A–Z",
                "Name Z–A",
                "Most songs",
                "Fewest songs"
            ]
        );
    }
}
