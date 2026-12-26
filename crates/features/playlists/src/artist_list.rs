use crate::{
    PlaylistsState, artists,
    details::{Filtered, NoMatches, SongLines},
    state::{Order, STEP},
};
use analytify_core::{Art, Artist, SourceError, matches};
use analytify_ui::{Collection, Cover, Feature, ShowMore, explain, use_ui};
use dioxus::prelude::*;
use std::collections::{HashMap, HashSet};

/// How many artists are asked for at once. The ones on top should not wait for the others.
const GROUP: usize = 20;

/// Pictures and pages of the artists on the screen. Songs only name their artists.
#[derive(Clone, Copy)]
struct Pictures {
    known: Signal<HashMap<String, Artist>>,
    /// Why some are missing. Nobody asks again before this is empty.
    trouble: Signal<Option<SourceError>>,
}

/// The source counts every artist, so nobody is asked for twice. A long list moves its artists while
/// it arrives. A question that is underway goes on then, and its answer still counts.
fn use_pictures(visible: Signal<Vec<String>>) -> Pictures {
    let source = use_ui().source;
    let mut known = use_signal(HashMap::new);
    let mut trouble = use_signal(|| None);
    let mut asked = use_signal(HashSet::new);
    let mut busy = use_signal(|| false);
    use_effect(move || {
        let nothing = visible.read().is_empty();
        if nothing || trouble.read().is_some() || *busy.peek() {
            return;
        }
        busy.set(true);
        spawn(async move {
            loop {
                let group: Vec<_> = visible
                    .peek()
                    .iter()
                    .filter(|id| !asked.peek().contains(*id))
                    .take(GROUP)
                    .cloned()
                    .collect();
                if group.is_empty() {
                    break;
                }
                let pending = source.peek().artists(&group);
                match pending.await {
                    Ok(found) => {
                        asked.write().extend(group);
                        let found = found.into_iter().map(|a| (a.id.clone(), a));
                        known.write().extend(found);
                    }
                    Err(SourceError::Unsupported) => break,
                    Err(error) => {
                        trouble.set(Some(error));
                        break;
                    }
                }
            }
            busy.set(false);
        });
    });
    Pictures { known, trouble }
}

/// The artists of a playlist.
#[component]
pub fn Artists(filtered: Filtered) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<PlaylistsState>();
    let groups = use_memo(move || artists(&filtered.read().0, (state.features)()));
    let view = state.view();
    let mut visible = use_signal(Vec::new);
    let Pictures { known, mut trouble } = use_pictures(visible);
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
        if let Some(error) = trouble() {
            div { class: "line wrap picture-trouble", role: "status",
                p { class: "note",
                    {l.t("Spotify schickt keine Bilder der Artists", "Spotify sends no artist pictures")}
                    ": {explain(error, l).0}"
                }
                button { r#type: "button", onclick: move |_| trouble.set(None),
                    {l.t("Noch einmal versuchen", "Try again")}
                }
            }
        }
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
        Source, Track, ready,
    };
    use analytify_ui::{Language, Preferences, provide_ui};
    use std::{
        cell::{Cell, RefCell},
        pin::pin,
        rc::Rc,
        task::{Context, Waker},
    };

    /// Knows every artist except “gone” and remembers who was asked for.
    #[derive(Clone, Default)]
    struct Register {
        asked: Rc<RefCell<Vec<String>>>,
        refuses: Rc<Cell<bool>>,
    }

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
            self.asked.borrow_mut().push(ids.join("+"));
            assert!(self.asked.borrow().len() < 50, "never stops asking");
            if self.refuses.get() {
                return ready(Err(SourceError::Denied));
            }
            let artist = |id: &String| Artist {
                id: id.clone(),
                name: id.clone(),
                genres: None,
                art: Art::default(),
                url: None,
            };
            ready(Ok(ids
                .iter()
                .filter(|id| *id != "gone")
                .map(artist)
                .collect()))
        }
    }

    #[derive(Clone, Copy)]
    struct Inside {
        visible: Signal<Vec<String>>,
        pictures: Pictures,
    }

    type Start = (Register, Rc<Cell<Option<Inside>>>);

    fn app((register, inside): Start) -> Element {
        let source = Source::new(register);
        provide_ui(Preferences::default, || Language::En, || true, || source);
        let visible = use_signal(Vec::new);
        let pictures = use_pictures(visible);
        inside.set(Some(Inside { visible, pictures }));
        rsx! {}
    }

    struct Page {
        dom: VirtualDom,
        register: Register,
        inside: Inside,
    }

    impl Page {
        fn open() -> Self {
            let start = Start::default();
            let (register, inside) = start.clone();
            let mut dom = VirtualDom::new_with_props(app, start);
            dom.rebuild_in_place();
            let inside = inside.get().unwrap();
            Self {
                dom,
                register,
                inside,
            }
        }

        /// Who is asked for after this change.
        fn after(&mut self, change: impl FnOnce(Inside)) -> Vec<String> {
            self.dom.in_runtime(|| change(self.inside));
            let mut context = Context::from_waker(Waker::noop());
            while pin!(self.dom.wait_for_work()).poll(&mut context).is_ready() {
                self.dom
                    .render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
            }
            self.register.asked.take()
        }

        fn show(&mut self, ids: &[&str]) -> Vec<String> {
            let ids: Vec<_> = ids.iter().map(|id| id.to_string()).collect();
            self.after(|mut inside| inside.visible.set(ids))
        }

        fn known(&self) -> usize {
            self.dom
                .in_runtime(|| self.inside.pictures.known.peek().len())
        }
    }

    #[test]
    fn nobody_is_asked_for_twice() {
        let mut page = Page::open();
        assert!(page.show(&[]).is_empty());
        assert_eq!(page.show(&["a", "gone"]), ["a+gone"]);
        assert_eq!(page.show(&["b", "a", "gone"]), ["b"]);
        assert!(page.show(&["gone", "a"]).is_empty());
        assert_eq!(page.known(), 2);
    }

    #[test]
    fn the_first_artists_get_their_pictures_first() {
        let mut page = Page::open();
        let ids: Vec<_> = (0..45).map(|n| format!("a{n}")).collect();
        let ids: Vec<_> = ids.iter().map(String::as_str).collect();
        let asked = page.show(&ids);
        let lengths: Vec<_> = asked.iter().map(|a| a.split('+').count()).collect();
        assert_eq!(lengths, [20, 20, 5]);
        assert!(asked[0].starts_with("a0+a1+"));
        assert_eq!(page.known(), 45);
    }

    #[test]
    fn a_refusal_is_told_and_only_repeated_on_request() {
        let mut page = Page::open();
        page.register.refuses.set(true);
        assert_eq!(page.show(&["a"]), ["a"]);
        // More songs arrive meanwhile. Asking again with each of them would make it worse.
        assert!(page.show(&["a", "b"]).is_empty());
        let mut trouble = page.inside.pictures.trouble;
        let told = page.dom.in_runtime(|| *trouble.peek());
        assert_eq!(told, Some(SourceError::Denied));
        page.register.refuses.set(false);
        assert_eq!(page.after(|_| trouble.set(None)), ["a+b"]);
        assert_eq!(page.known(), 2);
    }
}
