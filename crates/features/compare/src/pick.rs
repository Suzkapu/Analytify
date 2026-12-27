use analytify_core::{Playlist, matches};
use analytify_ui::{Cover, Dialog, LoadState, Notice, SearchField, use_load, use_ui};
use dioxus::prelude::*;

/// Reads the ID from `https://open.spotify.com/playlist/…` or `spotify:playlist:…`.
pub fn playlist_id(link: &str) -> Option<&str> {
    let link = link.trim();
    let rest = link.strip_prefix("spotify:playlist:").or_else(|| {
        let address = link.strip_prefix("https://open.spotify.com/")?;
        // Spotify may put a language in front, as in `intl-de/playlist/…`.
        let (before, id) = address.split_once("playlist/")?;
        (before.is_empty() || before.starts_with("intl-")).then_some(id)
    })?;
    let id = rest.split(['?', '/', '#']).next()?;
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric())).then_some(id)
}

/// Chooses one playlist from the library, or by its link.
#[component]
pub fn PickPlaylist(
    title: String,
    /// The playlist on the other side can't be chosen again.
    except: Option<String>,
    onpick: EventHandler<Playlist>,
    onclose: EventHandler<()>,
) -> Element {
    let l = use_ui().language();
    let mut query = use_signal(String::new);
    let library = use_load(|| (), |source, ()| source.playlists());
    let data = library.data.read();
    let text = query();
    let is_link = text.contains("://") || text.starts_with("spotify:");
    let linked = playlist_id(&text);
    let found: Vec<_> = data
        .iter()
        .flatten()
        .filter(|p| except.as_ref() != Some(&p.id))
        .filter(|p| match is_link {
            true => linked == Some(&p.id),
            false => matches(&text, &[&p.name, &l.playlist(p)]),
        })
        .cloned()
        .collect();
    rsx! {
        Dialog { title, onclose,
            SearchField {
                label: l.t("Name oder Spotify-Link", "Name or Spotify link"),
                value: text.clone(),
                oninput: move |text| query.set(text),
            }
            LoadState { of: library }
            if data.is_some() && found.is_empty() {
                if is_link && linked.is_none() {
                    Notice {
                        title: l.t("Das ist kein Playlist-Link", "This is not a playlist link"),
                        text: l.t(
                            "Der Link sieht so aus: https://open.spotify.com/playlist/…",
                            "The link looks like this: https://open.spotify.com/playlist/…",
                        ),
                    }
                } else if is_link {
                    Notice {
                        title: l.t("Diese Playlist ist nicht verfügbar", "This playlist is not available"),
                        text: l.t(
                            "Sie ist privat, wurde gelöscht oder fehlt in deiner Bibliothek. Spotify gibt nur Playlists aus deiner Bibliothek heraus.",
                            "It is private, was deleted or is missing from your library. Spotify only hands out playlists from your library.",
                        ),
                    }
                } else {
                    Notice { title: l.t("Keine Playlist passt dazu", "No playlist matches") }
                }
            }
            ul { class: "pick-list",
                for playlist in found {
                    li { key: "{playlist.id}",
                        button {
                            class: "plain",
                            r#type: "button",
                            onclick: {
                                let playlist = playlist.clone();
                                move |_| onpick.call(playlist.clone())
                            },
                            Cover {
                                art: playlist.art.clone(),
                                name: l.playlist(&playlist),
                                url: None,
                                heart: playlist.favourites,
                            }
                            span { class: "grow",
                                strong { {l.playlist(&playlist)} }
                                small {
                                    {l.owner(&playlist.owner)}
                                    if let Some(count) = playlist.count {
                                        " · {l.songs(count as usize)}"
                                    }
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
    fn reads_playlist_links_and_nothing_else() {
        let open = "https://open.spotify.com/";
        for link in [
            format!("{open}playlist/37i9dQ?si=abc"),
            format!(" {open}intl-de/playlist/37i9dQ "),
            "spotify:playlist:37i9dQ".into(),
        ] {
            assert_eq!(playlist_id(&link), Some("37i9dQ"), "{link}");
        }
        assert_eq!(playlist_id(&format!("{open}track/37i9dQ")), None);
        assert_eq!(playlist_id("https://example.com/playlist/37i9dQ"), None);
        assert_eq!(playlist_id("Night Drive"), None);
        for broken in ["", "37i9dQ!", "?si=x"] {
            assert_eq!(playlist_id(&format!("{open}playlist/{broken}")), None);
        }
    }
}
