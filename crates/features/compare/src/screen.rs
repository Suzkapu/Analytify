use crate::{
    Combined, Entry, Mode, Region, Room, combine,
    group_screen::Group,
    pick::PickPlaylist,
    room::Member,
    venn::{Venn, region_name},
};
use analytify_core::{Playlist, PlaylistSong, ready};
use analytify_ui::{
    Check, Collection, Cover, Feature, Icon, LoadState, Loaded, Notice, PageHead, SaveCopy,
    Segmented, ShowMore, Symbol, use_load, use_ui,
};
use dioxus::prelude::*;
use std::collections::BTreeSet;

const STEP: usize = 80;

#[derive(Clone, Copy, PartialEq)]
pub struct CompareState {
    pub(crate) group: Signal<bool>,
    sides: Signal<[Option<Playlist>; 2]>,
    region: Signal<Region>,
    /// IDs of a manual selection that was applied.
    manual: Signal<Option<BTreeSet<String>>>,
    /// IDs of the selection that is being edited.
    draft: Signal<Option<BTreeSet<String>>>,
    shown: Signal<usize>,
    pub(crate) room: Signal<Option<Room>>,
    pub(crate) own_playlists: Signal<BTreeSet<String>>,
    pub(crate) guests: Signal<Vec<Member>>,
}

impl CompareState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            group: Signal::new(false),
            sides: Signal::new([None, None]),
            region: Signal::new(Region::default()),
            manual: Signal::new(None),
            draft: Signal::new(None),
            shown: Signal::new(STEP),
            room: Signal::new(None),
            own_playlists: Signal::new(BTreeSet::new()),
            guests: Signal::new(Vec::new()),
        })
    }

    /// Starts over. `guests` are the people a sample room can be opened with.
    pub fn load(mut self, guests: Vec<Member>) {
        self.guests.set(guests);
        self.group.set(false);
        self.room.set(None);
        self.own_playlists.set(BTreeSet::new());
        self.sides.set([None, None]);
        self.forget_selection();
    }

    /// Opens the comparison with one playlist already in place.
    pub fn start_with(mut self, playlist: Playlist) {
        self.group.set(false);
        self.sides.set([Some(playlist), None]);
        self.forget_selection();
    }

    /// A manual selection only fits the two playlists it was made from.
    fn forget_selection(mut self) {
        self.region.set(Region::default());
        self.manual.set(None);
        self.draft.set(None);
        self.shown.set(STEP);
    }

    pub(crate) fn open_room(mut self, mode: Mode, me: &str) {
        let mut members = vec![Member {
            name: me.to_owned(),
            state: crate::MemberState::Choosing,
            songs: Vec::new(),
        }];
        members.extend(self.guests.peek().iter().cloned());
        self.own_playlists.set(BTreeSet::new());
        self.room.set(Some(Room::new(mode, members)));
    }
}

#[component]
pub fn CompareScreen() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<CompareState>();
    let can = ui.source.read().capabilities();
    let group = (state.group)();
    rsx! {
        PageHead { feature: Feature::Compare }
        if can.online {
            Segmented {
                label: l.t("Mit wem?", "With whom?"),
                options: vec![
                    (false, l.t("Alleine", "On your own").to_string()),
                    (true, l.t("Mit anderen", "With others").to_string()),
                ],
                value: group,
                line: true,
                onchange: move |group| state.group.set(group),
            }
        }
        if group {
            Group {}
        } else {
            Solo {}
        }
    }
}

fn side(state: CompareState, index: usize) -> Loaded<Vec<PlaylistSong>> {
    use_load(
        move || state.sides.read()[index].as_ref().map(|p| p.id.clone()),
        |source, id| match id {
            Some(id) => source.playlist_songs(id),
            None => ready(Ok(Vec::new())),
        },
    )
}

