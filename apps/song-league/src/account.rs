use crate::{
    join::{Problem, Waiting},
    server::{self, Fault, Me, Person},
};
use analytify_core::Moment;
use analytify_platform as platform;
use analytify_ui::{Confirm, Dialog, InviteLink, Language, use_lang, use_ui};
use dioxus::prelude::*;

/// A problem in one line, to show it without taking anything off the page.
pub fn message(fault: Fault, l: Language) -> String {
    let (title, text) = fault.explain(l);
    format!("{title}. {text}")
}

#[component]
pub fn AccountPage() -> Element {
    let l = use_lang();
    let mut loaded = use_resource(|| async {
        let me = server::me().await?;
        Ok::<_, Fault>((me, server::members().await?))
    });
    let answer = loaded.read().clone();
    let reload = move |()| loaded.restart();
    rsx! {
        match answer {
            None => rsx! { Waiting {} },
            Some(Err(fault)) => rsx! { Problem { fault, onretry: reload } },
            Some(Ok((me, people))) => rsx! {
                div { class: "stack narrow",
                    h1 { {l.t("Hallo", "Hi")} " {me.name}" }
                    Scrobbler { me: me.clone(), onchange: reload }
                    if me.owner {
                        Invite {}
                    }
                    Members { me, people, onchange: reload }
                    SignOut { onchange: reload }
                }
            },
        }
    }
}

/// How the scrobbler is doing, in one line.
fn state(me: &Me, l: Language) -> String {
    if me.plays == 0 {
        let text = if me.scrobbler {
            l.t(
                "Noch nichts angekommen, das zählt. Hör einen Song zu Ende und lade die Seite neu.",
                "Nothing that counts has arrived yet. Finish a song and reload the page.",
            )
        } else {
            l.t(
                "Noch kein Scrobbler verbunden.",
                "No scrobbler connected yet.",
            )
        };
        return text.into();
    }
    let noun = if me.plays == 1 { "Play" } else { "Plays" };
    let last = me.last_play_ms.map_or(String::new(), |ms| {
        let here = platform::now().offset_minutes;
        let at = Moment::from_utc(ms, here);
        let last = l.t("zuletzt am", "last on");
        format!(", {last} {} {}", l.day(at.date), at.clock())
    });
    format!("{} {noun}{last}", me.plays)
}

/// Something to paste elsewhere.
#[component]
fn ToCopy(label: String, text: String) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let value = text.clone();
    let copy = move |_| {
        let value = value.clone();
        async move {
            ui.say(if platform::copy_text(&value).await {
                l.t("Kopiert", "Copied")
            } else {
                l.t(
                    "Kopieren ging nicht. Markiere den Text und kopiere ihn selbst.",
                    "Could not copy. Select the text and copy it yourself.",
                )
            });
        }
    };
    rsx! {
        div { class: "to-copy",
            span { class: "grow",
                small { "{label}" }
                code { "{text}" }
            }
            button { r#type: "button", "aria-label": "{label}: {l.t(\"kopieren\", \"copy\")}", onclick: copy,
                {l.t("Kopieren", "Copy")}
            }
        }
    }
}

