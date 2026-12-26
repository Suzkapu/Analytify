use crate::{
    Added, Analysis, PlaylistsState, albums, analyse,
    arriving::{Arriving, count, use_arriving},
    artists,
    content::tracks,
    recently_added,
    state::{Order, STEP, Tab},
};
use analytify_core::{Date, Owner, Playlist, PlaylistSong, SourceError, Track, matches, ready};
use analytify_ui::{
    Bell, Chip, Choice, Collection, Cover, Feature, Icon, Language, Link, LoadState, Notice,
    Popover, SaveCopy, SearchField, Segmented, ShowMore, Status, Switch, Symbol, TabTitle,
    ViewMenu, use_load, use_ui,
};
use dioxus::prelude::*;
use std::rc::Rc;

/// One playlist with its songs, artists, albums and analysis.
///
/// Comparing and sharing belong to other features, so the caller decides what happens there.
#[component]
pub fn PlaylistScreen(
    id: String,
    oncompare: EventHandler<Playlist>,
    onshare: EventHandler<Playlist>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<PlaylistsState>();
    let mut current = use_signal(|| id.clone());
    if *current.peek() != id {
        current.set(id.clone());
    }
    use_hook(|| state.enter(Some(&id)));
    use_effect(move || state.enter(Some(&current())));
    let library = use_load(|| (), |source, ()| source.playlists());
    let Arriving { songs, beginning } = use_arriving(current);
    let can = ui.source.read().capabilities();

    let playlist = library
        .data
        .read()
        .as_ref()
        .map(|all| all.iter().find(|p| p.id == id).cloned());
    let filtered = use_memo(move || {
        let (data, beginning) = (songs.data.read(), beginning.read());
        let songs = data.as_ref().or(beginning.of(&current.read()));
        recently_added(songs.map_or(&[], Vec::as_slice), (state.added)())
    });
    let Some(playlist) = playlist else {
        return rsx! {
            LoadState { of: library }
        };
    };
    let Some(playlist) = playlist else {
        return rsx! {
            Notice {
                title: l.t("Diese Playlist gibt es hier nicht", "This playlist is not here"),
                text: l.t(
                    "Sie wurde gelöscht, oder du hast keinen Zugriff mehr.",
                    "It was deleted, or you no longer have access.",
                ),
                Link { class: "button primary", to: "/playlists", {l.t("Zu den Playlists", "Go to Playlists")} }
            }
        };
    };

    let name = l.playlist(&playlist);
    let complete = songs.data.read().as_ref().map(Vec::len);
    let begun = beginning.read().of(&playlist.id).map(Vec::len);
    let loaded = complete.or(begun);
    let count = count(complete, begun, playlist.count.map(|c| c as usize), l);
    let tab = (state.tab)();
    let mut tabs = vec![
        (Tab::Songs, "Songs".to_string()),
        (Tab::Artists, "Artists".to_string()),
        (Tab::Albums, l.t("Alben", "Albums").to_string()),
    ];
    if can.analysis {
        tabs.push((Tab::Analysis, l.t("Analyse", "Analysis").to_string()));
    }
    let locked = (songs.status)() == Status::Failed(SourceError::Denied) && loaded.is_none();
    let compared = playlist.clone();
    let shared = playlist.clone();

    rsx! {
        TabTitle { text: "{name} · Analytify" }
        Link { class: "text-link wide-only", to: "/playlists",
            Symbol { icon: Icon::Back }
            {l.t("Alle Playlists", "All playlists")}
        }
        header { class: "page-head playlist-head",
            Cover { art: playlist.art.clone(), name: name.clone(), url: playlist.url.clone() }
            div { class: "grow",
                h1 { "{name}" }
                small {
                    {l.owner(&playlist.owner)}
                    if let Some(count) = count {
                        " · {count}"
                    }
                }
            }
            div { class: "actions",
                if Feature::Compare.available(can) {
                    button { r#type: "button", onclick: move |_| oncompare.call(compared.clone()),
                        Symbol { icon: Icon::Compare }
                        {l.t("Vergleichen", "Compare")}
                    }
                }
                if can.online && playlist.owner == Owner::Me {
                    button { r#type: "button", onclick: move |_| onshare.call(shared.clone()),
                        Symbol { icon: Icon::Sharing }
                        {l.t("Teilen", "Share")}
                    }
                }
                SaveCopy {
                    name: name.clone(),
                    from: playlist.id.clone(),
                    // Half a list would look like the whole one in the copy.
                    count: complete.map_or(0, |_| filtered.read().0.len()),
                    songs: move |()| tracks(&filtered.read().0),
                }
                ViewMenu { feature: Feature::Playlists, widths: true }
                Bell { feature: Feature::Playlists }
            }
        }
        if locked {
            Notice {
                title: l.t("Spotify zeigt den Inhalt nicht", "Spotify keeps the content closed"),
                text: l.t(
                    "Sie ist privat, oder Spotify gibt sie nicht an andere Apps weiter, zum Beispiel weil sie von Spotify selbst stammt. In Spotify kannst du sie weiter hören.",
                    "It is private, or Spotify does not pass it on to other apps, for example because Spotify made it. You can still play it in Spotify itself.",
                ),
                if let Some(url) = &playlist.url {
                    a { class: "button", href: "{url}", target: "_blank", rel: "noopener",
                        Symbol { icon: Icon::External }
                        {l.t("In Spotify öffnen", "Open in Spotify")}
                    }
                }
            }
        } else {
            div { class: "toolbar",
                Segmented {
                    label: l.t("Inhalt", "Content"),
                    options: tabs,
                    value: tab,
                    onchange: move |tab| {
                        state.tab.set(tab);
                        state.shown.set(STEP);
                    },
                }
                AddedFilter {}
                if tab != Tab::Analysis {
                    OrderMenu { tab }
                }
                if matches!(tab, Tab::Artists | Tab::Analysis) {
                    div { class: "features-switch",
                        Switch {
                            label: l.t("Features mitzählen", "Include features"),
                            checked: (state.features)(),
                            onchange: move |on| state.features.set(on),
                        }
                    }
                }
                if tab != Tab::Analysis {
                    SearchField {
                        label: search_label(tab, l),
                        value: state.view().query,
                        oninput: move |text| {
                            state.change(|view| view.query = text);
                            state.shown.set(STEP);
                        },
                    }
                }
            }
            FilterNote { filtered, total: loaded.unwrap_or(0) }
            LoadState { of: songs }
            if loaded == Some(0) {
                Notice { title: l.t("Diese Playlist ist leer", "This playlist is empty") }
            } else if loaded.is_some() {
                match tab {
                    Tab::Songs => rsx! {
                        Songs { filtered }
                    },
                    Tab::Artists => rsx! {
                        Artists { filtered }
                    },
                    Tab::Albums => rsx! {
                        Albums { filtered }
                    },
                    Tab::Analysis => rsx! {
                        AnalysisView { filtered }
                    },
                }
            }
        }
    }
}

