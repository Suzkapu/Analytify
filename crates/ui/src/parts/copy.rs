use super::{Dialog, Icon, Symbol, page::explain};
use crate::{CopyDraft, Language, use_lang, use_ui};
use analytify_core::{
    CopyProblem, NewPlaylist, Obstacle, PlaylistCopy, SourceError as Error, Track,
};
use analytify_platform as platform;
use dioxus::prelude::*;
use std::rc::Rc;

/// How many songs that stay out are named.
const NAMED: usize = 20;

/// Offers to save songs as a new private playlist. The originals are never touched.
#[component]
pub fn SaveCopy(
    name: String,
    /// The playlist the songs come from. A copy goes on there after the provider asked for
    /// permission.
    from: Option<String>,
    count: usize,
    songs: Callback<(), Vec<Rc<Track>>>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let source = from.clone();
    let open = use_callback(move |(name, setback): (String, Option<Error>)| {
        let mut copy = ui.copy;
        copy.set(Some(CopyDraft {
            name,
            from: source.clone(),
            songs: songs.call(()),
            setback,
        }));
    });
    let mut back = ui.copy_return;
    use_effect(use_reactive!(|(from, count)| {
        let returned = back.read().clone();
        if let Some(returned) = returned.filter(|r| count > 0 && Some(&r.from) == from.as_ref()) {
            back.set(None);
            open.call((returned.name, returned.setback));
        }
    }));
    if !ui.source.read().capabilities().copies {
        return rsx! {};
    }
    rsx! {
        button {
            r#type: "button",
            disabled: count == 0,
            onclick: move |_| open.call((name.clone(), None)),
            Symbol { icon: Icon::Copy }
            {l.t("Kopie speichern", "Save a copy")}
        }
    }
}

/// Where the copy is shown while it is being saved. Lives above the pages, so that changing the
/// page does not stop it.
#[component]
pub fn CopyArea(
    /// Asks the provider for permission. Gets the original playlist and the chosen name.
    onallow: EventHandler<(String, String)>,
) -> Element {
    let copy = use_ui().copy;
    match copy() {
        Some(draft) => rsx! {
            CopyDialog { draft, onallow }
        },
        None => rsx! {},
    }
}

#[derive(Clone, PartialEq)]
enum Step {
    Form,
    Working(usize),
    Failed(CopyProblem),
    Done(NewPlaylist),
}

/// Closing it stops the work, because the task ends with the component.
#[component]
fn CopyDialog(draft: CopyDraft, onallow: EventHandler<(String, String)>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut name = use_signal(|| draft.name.clone());
    let mut step = use_signal(|| Step::Form);
    let (start, left_out) = use_hook(|| {
        let source = ui.source.peek();
        let missing = draft.songs.iter();
        let missing: Vec<_> = missing
            .filter_map(|song| Some((song.clone(), source.obstacle(song)?)))
            .collect();
        (
            PlaylistCopy::new(&source, &draft.name, &draft.songs),
            missing,
        )
    });
    let total = start.len();
    let mut copy = use_signal(|| start);
    let started = copy.read().is_started();

    let run = move || {
        if !platform::is_online() {
            step.set(Step::Failed(CopyProblem::Source(Error::Offline)));
            return;
        }
        step.set(Step::Working(0));
        spawn(async move {
            let source = ui.source.peek().clone();
            let mut work = copy.peek().clone();
            work.name = name.peek().trim().to_string();
            let result = work
                .run(&source, |done| step.set(Step::Working(done)))
                .await;
            copy.set(work);
            step.set(match result {
                Ok(playlist) => Step::Done(playlist),
                Err(problem) => Step::Failed(problem),
            });
        });
    };
    let close = move |()| {
        let mut open = ui.copy;
        open.set(None);
        if matches!(*step.peek(), Step::Working(_)) {
            ui.say(l.t(
                "Angehalten. Bei Spotify kann schon ein Teil der Kopie liegen.",
                "Stopped. Part of the copy may already be at Spotify.",
            ));
        }
    };

    rsx! {
        Dialog {
            title: l.t("Als private Playlist speichern", "Save as a private playlist"),
            onclose: close,
            match step() {
                Step::Working(done) => rsx! {
                    p { role: "status", "{progress(done, total, l)}" }
                    p { class: "note",
                        {l.t("Lass dieses Fenster offen, bis alles da ist.", "Keep this open until everything has arrived.")}
                    }
                },
                Step::Done(playlist) => rsx! {
                    p { role: "status", "{l.songs(total)} " {l.t("gespeichert.", "saved.")} }
                    div { class: "actions end",
                        if let Some(url) = playlist.url {
                            a { class: "button", href: "{url}", target: "_blank", rel: "noopener",
                                Symbol { icon: Icon::External }
                                {l.t("In Spotify öffnen", "Open in Spotify")}
                            }
                        }
                        button { class: "primary", r#type: "button", onclick: move |_| close(()),
                            {l.t("Fertig", "Done")}
                        }
                    }
                },
                step => rsx! {
                    form {
                        class: "stack",
                        onsubmit: {
                            let from = draft.from.clone();
                            let mut run = run;
                            let ask = step == Step::Failed(CopyProblem::Source(Error::Permission));
                            move |event: FormEvent| {
                                event.prevent_default();
                                match &from {
                                    Some(from) if ask => onallow.call((from.clone(), name())),
                                    _ => run(),
                                }
                            }
                        },
                        if let Step::Failed(problem) = step {
                            Problem { problem, started }
                        } else if let Some(error) = draft.setback.filter(|e| *e != Error::Permission) {
                            Problem { problem: CopyProblem::Source(error), started }
                        } else if draft.setback.is_some() {
                            p { role: "alert",
                                {l.t(
                                    "Spotify hat das Speichern nicht erlaubt. Deine Auswahl ist noch da.",
                                    "Spotify did not allow saving. Your selection is still here.",
                                )}
                            }
                        }
                        label { class: "field",
                            {l.t("Name der neuen Playlist", "Name of the new playlist")}
                            input {
                                required: true,
                                maxlength: "100",
                                // The playlist exists by now and keeps its name.
                                readonly: started,
                                initial_value: "{name.peek()}",
                                oninput: move |event| name.set(event.value()),
                            }
                        }
                        p { class: "note",
                            "{l.songs(total)}. "
                            {l.t(
                                "Nur du siehst die Kopie. Die Originale bleiben, wie sie sind.",
                                "Only you see the copy. The originals stay as they are.",
                            )}
                        }
                        LeftOut { songs: left_out.clone() }
                        div { class: "actions end",
                            button {
                                class: "primary",
                                r#type: "submit",
                                disabled: total == 0 || name.read().trim().is_empty(),
                                {submit_label(&step, started, l)}
                            }
                        }
                    }
                },
            }
        }
    }
}

