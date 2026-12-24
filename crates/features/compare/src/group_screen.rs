use crate::{CompareState, MemberState, Mode, Room};
use analytify_core::{Owner, Playlist, Track};
use analytify_ui::{
    Check, Collection, Confirm, Cover, Feature, Language, LoadState, Notice, SaveCopy, Segmented,
    use_load, use_ui,
};
use dioxus::prelude::*;
use std::{collections::HashSet, rc::Rc};

const ME: usize = 0;

fn mode_name(mode: Mode, l: Language) -> &'static str {
    match mode {
        Mode::InCommon => l.t("Gemeinsame", "In common"),
        Mode::AllSongs => l.t("Alle Songs", "All songs"),
    }
}

/// Comparing with other people. Without a server the others are part of the sample.
#[component]
pub fn Group() -> Element {
    let l = use_ui().language();
    let state = use_context::<CompareState>();
    let mut mode = use_signal(Mode::default);
    if state.room.read().is_some() {
        return rsx! {
            WaitingRoom {}
        };
    }
    let guests = state.guests.read();
    let names: Vec<_> = guests.iter().map(|g| g.name.as_str()).collect();
    rsx! {
        section { class: "panel stack",
            h2 { {l.t("Welche Songs habt ihr gemeinsam?", "Which songs do you share?")} }
            p {
                {l.t(
                    "Jede Person wählt für sich Playlists. Niemand sieht, was die anderen gewählt haben. Das Ergebnis erscheint, sobald alle bestätigt haben.",
                    "Everyone chooses playlists privately. Nobody sees what the others chose. The result appears once everyone has confirmed.",
                )}
            }
            Segmented {
                label: l.t("Ergebnis", "Result"),
                options: [Mode::InCommon, Mode::AllSongs].map(|m| (m, mode_name(m, l).to_string())).to_vec(),
                value: mode(),
                onchange: move |m| mode.set(m),
            }
            ModeNote { mode: mode() }
            p { class: "note",
                {l.t("Im Beispiel sind dabei: ", "Joining in the sample: ")}
                {names.join(", ")}
                "."
            }
            div { class: "actions",
                button {
                    class: "primary",
                    r#type: "button",
                    onclick: move |_| state.open_room(mode(), l.t("Du", "You")),
                    {l.t("Raum öffnen", "Open a room")}
                }
            }
        }
    }
}

#[component]
fn ModeNote(mode: Mode) -> Element {
    let l = use_ui().language();
    if mode == Mode::InCommon {
        return rsx! {};
    }
    rsx! {
        p { class: "note", role: "note",
            {l.t(
                "Alle Songs zeigt der Gruppe auch, was nur eine Person gewählt hat.",
                "All songs also shows the group what only one person chose.",
            )}
        }
    }
}

fn state_name(state: MemberState, l: Language) -> &'static str {
    match state {
        MemberState::Choosing => l.t("wählt aus", "choosing"),
        MemberState::Ready(_) => l.t("bereit", "ready"),
        MemberState::Disconnected => l.t("nicht verbunden", "disconnected"),
        MemberState::Left => l.t("hat verlassen", "left"),
    }
}

fn change(mut signal: Signal<Option<Room>>, change: impl FnOnce(&mut Room)) {
    if let Some(room) = signal.write().as_mut() {
        change(room);
    }
}

#[component]
fn WaitingRoom() -> Element {
    let l = use_ui().language();
    let mut state = use_context::<CompareState>();
    let mut leaving = use_signal(|| false);
    let Some(room) = (state.room)() else {
        return rsx! {};
    };
    let result = room.result();
    let ready = matches!(room.members()[ME].state, MemberState::Ready(_));
    let paused = room
        .members()
        .iter()
        .any(|m| m.state == MemberState::Disconnected);
    rsx! {
        section { class: "panel stack",
            div { class: "line between wrap",
                h2 { {l.t("Warteraum", "Waiting room")} }
                button { r#type: "button", onclick: move |_| leaving.set(true),
                    {l.t("Vergleich beenden", "End comparison")}
                }
            }
            Segmented {
                label: l.t("Ergebnis", "Result"),
                options: [Mode::InCommon, Mode::AllSongs].map(|m| (m, mode_name(m, l).to_string())).to_vec(),
                value: room.mode(),
                onchange: move |mode| change(state.room, |room| room.set_mode(mode)),
            }
            ModeNote { mode: room.mode() }
            ul { class: "members",
                for (index , member) in room.members().iter().enumerate() {
                    li { key: "{index}",
                        class: if matches!(member.state, MemberState::Ready(_)) { "ready" },
                        strong { class: "grow", "{member.name}" }
                        span { {state_name(member.state, l)} }
                        if index != ME && member.state != MemberState::Left {
                            button {
                                class: "plain",
                                r#type: "button",
                                onclick: {
                                    let next = match member.state {
                                        MemberState::Disconnected => MemberState::Choosing,
                                        _ => MemberState::Disconnected,
                                    };
                                    move |_| change(state.room, |room| room.set_state(index, next))
                                },
                                {match member.state {
                                    MemberState::Disconnected => l.t("Wieder verbinden", "Reconnect"),
                                    _ => l.t("Trennen", "Disconnect"),
                                }}
                            }
                        }
                    }
                }
            }
            p { class: "note",
                {l.t(
                    "Beispiel: Die anderen bestätigen sofort nach dir. Trennen zeigt, was ein Verbindungsabbruch bewirkt.",
                    "Sample: the others confirm right after you. Disconnect shows what a lost connection does.",
                )}
            }
            if paused {
                p { role: "status",
                    {l.t(
                        "Pausiert, bis alle wieder verbunden sind.",
                        "Paused until everyone is connected again.",
                    )}
                }
            }
        }
        if let Some(songs) = result {
            GroupResult { songs, mine: room.members()[ME].songs.clone() }
        }
        OwnChoice { ready, revision: room.revision() }
        if leaving() {
            Confirm {
                title: l.t("Vergleich beenden?", "End the comparison?"),
                text: l.t(
                    "Niemand kommt mehr über den Raum an das Ergebnis. Gespeicherte Kopien bleiben.",
                    "Nobody can reach the result through the room any more. Saved copies stay.",
                ),
                action: l.t("Beenden", "End"),
                onclose: move |()| leaving.set(false),
                onconfirm: move |()| state.room.set(None),
            }
        }
    }
}