fn search_label(tab: Tab, l: Language) -> &'static str {
    match tab {
        Tab::Artists => l.t("Artist suchen", "Search artists"),
        Tab::Albums => l.t("Album oder Artist suchen", "Search albums or artists"),
        _ => l.t("Song oder Artist suchen", "Search songs or artists"),
    }
}

type Filtered = Memo<(Vec<PlaylistSong>, usize)>;

#[component]
fn FilterNote(filtered: Filtered, total: usize) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<PlaylistsState>();
    let text = match (state.added)() {
        Added::All => return rsx! {},
        Added::Latest(n) => match l {
            Language::De => format!("Zuletzt hinzugefügt: {n}"),
            Language::En => format!("Latest added: {n}"),
        },
        Added::Between(from, to) => format!(
            "{} {} – {}",
            l.t("Hinzugefügt", "Added"),
            l.full_day(from.min(to)),
            l.full_day(from.max(to))
        ),
    };
    let (songs, undated) = &*filtered.read();
    let count = match l {
        Language::De => format!("{} von {}", songs.len(), l.songs(total)),
        Language::En => format!("{} of {}", songs.len(), l.songs(total)),
    };
    let missing = l.count(
        *undated,
        ("Song ohne Datum fehlt", "Songs ohne Datum fehlen"),
        (
            "song without a date is left out",
            "songs without a date are left out",
        ),
    );
    rsx! {
        div { class: "actions",
            Chip {
                text,
                remove: l.t("Filter zurücksetzen", "Reset filter"),
                onremove: move |()| state.added.set(Added::All),
            }
            small {
                "{count}"
                if *undated > 0 {
                    " · {missing}"
                }
            }
        }
    }
}