#[component]
fn Solo() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<CompareState>();
    let mut picking = use_signal(|| None::<usize>);
    let first = side(state, 0);
    let second = side(state, 1);
    let combined = use_memo(move || {
        let (first, second) = (first.data.read(), second.data.read());
        match (&*first, &*second) {
            (Some(first), Some(second)) => combine(first, second),
            _ => Combined::default(),
        }
    });
    let sides = (state.sides)();
    let complete = sides.iter().all(Option::is_some);
    let loaded = first.data.read().is_some() && second.data.read().is_some();
    let names = sides
        .clone()
        .map(|p| p.map(|p| l.playlist(&p)).unwrap_or_default());

    rsx! {
        div { class: "sources",
            for (index , playlist) in sides.iter().cloned().enumerate() {
                button {
                    key: "{index}",
                    class: "source",
                    r#type: "button",
                    title: l.t("Playlist wählen", "Choose a playlist"),
                    onclick: move |_| picking.set(Some(index)),
                    if let Some(playlist) = playlist {
                        Cover { art: playlist.art.clone(), name: "", url: None, heart: playlist.favourites }
                        span { class: "grow",
                            strong { SourceMark { second: index == 1 } " {names[index]}" }
                            small { {l.owner(&playlist.owner)} }
                        }
                        Symbol { icon: Icon::Down }
                    } else {
                        Symbol { icon: Icon::Plus }
                        span {
                            {if index == 0 {
                                l.t("Erste Playlist wählen", "Choose the first playlist")
                            } else {
                                l.t("Zweite Playlist wählen", "Choose the second playlist")
                            }}
                        }
                    }
                }
            }
        }
        if let Some(index) = picking() {
            PickPlaylist {
                title: l.t("Playlist wählen", "Choose a playlist"),
                except: sides[1 - index].as_ref().map(|p| p.id.clone()),
                onclose: move |()| picking.set(None),
                onpick: move |playlist| {
                    let had_manual = state.manual.peek().is_some() || state.draft.peek().is_some();
                    state.sides.write()[index] = Some(playlist);
                    state.forget_selection();
                    picking.set(None);
                    if had_manual {
                        ui.say(
                            l
                                .t(
                                    "Deine eigene Auswahl passt nicht mehr und wurde verworfen.",
                                    "Your own selection no longer fits and was discarded.",
                                ),
                        );
                    }
                },
            }
        }
        if !complete {
            Notice {
                title: l.t("Was haben zwei Playlists gemeinsam?", "What do two playlists have in common?"),
                text: l.t(
                    "Wähle zwei Playlists. Danach siehst du gemeinsame Songs und was nur in einer steckt.",
                    "Choose two playlists. You then see the songs they share and what only one of them has.",
                ),
            }
        } else {
            LoadState { of: first }
            LoadState { of: second }
            if loaded {
                if state.draft.read().is_some() {
                    Build { combined, names }
                } else {
                    Result { combined, names }
                }
            }
        }
    }
}

/// A filled or an outlined dot, so that both playlists differ without relying on colour.
#[component]
fn SourceMark(second: bool) -> Element {
    rsx! {
        span { class: if second { "mark second" } else { "mark" }, "aria-hidden": "true" }
    }
}

#[component]
fn SongSources(entry: Entry, names: [String; 2]) -> Element {
    rsx! {
        small { class: "song-sources",
            if entry.first {
                span { SourceMark { second: false } " {names[0]}" }
            }
            if entry.second {
                span { SourceMark { second: true } " {names[1]}" }
            }
        }
    }
}