fn progress(done: usize, total: usize, l: Language) -> String {
    match l {
        Language::De => format!("{} von {} gespeichert …", l.number(done), l.songs(total)),
        Language::En => format!("{} of {} saved…", l.number(done), l.songs(total)),
    }
}

fn submit_label(step: &Step, started: bool, l: Language) -> &'static str {
    match step {
        Step::Failed(CopyProblem::Unclear) => l.t("Trotzdem neu anlegen", "Create it anyway"),
        Step::Failed(CopyProblem::Source(Error::Permission)) => {
            l.t("In Spotify erlauben", "Allow in Spotify")
        }
        Step::Failed(_) if started => l.t("Fortsetzen", "Continue"),
        Step::Failed(_) => l.t("Noch einmal versuchen", "Try again"),
        _ => l.t("Speichern", "Save"),
    }
}

#[component]
fn Problem(problem: CopyProblem, started: bool) -> Element {
    let l = use_lang();
    let (title, text) = match problem {
        CopyProblem::Unclear => (
            l.t("Spotify hat nicht geantwortet", "Spotify did not answer"),
            l.t(
                "Die Playlist kann trotzdem entstanden sein. Schau zuerst in Spotify nach, sonst hast du sie doppelt.",
                "The playlist may exist anyway. Check in Spotify first, or you will have it twice.",
            ),
        ),
        CopyProblem::Source(Error::Permission) => (
            l.t("Spotify fragt dich einmal um Erlaubnis", "Spotify asks for your permission once"),
            l.t(
                "Die Erlaubnis gilt für alle deine privaten Playlists. Analytify legt damit nur neue an und ändert keine vorhandene.",
                "The permission covers all your private playlists. Analytify only creates new ones with it and never changes an existing one.",
            ),
        ),
        CopyProblem::Source(Error::Denied) => (
            l.t("Spotify hat das abgelehnt", "Spotify refused"),
            l.t(
                "Prüfe den Namen, oder verbinde Spotify neu.",
                "Check the name, or reconnect Spotify.",
            ),
        ),
        CopyProblem::Source(error) => explain(error, l),
    };
    rsx! {
        div { role: "alert",
            strong { "{title}" }
            p { "{text}" }
            if started {
                p {
                    {l.t(
                        "Die neue Playlist gibt es schon. Es fehlen nur noch Songs.",
                        "The new playlist exists already. Only songs are missing.",
                    )}
                }
            }
        }
    }
}

/// Names the songs that Spotify does not take over.
#[component]
fn LeftOut(songs: Vec<(Rc<Track>, Obstacle)>) -> Element {
    let l = use_lang();
    if songs.is_empty() {
        return rsx! {};
    }
    let reason = |obstacle| match obstacle {
        Obstacle::LocalFile => l.t("lokale Datei", "local file"),
        Obstacle::Podcast => "Podcast",
        Obstacle::Unidentified => l.t("nicht erkannt", "not recognised"),
    };
    let summary = l.count(
        songs.len(),
        ("Eintrag kommt nicht mit", "Einträge kommen nicht mit"),
        ("entry stays out", "entries stay out"),
    );
    let more = songs.len().saturating_sub(NAMED);
    rsx! {
        details {
            summary { "{summary}" }
            ul {
                for (index , (song , obstacle)) in songs.iter().take(NAMED).enumerate() {
                    li { key: "{index}", "{song.title} · {reason(*obstacle)}" }
                }
                if more > 0 {
                    li { "+ {l.number(more)}" }
                }
            }
        }
    }
}