/// Limits every tab to songs that were added recently or between two days.
#[component]
fn AddedFilter() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<PlaylistsState>();
    let open = use_signal(|| false);
    let added = (state.added)();
    let today = ui.source.read().today();
    let (from, to) = match added {
        Added::Between(from, to) => (from, to),
        _ => (today.plus_months(-3), today),
    };
    let kind = match added {
        Added::All => 0,
        Added::Latest(_) => 1,
        Added::Between(..) => 2,
    };
    rsx! {
        Popover {
            class: "start",
            title: l.t("Wann hinzugefügt?", "When was it added?"),
            icon: Icon::Calendar,
            text: l.t("Hinzugefügt", "Added"),
            badge: usize::from(added != Added::All),
            open,
            Segmented {
                label: l.t("Auswahl", "Selection"),
                options: vec![
                    (0, l.t("Alle", "All").to_string()),
                    (1, l.t("Neueste", "Latest").to_string()),
                    (2, l.t("Zeitraum", "Date range").to_string()),
                ],
                value: kind,
                onchange: move |kind| {
                    state
                        .added
                        .set(
                            match kind {
                                0 => Added::All,
                                1 => Added::Latest(25),
                                _ => Added::Between(from, to),
                            },
                        );
                },
            }
            if let Added::Latest(count) = added {
                label { class: "field",
                    {l.t("Wie viele Songs?", "How many songs?")}
                    input {
                        r#type: "number",
                        inputmode: "numeric",
                        min: "1",
                        value: "{count}",
                        oninput: move |event| {
                            if let Ok(count) = event.value().parse::<usize>() && count > 0 {
                                state.added.set(Added::Latest(count));
                            }
                        },
                    }
                }
            }
            if kind == 2 {
                label { class: "field",
                    {l.t("Von", "From")}
                    input {
                        r#type: "date",
                        value: "{from}",
                        max: "{today}",
                        oninput: move |event| {
                            if let Some(day) = Date::parse(&event.value()) {
                                state.added.set(Added::Between(day, to));
                            }
                        },
                    }
                }
                label { class: "field",
                    {l.t("Bis", "Until")}
                    input {
                        r#type: "date",
                        value: "{to}",
                        max: "{today}",
                        oninput: move |event| {
                            if let Some(day) = Date::parse(&event.value()) {
                                state.added.set(Added::Between(from, day));
                            }
                        },
                    }
                }
            }
        }
    }
}

fn order_name(order: Order, tab: Tab, l: Language) -> &'static str {
    match (order, tab) {
        (Order::Usual, Tab::Songs) => l.t("Wie in der Playlist", "Playlist order"),
        (Order::Usual, _) => l.t("Meiste Songs", "Most songs"),
        (Order::Name, _) => "Name",
        (Order::NewestAdded, _) => l.t("Neu hinzugefügt", "Recently added"),
    }
}

#[component]
fn OrderMenu(tab: Tab) -> Element {
    let l = use_ui().language();
    let state = use_context::<PlaylistsState>();
    let mut open = use_signal(|| false);
    let order = state.view().order;
    let options: &[Order] = match tab {
        Tab::Songs => &[Order::Usual, Order::Name, Order::NewestAdded],
        _ => &[Order::Usual, Order::Name],
    };
    rsx! {
        Popover {
            class: "start",
            title: l.t("Sortieren", "Sort"),
            icon: Icon::Down,
            text: order_name(order, tab, l),
            open,
            div {
                for option in options.iter().copied() {
                    Choice {
                        key: "{option:?}",
                        chosen: option == order,
                        onclick: move |()| {
                            state.change(|view| view.order = option);
                            open.set(false);
                        },
                        {order_name(option, tab, l)}
                    }
                }
            }
        }
    }
}