#[component]
fn Result(combined: Memo<Combined>, names: [String; 2]) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<CompareState>();
    let region = (state.region)();
    let manual = (state.manual)();
    let entries = match &manual {
        Some(ids) => {
            let mut all = combined.read().entries.clone();
            all.retain(|e| ids.contains(&e.track.id));
            all
        }
        None => combined.read().select(region),
    };
    let total = entries.len();
    let title = match manual {
        Some(_) => l.t("Eigene Auswahl", "Your selection").to_string(),
        None => region_name(region, &names, l),
    };
    let tracks: Vec<_> = entries.iter().map(|e| e.track.clone()).collect();
    let ids: BTreeSet<_> = entries.iter().map(|e| e.track.id.clone()).collect();
    rsx! {
        Venn {
            combined: combined(),
            names: names.clone(),
            region: manual.is_none().then_some(region),
            onselect: move |region| {
                state.region.set(region);
                state.manual.set(None);
                state.shown.set(STEP);
            },
        }
        div { class: "line between wrap",
            h2 { "{title} " small { "· {l.songs(total)}" } }
            div { class: "actions",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        state.draft.set(Some(ids.clone()));
                        state.shown.set(STEP);
                    },
                    {l.t("Selbst zusammenstellen", "Build manually")}
                }
                SaveCopy {
                    name: names.join(" + "),
                    count: total,
                    songs: move |()| tracks.clone(),
                }
            }
        }
        if entries.is_empty() {
            Notice {
                title: l.t("Hier gibt es keine Songs", "There are no songs here"),
                text: l.t(
                    "Zeig alle Songs, oder tausche oben eine Playlist aus.",
                    "Show all songs, or change one of the playlists above.",
                ),
                button {
                    r#type: "button",
                    onclick: move |_| {
                        state.manual.set(None);
                        state.region.set(Region::All);
                    },
                    {l.t("Alle Songs", "All songs")}
                }
            }
        }
        Collection { feature: Feature::Compare,
            for entry in entries.into_iter().take((state.shown)()) {
                li { key: "{entry.track.id}", class: "item",
                    Cover {
                        art: entry.track.album.art.clone(),
                        name: entry.track.title.clone(),
                        url: entry.track.url.clone(),
                    }
                    div { class: "entry",
                        strong { "{entry.track.title}" }
                        small { {entry.track.artist_names()} }
                    }
                    div { class: "aside", SongSources { entry: entry.clone(), names: names.clone() } }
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

/// Picking songs by hand. Nothing changes until the draft is applied.
#[component]
fn Build(combined: Memo<Combined>, names: [String; 2]) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<CompareState>();
    let mut region = use_signal(|| Region::All);
    let draft = (state.draft)().unwrap_or_default();
    let entries = combined.read().select(region());
    let total = entries.len();
    rsx! {
        Segmented {
            label: l.t("Songs zeigen", "Show songs"),
            options: Region::ALL
                .into_iter()
                .map(|r| (r, region_name(r, &names, l)))
                .collect::<Vec<_>>(),
            value: region(),
            onchange: move |r| region.set(r),
        }
        ul { class: "collection rows",
            for entry in entries.into_iter().take((state.shown)()) {
                li { key: "{entry.track.id}", class: "item",
                    Check {
                        checked: draft.contains(&entry.track.id),
                        onclick: {
                            let id = entry.track.id.clone();
                            move |()| {
                                if let Some(draft) = state.draft.write().as_mut()
                                    && !draft.remove(&id)
                                {
                                    draft.insert(id.clone());
                                }
                            }
                        },
                        strong { "{entry.track.title}" }
                        small { {entry.track.artist_names()} }
                        SongSources { entry: entry.clone(), names: names.clone() }
                    }
                }
            }
        }
        ShowMore {
            shown: (state.shown)().min(total),
            total,
            onmore: move |()| state.shown += STEP,
        }
        div { class: "build-bar glass",
            strong { "{l.songs(draft.len())} {l.t(\"ausgewählt\", \"selected\")}" }
            div { class: "actions",
                button { r#type: "button", onclick: move |_| state.draft.set(None),
                    {l.t("Abbrechen", "Cancel")}
                }
                button {
                    class: "primary",
                    r#type: "button",
                    onclick: move |_| {
                        let draft = state.draft.take();
                        state.manual.set(draft);
                        state.shown.set(STEP);
                    },
                    {l.t("Übernehmen", "Apply")}
                }
            }
        }
    }
}