/// Your own playlists for the room. Only you see this part.
#[component]
fn OwnChoice(ready: bool, revision: u32) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<CompareState>();
    let library = use_load(|| (), |source, ()| source.playlists());
    let songs = use_load(
        move || (state.own_playlists)(),
        |source, ids| {
            let (source, ids) = (source.clone(), ids.clone());
            Box::pin(async move {
                let mut songs = Vec::new();
                for id in ids {
                    songs.extend(source.playlist_songs(&id).await?);
                }
                Ok(songs)
            })
        },
    );
    let chosen = (state.own_playlists)();
    let data = library.data.read();
    // What someone shared with me privately must not reach a group.
    let allowed: Vec<Playlist> = data
        .iter()
        .flatten()
        .filter(|p| !matches!(p.owner, Owner::SharedBy(_)))
        .cloned()
        .collect();
    let unique = songs.data.read().as_ref().map(|songs| {
        let mut seen = HashSet::new();
        let mut tracks: Vec<Rc<Track>> = Vec::new();
        for song in songs {
            if seen.insert(song.track.id.clone()) {
                tracks.push(song.track.clone());
            }
        }
        tracks
    });
    let count = unique.as_ref().map_or(0, Vec::len);

    rsx! {
        section { class: "stack tight",
            h2 { {l.t("Deine Auswahl", "Your selection")} }
            p { class: "note",
                {l.t(
                    "Nur du siehst diese Liste. Privat mit dir geteilte Playlists fehlen hier.",
                    "Only you see this list. Playlists shared with you privately are left out.",
                )}
            }
            LoadState { of: library }
            LoadState { of: songs }
            ul { class: "collection rows",
                for playlist in allowed {
                    li { key: "{playlist.id}", class: "item",
                        Check {
                            checked: chosen.contains(&playlist.id),
                            onclick: {
                                let id = playlist.id.clone();
                                move |()| {
                                    change(state.room, |room| room.withdraw(ME));
                                    let mut chosen = state.own_playlists.write();
                                    if !chosen.remove(&id) {
                                        chosen.insert(id.clone());
                                    }
                                }
                            },
                            strong { {l.playlist(&playlist)} }
                            if let Some(count) = playlist.count {
                                small { {l.songs(count as usize)} }
                            }
                        }
                    }
                }
            }
            div { class: "build-bar glass",
                strong { {l.songs(count)} }
                if ready {
                    button {
                        r#type: "button",
                        onclick: move |_| change(state.room, |room| room.withdraw(ME)),
                        {l.t("Bestätigung zurückziehen", "Withdraw confirmation")}
                    }
                } else {
                    button {
                        class: "primary",
                        r#type: "button",
                        disabled: count == 0,
                        onclick: move |_| {
                            let Some(songs) = unique.clone() else { return };
                            change(
                                state.room,
                                |room| {
                                    if room.revision() != revision {
                                        return;
                                    }
                                    room.choose(ME, songs);
                                    // The sample people agree at once.
                                    for member in 0..room.members().len() {
                                        room.confirm(member, room.revision());
                                    }
                                },
                            );
                        },
                        {l.t("Für die Gruppe bestätigen", "Confirm for the group")}
                    }
                }
            }
        }
    }
}

#[component]
fn GroupResult(songs: Vec<Rc<Track>>, mine: Vec<Rc<Track>>) -> Element {
    let l = use_ui().language();
    let own: HashSet<_> = mine.iter().map(|t| &t.id).collect();
    let made_it = songs.iter().filter(|t| own.contains(&t.id)).count();
    let sentence = match l {
        Language::De => format!("{made_it} von deinen {} Songs sind dabei.", mine.len()),
        Language::En => format!("{made_it} of your {} songs made it in.", mine.len()),
    };
    let copied = songs.clone();
    rsx! {
        section { class: "stack tight",
            div { class: "line between wrap",
                h2 { {l.t("Euer Ergebnis", "Your group’s result")} small { " · {l.songs(songs.len())}" } }
                SaveCopy {
                    name: l.t("Unsere Songs", "Our songs"),
                    count: songs.len(),
                    songs: move |()| copied.clone(),
                }
            }
            p { "{sentence}" }
            if songs.is_empty() {
                Notice {
                    title: l.t("Kein Song kommt bei allen vor", "No song is in everyone’s selection"),
                    text: l.t(
                        "Wählt mehr Playlists oder stellt auf Alle Songs um.",
                        "Choose more playlists or switch to All songs.",
                    ),
                }
            }
            Collection { feature: Feature::Compare,
                for track in songs {
                    li { key: "{track.id}", class: "item",
                        Cover {
                            art: track.album.art.clone(),
                            name: track.title.clone(),
                            url: track.url.clone(),
                        }
                        div { class: "entry",
                            strong { "{track.title}" }
                            small { {track.artist_names()} }
                        }
                    }
                }
            }
        }
    }
}