#[component]
fn NoMatches() -> Element {
    let l = use_ui().language();
    let state = use_context::<PlaylistsState>();
    rsx! {
        Notice { title: l.t("Keine Treffer", "No matches"),
            if !state.view().query.is_empty() {
                button { r#type: "button", onclick: move |_| state.change(|view| view.query.clear()),
                    {l.t("Suche leeren", "Clear search")}
                }
            }
        }
    }
}

#[component]
fn Songs(filtered: Filtered) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<PlaylistsState>();
    let view = state.view();
    let data = filtered.read();
    let mut found: Vec<_> = data
        .0
        .iter()
        .enumerate()
        .filter(|(_, s)| matches(&view.query, &[&s.track.title, &s.track.artist_names()]))
        .collect();
    match view.order {
        Order::Usual => {}
        Order::Name => found.sort_by_cached_key(|(_, s)| s.track.title.to_lowercase()),
        Order::NewestAdded => found.sort_by_key(|(_, s)| std::cmp::Reverse(s.added)),
    }
    if found.is_empty() {
        return rsx! {
            NoMatches {}
        };
    }
    let total = found.len();
    rsx! {
        Collection { feature: Feature::Playlists, class: "contents",
            for (index , song) in found.into_iter().take((state.shown)()) {
                {
                    // The same song can be in a playlist twice, so its place is part of the key.
                    let key = format!("{index}-{}", song.track.id);
                    let open = view.open.as_ref() == Some(&key);
                    let track = &song.track;
                    rsx! {
                        li {
                            key: "{key}",
                            class: "item wide",
                            class: if open { "active" },
                            Cover {
                                art: track.album.art.clone(),
                                name: track.title.clone(),
                                url: track.url.clone(),
                            }
                            button {
                                class: "entry",
                                r#type: "button",
                                "aria-expanded": open,
                                onclick: {
                                    let key = key.clone();
                                    move |_| state.toggle(&key)
                                },
                                strong { "{track.title}" }
                                small { {track.artist_names()} }
                                small { class: "quiet", "{track.album.title}" }
                            }
                            if open {
                                dl { class: "facts expanded",
                                    dt { {l.t("Länge", "Length")} }
                                    dd { {l.duration(track.seconds)} }
                                    dt { {l.t("Erschienen", "Released")} }
                                    dd { {day_or_unknown(track.album.released, l)} }
                                    dt { {l.t("Hinzugefügt", "Added")} }
                                    dd { {day_or_unknown(song.added, l)} }
                                    dt { "Explicit" }
                                    dd { {if track.explicit { l.t("Ja", "Yes") } else { l.t("Nein", "No") }} }
                                }
                            }
                        }
                    }
                }
            }
        }
        ShowMore {
            shown: (state.shown)().min(total),
            total,
            onmore: move |()| state.shown += STEP,
        }
    }
}

fn day_or_unknown(date: Option<Date>, l: Language) -> String {
    date.map_or(l.t("unbekannt", "unknown").to_string(), |d| l.full_day(d))
}

/// The songs behind a number, shown below an artist or an album.
#[component]
fn SongLines(songs: Vec<PlaylistSong>) -> Element {
    let l = use_ui().language();
    rsx! {
        ul { class: "song-lines",
            for (index , song) in songs.into_iter().enumerate() {
                li { key: "{index}",
                    span { class: "grow",
                        strong { "{song.track.title}" }
                        small { {song.track.artist_names()} }
                    }
                    small { class: "numbers", {l.duration(song.track.seconds)} }
                }
            }
        }
    }
}

