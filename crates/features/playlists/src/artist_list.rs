use crate::{
    PlaylistsState, artists,
    details::{Filtered, NoMatches, SongLines},
    state::{Order, STEP},
};
use analytify_core::{Art, Artist, matches};
use analytify_ui::{Collection, Cover, Feature, ShowMore, use_ui};
use dioxus::prelude::*;
use std::collections::HashMap;

/// Pictures and pages of the artists on the screen. Songs only name their artists, and the source
/// counts every one of them. So this waits until the list stands still and never asks twice. Without
/// an answer the drawn pictures stay.
fn use_known(
    visible: Signal<Vec<String>>,
    settled: ReadSignal<bool>,
) -> Signal<HashMap<String, Artist>> {
    let source = use_ui().source;
    let mut known = use_signal(HashMap::new);
    use_resource(move || {
        let mut missing = visible.read().clone();
        missing.retain(|id| !known.peek().contains_key(id));
        let pending = (settled() && !missing.is_empty()).then(|| source.read().artists(&missing));
        async move {
            let Some(pending) = pending else { return };
            if let Ok(found) = pending.await {
                known
                    .write()
                    .extend(found.into_iter().map(|a| (a.id.clone(), a)));
            }
        }
    });
    known
}

/// The artists of a playlist. `settled` means that no more songs are on their way.
#[component]
pub fn Artists(filtered: Filtered, settled: ReadSignal<bool>) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<PlaylistsState>();
    let groups = use_memo(move || artists(&filtered.read().0, (state.features)()));
    let view = state.view();
    let mut visible = use_signal(Vec::new);
    let known = use_known(visible, settled);
    let mut found = groups.read().clone();
    found.retain(|g| matches(&view.query, &[&g.artist.name]));
    found.sort_by_cached_key(|g| {
        let name = g.artist.name.to_lowercase();
        match view.order {
            Order::Name => (0, name),
            _ => (usize::MAX - g.songs.len(), name),
        }
    });
    let ids: Vec<_> = found
        .iter()
        .take((state.shown)())
        .map(|g| g.artist.id.clone())
        .collect();
    use_effect(use_reactive!(|ids| visible.set(ids)));
    if found.is_empty() {
        return rsx! {
            NoMatches {}
        };
    }
    let total = found.len();
    found.truncate((state.shown)());
    rsx! {
        Collection { feature: Feature::Playlists, class: "contents",
            for group in found {
                {
                    let id = group.artist.id.clone();
                    let known = known.read().get(&id).cloned();
                    let art = known.as_ref().map(|a| a.art.clone());
                    let open = view.open.as_ref() == Some(&id);
                    rsx! {
                        li {
                            key: "{id}",
                            class: "item wide",
                            class: if open { "active" },
                            Cover {
                                art: art.unwrap_or_else(|| Art::from_text(&group.artist.name)),
                                name: group.artist.name.clone(),
                                url: known.and_then(|a| a.url),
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

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{
        Capabilities, Date, MusicSource, Pending, Period, PlayLog, Playlist, PlaylistSong, Ranking,
        Source, SourceError, Track, ready,
    };
    use analytify_ui::{Language, Preferences, provide_ui};
    use std::{
        cell::{Cell, RefCell},
        pin::pin,
        rc::Rc,
        task::{Context, Waker},
    };

    /// Knows every artist and remembers who was asked for.
    #[derive(Clone, Default)]
    struct Register(Rc<RefCell<Vec<String>>>);

    impl MusicSource for Register {
        fn capabilities(&self) -> Capabilities {
            Capabilities::default()
        }
        fn today(&self) -> Date {
            Date::new(2026, 5, 14)
        }
        fn ranking_dates(&self, _: Period) -> Vec<Date> {
            vec![]
        }
        fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
            ready(Err(SourceError::Unsupported))
        }
        fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
            ready(Err(SourceError::Unsupported))
        }
        fn plays(&self) -> Pending<PlayLog> {
            ready(Err(SourceError::Unsupported))
        }
        fn playlists(&self) -> Pending<Vec<Playlist>> {
            ready(Err(SourceError::Unsupported))
        }
        fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
            ready(Err(SourceError::Unsupported))
        }
        fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
            self.0.borrow_mut().push(ids.join("+"));
            let artist = |id: &String| Artist {
                id: id.clone(),
                name: id.clone(),
                genres: None,
                art: Art::default(),
                url: None,
            };
            ready(Ok(ids.iter().map(artist).collect()))
        }
    }

    #[derive(Clone, Copy)]
    struct Inside {
        visible: Signal<Vec<String>>,
        settled: Signal<bool>,
        known: Signal<HashMap<String, Artist>>,
    }

    type Start = (Register, Rc<Cell<Option<Inside>>>);

    fn app((register, inside): Start) -> Element {
        let source = Source::new(register);
        provide_ui(Preferences::default, || Language::En, || true, || source);
        let visible = use_signal(|| vec!["a".to_string(), "b".to_string()]);
        let settled = use_signal(|| false);
        let known = use_known(visible, settled.into());
        inside.set(Some(Inside {
            visible,
            settled,
            known,
        }));
        rsx! {}
    }

    #[test]
    fn artists_are_asked_for_once_the_list_stands_still_and_never_twice() {
        let start = Start::default();
        let (register, inside) = start.clone();
        let mut dom = VirtualDom::new_with_props(app, start);
        dom.rebuild_in_place();
        let inside = inside.get().unwrap();
        let mut after = |change: &dyn Fn(Inside)| {
            dom.in_runtime(|| change(inside));
            let mut context = Context::from_waker(Waker::noop());
            while pin!(dom.wait_for_work()).poll(&mut context).is_ready() {
                dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
            }
            let known = dom.in_runtime(|| inside.known.peek().len());
            (register.0.take(), known)
        };
        let show = |ids: &'static [&str]| {
            move |mut inside: Inside| {
                inside
                    .visible
                    .set(ids.iter().map(|id| id.to_string()).collect())
            }
        };
        let none = Vec::<String>::new;
        assert_eq!(after(&|_| ()), (none(), 0));
        let settle = |mut inside: Inside| inside.settled.set(true);
        assert_eq!(after(&settle), (vec!["a+b".into()], 2));
        assert_eq!(after(&show(&["b", "c"])), (vec!["c".into()], 3));
        assert_eq!(after(&show(&["a"])), (none(), 3));
    }
}