#[component]
fn Scrobbler(me: Me, onchange: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut key = use_signal(|| None::<String>);
    let create = move |_| async move {
        match server::new_key().await {
            Ok(made) => key.set(Some(made)),
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    let disconnect = move |_| async move {
        match server::remove_key().await {
            Ok(()) => {
                key.set(None);
                onchange.call(());
            }
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    let origin = platform::origin();
    let connected = me.scrobbler || key.read().is_some();
    rsx! {
        section { class: "panel stack scrobbler",
            h2 { {l.t("Dein Scrobbler", "Your scrobbler")} }
            p { class: "state", role: "status", {state(&me, l)} }
            p { {l.t(
                "Ein Scrobbler ist ein kleines Programm, das mitschreibt, was du hörst. Erst damit zählen deine Songs für die Liga. Plays aus Spotify zählen nicht und werden nicht gespeichert.",
                "A scrobbler is a small program that notes what you listen to. Your songs only count for the league with one. Plays from Spotify don’t count and are not saved.",
            )} }
            ul { class: "bullets",
                li { {l.t(
                    "Android: Nimm Pano Scrobbler von GitHub, nicht aus Google Play. Nur die Version von GitHub sagt dazu, welche App den Song gespielt hat. Ohne das zählt er nicht.",
                    "Android: use Pano Scrobbler from GitHub, not from Google Play. Only the version from GitHub says which app played a song. Without that it doesn’t count.",
                )} }
                li { {l.t(
                    "Browser am Computer: Nimm die Erweiterung Web Scrobbler.",
                    "Browser on a computer: use the extension Web Scrobbler.",
                )} }
            }
            if let Some(key) = key() {
                p { {l.t(
                    "Wähle im Scrobbler ListenBrainz mit eigener Adresse und füge beides ein. Der Schlüssel wird nur jetzt angezeigt.",
                    "In the scrobbler choose ListenBrainz with an address of your own and paste both. The key is only shown now.",
                )} }
                ToCopy { label: l.t("Schlüssel", "Key"), text: key }
                ToCopy { label: l.t("Adresse für Pano Scrobbler", "Address for Pano Scrobbler"), text: "{origin}/" }
                ToCopy { label: l.t("Adresse für Web Scrobbler", "Address for Web Scrobbler"), text: "{origin}/1/submit-listens" }
            } else if me.scrobbler {
                small { {l.t(
                    "Mit einem neuen Schlüssel funktioniert der alte nicht mehr.",
                    "A new key replaces the old one.",
                )} }
            }
            div { class: "actions",
                button { class: if !connected { "primary" }, r#type: "button", onclick: create,
                    if connected {
                        {l.t("Neuen Schlüssel erstellen", "Make a new key")}
                    } else {
                        {l.t("Schlüssel erstellen", "Make a key")}
                    }
                }
                if connected {
                    button { r#type: "button", onclick: disconnect,
                        {l.t("Scrobbler trennen", "Disconnect the scrobbler")}
                    }
                }
            }
        }
    }
}

/// Where an invitation opens. Browsers never send what follows the #, so it stands in no log.
pub fn address(link: &str) -> String {
    format!("{}/join#{link}", platform::origin())
}

#[component]
fn Invite() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut link = use_signal(|| None::<String>);
    let create = move |_| async move {
        match server::invite(None).await {
            Ok(made) => link.set(Some(address(&made))),
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    rsx! {
        section { class: "panel stack invite-friends",
            h2 { {l.t("Freunde einladen", "Invite friends")} }
            p { {l.t(
                "Jeder Link gilt für eine Person und eine Woche.",
                "Each link is for one person and lasts a week.",
            )} }
            if let Some(link) = link() {
                InviteLink { title: "Song League", link }
            }
            div { class: "actions",
                button { r#type: "button", onclick: create,
                    if link.read().is_some() {
                        {l.t("Noch eine Einladung", "Another invitation")}
                    } else {
                        {l.t("Einladung erstellen", "Make an invitation")}
                    }
                }
            }
        }
    }
}

#[component]
fn Members(me: Me, people: Vec<Person>, onchange: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut leaving = use_signal(|| None::<Person>);
    let mut link = use_signal(|| None::<(String, String)>);
    let own = me.id.clone();
    let remove = move |id: String| async move {
        match server::remove(&id).await {
            Ok(()) => onchange.call(()),
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    let renew = move |person: Person| async move {
        match server::invite(Some(&person.id)).await {
            Ok(made) => link.set(Some((person.name, address(&made)))),
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    rsx! {
        section { class: "panel stack",
            h2 { {l.t("Mitglieder", "Members")} small { " {people.len()}" } }
            ul { class: "members",
                for person in people {
                    {
                        let mine = person.id == me.id;
                        let (gone, back) = (person.clone(), person.clone());
                        rsx! {
                            li { key: "{person.id}",
                                span { class: "grow",
                                    "{person.name}"
                                    if person.owner {
                                        small { " · {l.t(\"verwaltet die Liga\", \"runs the league\")}" }
                                    }
                                }
                                if me.owner && !mine {
                                    button { class: "plain", r#type: "button", onclick: move |_| renew(back.clone()),
                                        {l.t("Neuer Link", "New link")}
                                    }
                                }
                                if me.owner != mine {
                                    button { class: "plain", r#type: "button", onclick: move |_| leaving.set(Some(gone.clone())),
                                        if mine {
                                            {l.t("Verlassen", "Leave")}
                                        } else {
                                            {l.t("Entfernen", "Remove")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(person) = leaving() {
                Confirm {
                    title: if person.id == own {
                        l.t("Liga verlassen?", "Leave the league?").to_string()
                    } else {
                        match l {
                            Language::De => format!("{} entfernen?", person.name),
                            Language::En => format!("Remove {}?", person.name),
                        }
                    },
                    text: l.t(
                        "Konto und alle Plays werden sofort gelöscht. Das lässt sich nicht rückgängig machen.",
                        "The account and all plays are deleted at once. This can’t be undone.",
                    ),
                    action: if person.id == own { l.t("Verlassen", "Leave") } else { l.t("Entfernen", "Remove") },
                    onclose: move |()| leaving.set(None),
                    onconfirm: move |()| {
                        spawn(remove(person.id.clone()));
                    },
                }
            }
            if let Some((name, link_for)) = link() {
                Dialog {
                    title: format!("{} {name}", l.t("Neuer Link für", "New link for")),
                    onclose: move |()| link.set(None),
                    p { {l.t(
                        "Für ein neues oder verlorenes Gerät. Wer ihn öffnet, ist dieses Mitglied, und alle anderen Geräte werden abgemeldet. Schick ihn nur dieser Person.",
                        "For a new or lost device. Whoever opens it is this member, and all other devices are signed out. Only send it to that person.",
                    )} }
                    InviteLink { title: "Song League", link: link_for }
                }
            }
        }
    }
}

#[component]
fn SignOut(onchange: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut asking = use_signal(|| false);
    let leave = move || async move {
        match server::sign_out().await {
            Ok(()) => onchange.call(()),
            Err(fault) => ui.say(message(fault, l)),
        }
    };
    rsx! {
        div { class: "actions",
            button { r#type: "button", onclick: move |_| asking.set(true),
                {l.t("Auf diesem Gerät abmelden", "Sign out on this device")}
            }
        }
        if asking() {
            Confirm {
                title: l.t("Abmelden?", "Sign out?"),
                text: l.t(
                    "Zurück kommst du nur mit einem neuen Link von der Person, die die Liga verwaltet.",
                    "You can only come back with a new link from the person who runs the league.",
                ),
                action: l.t("Abmelden", "Sign out"),
                onclose: move |()| asking.set(false),
                onconfirm: move |()| {
                    spawn(leave());
                },
            }
        }
    }
}