#[component]
fn Artists(filtered: Filtered) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<PlaylistsState>();
    let groups = use_memo(move || artists(&filtered.read().0, (state.features)()));
    let view = state.view();
    let mut found = groups.read().clone();
    found.retain(|g| matches(&view.query, &[&g.artist.name]));
    found.sort_by_cached_key(|g| {
        let name = g.artist.name.to_lowercase();
        match view.order {
            Order::Name => (0, name),
            _ => (usize::MAX - g.songs.len(), name),
        }
    });
    if found.is_empty() {
        return rsx! {
            NoMatches {}
        };
    }
    let total = found.len();
    rsx! {
        Collection { feature: Feature::Playlists, class: "contents",
            for group in found.into_iter().take((state.shown)()) {
                {
                    let id = group.artist.id.clone();
                    let open = view.open.as_ref() == Some(&id);
                    rsx! {
                        li {
                            key: "{id}",
                            class: "item wide",
                            class: if open { "active" },
                            // Playlists only name their artists, a picture would need more requests.
                            Cover {
                                art: analytify_core::Art::from_text(&group.artist.name),
                                name: group.artist.name.clone(),
                                url: None,
                                round: true,
                            }
                            button {
                                class: "entry",
                                r#type: "button",
                                "aria-expanded": open,
                                onclick: move |_| state.toggle(&id),
                                strong { "{group.artist.name}" }
                                small { {l.songs(group.songs.len())} }
                            }
                            if open {
                                div { class: "expanded", SongLines { songs: group.songs } }
                            }
                        }
                    }
                }
            }
        }
        ShowMore {
            shown: (state.shown)().min(total),
            total,
            onmore: move |()| state.shown += STEP,
        }
    }
}

#[component]
fn Albums(filtered: Filtered) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<PlaylistsState>();
    let groups = use_memo(move || albums(&filtered.read().0));
    let view = state.view();
    let mut found = groups.read().clone();
    found.retain(|g| matches(&view.query, &[&g.album.title, &g.album.artist]));
    found.sort_by_cached_key(|g| {
        let title = g.album.title.to_lowercase();
        match view.order {
            Order::Name => (0, title),
            _ => (usize::MAX - g.songs.len(), title),
        }
    });
    if found.is_empty() {
        return rsx! {
            NoMatches {}
        };
    }
    let total = found.len();
    rsx! {
        Collection { feature: Feature::Playlists, class: "contents",
            for group in found.into_iter().take((state.shown)()) {
                {
                    let album = group.album.clone();
                    let id = album.id.clone();
                    let open = view.open.as_ref() == Some(&id);
                    // Files from someone's computer often have none.
                    let title = match album.title.as_str() {
                        "" => l.t("Ohne Album", "No album"),
                        title => title,
                    };
                    rsx! {
                        li {
                            key: "{id}",
                            class: "item wide",
                            class: if open { "active" },
                            Cover {
                                art: album.art.clone(),
                                name: title.to_string(),
                                url: album.url.clone(),
                            }
                            button {
                                class: "entry",
                                r#type: "button",
                                "aria-expanded": open,
                                onclick: move |_| state.toggle(&id),
                                strong { "{title}" }
                                small { "{album.artist}" }
                                small { class: "quiet", {l.songs(group.songs.len())} }
                            }
                            if open {
                                div { class: "expanded stack tight",
                                    AlbumFacts { album: album.clone(), here: group.songs.len() }
                                    SongLines { songs: group.songs }
                                    if let Some(url) = &album.url {
                                        a { class: "text-link", href: "{url}", target: "_blank", rel: "noopener",
                                            {l.t("Ganzes Album in Spotify", "Full album in Spotify")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        ShowMore {
            shown: (state.shown)().min(total),
            total,
            onmore: move |()| state.shown += STEP,
        }
    }
}

/// Keeps “in this playlist” and “liked” apart: 3 songs here can go with 7 liked out of 12.
#[component]
fn AlbumFacts(album: Rc<analytify_core::Album>, here: usize) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let can = ui.source.read().capabilities();
    let liked = use_load(
        move || can.analysis,
        |source, wanted| {
            if !*wanted {
                return ready(Err(SourceError::Unsupported));
            }
            let source = source.clone();
            Box::pin(async move {
                let library = source.playlists().await?;
                match library.iter().find(|p| p.favourites) {
                    Some(favourites) => source.playlist_songs(&favourites.id).await,
                    None => Err(SourceError::Unsupported),
                }
            })
        },
    );
    let liked = liked.data.read().as_ref().map(|songs| {
        let on_album = songs.iter().filter(|s| s.track.album.id == album.id);
        on_album.count()
    });
    rsx! {
        dl { class: "facts",
            dt { {l.t("In dieser Playlist", "In this playlist")} }
            dd { "{here}" }
            if let Some(liked) = liked {
                dt { {l.t("In deinen Lieblingssongs", "In your favourite tracks")} }
                dd { "{liked}" }
            }
            if let Some(total) = album.total {
                dt { {l.t("Auf dem Album", "On the album")} }
                dd { "{total}" }
            }
            dt { {l.t("Erschienen", "Released")} }
            dd { {day_or_unknown(album.released, l)} }
        }
    }
}

#[component]
fn AnalysisView(filtered: Filtered) -> Element {
    let l = use_ui().language();
    let state = use_context::<PlaylistsState>();
    let analysis = use_memo(move || analyse(&filtered.read().0, (state.features)()));
    let a: &Analysis = &analysis.read();
    let unknown = || l.t("nicht verfügbar", "unavailable").to_string();
    let numbers = [
        ("Songs", l.number(a.songs)),
        ("Artists", l.number(a.artists)),
        (l.t("Alben", "Albums"), l.number(a.albums)),
        (l.t("Gesamtlänge", "Total length"), l.duration(a.seconds)),
        (
            l.t("Explicit-Songs", "Explicit songs"),
            l.number(a.explicit),
        ),
        (
            l.t("Ø Songlänge", "Average length"),
            a.average_seconds.map_or_else(unknown, |s| l.duration(s)),
        ),
    ];
    let dated = |t: &Track| day_or_unknown(t.album.released, l);
    let timed = |t: &Track| l.duration(t.seconds);
    let records = [
        (
            l.t("Ältester Song", "Oldest song"),
            a.oldest.as_ref().map(|t| (t.clone(), dated(t))),
        ),
        (
            l.t("Neuester Song", "Newest song"),
            a.newest.as_ref().map(|t| (t.clone(), dated(t))),
        ),
        (
            l.t("Kürzester Song", "Shortest song"),
            a.shortest.as_ref().map(|t| (t.clone(), timed(t))),
        ),
        (
            l.t("Längster Song", "Longest song"),
            a.longest.as_ref().map(|t| (t.clone(), timed(t))),
        ),
    ];
    let tops = [
        (l.t("Häufigste Artists", "Top artists"), &a.top_artists),
        (l.t("Häufigste Alben", "Top albums"), &a.top_albums),
    ];
    rsx! {
        dl { class: "panel numbers-grid",
            for (label , value) in numbers {
                div { key: "{label}",
                    dt { "{label}" }
                    dd { "{value}" }
                }
            }
        }
        div { class: "pair",
            for (label , counts) in tops {
                section { key: "{label}", class: "stack tight",
                    h2 { "{label}" }
                    ol { class: "bars",
                        for (index , (name , count)) in counts.iter().enumerate() {
                            li { key: "{index}",
                                span { class: "line between",
                                    span { "{name}" }
                                    strong { class: "numbers", "{count}" }
                                }
                                span { class: "count-bar", "aria-hidden": "true",
                                    span { style: "width:{*count as f64 / counts[0].1 as f64 * 100.0}%" }
                                }
                            }
                        }
                    }
                }
            }
        }
        ul { class: "records",
            for (label , record) in records {
                li { key: "{label}", class: "record",
                    if let Some((track , value)) = record {
                        Cover {
                            art: track.album.art.clone(),
                            name: track.title.clone(),
                            url: track.url.clone(),
                        }
                        span { class: "grow",
                            small { "{label}" }
                            strong { "{track.title}" }
                            span { "{value}" }
                        }
                    } else {
                        span { class: "grow",
                            small { "{label}" }
                            span { {unknown()} }
                        }
                    }
                }
            }
        }
    }
}
