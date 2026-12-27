use crate::{LIMITS, League, LeagueState, Member, screen::name};
use analytify_ui::{Confirm, Dialog, Dropdown, InviteLink, Language, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

/// A few zones to start with. The list follows once the server knows all of them.
const ZONES: [&str; 5] = [
    "Europe/Vienna",
    "Europe/London",
    "America/New_York",
    "America/Los_Angeles",
    "Asia/Tokyo",
];

/// The number of leagues alone is not enough, because one of them may have been left since.
fn free_id(leagues: &[League]) -> String {
    let mut ids = (1..=leagues.len() + 1).map(|number| format!("league-{number}"));
    let free = ids.find(|id| leagues.iter().all(|league| league.id != *id));
    free.expect("there is one more ID than leagues")
}

#[component]
pub fn Create(onclose: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<LeagueState>();
    let mut title = use_signal(String::new);
    let mut zone = use_signal(|| ZONES[0]);
    let mut limit = use_signal(|| 10_usize);
    let valid = !title.read().trim().is_empty() && LIMITS.contains(&limit());
    rsx! {
        Dialog { title: l.t("Neue Liga", "New league"), onclose,
            form {
                class: "stack",
                onsubmit: move |event| {
                    event.prevent_default();
                    let id = free_id(&state.leagues.read());
                    let me = Member {
                        id: 0,
                        name: String::new(),
                        is_me: true,
                        earlier_points: 0,
                    };
                    state
                        .leagues
                        .write()
                        .push(League {
                            id: id.clone(),
                            name: title.read().trim().to_string(),
                            zone: zone().to_string(),
                            limit: limit(),
                            owner: me.id,
                            members: vec![me],
                            picks: Vec::new(),
                            lists: Rc::default(),
                            closed: false,
                            invited_until: None,
                        });
                    state.current.set(Some(id));
                    onclose.call(());
                },
                label { class: "field",
                    "Name"
                    input { required: true, maxlength: "60", initial_value: "{title}", oninput: move |e| title.set(e.value()) }
                }
                div { class: "field",
                    span { "aria-hidden": "true", {l.t("Zeitzone für den Reset", "Time zone for the reset")} }
                    Dropdown {
                        class: "start",
                        title: l.t("Zeitzone für den Reset", "Time zone for the reset"),
                        options: ZONES.map(|zone| (zone, zone.to_string())).to_vec(),
                        value: zone(),
                        onchange: move |choice| zone.set(choice),
                    }
                }
                label { class: "field",
                    {l.t("Wie viele Leute, dich mitgezählt?", "How many people, including you?")}
                    input {
                        r#type: "number",
                        min: "{LIMITS.start()}",
                        max: "{LIMITS.end()}",
                        value: "{limit}",
                        oninput: move |e| limit.set(e.value().parse().unwrap_or(0)),
                    }
                    small { {l.t("2 bis 50", "2 to 50")} }
                }
                div { class: "actions end",
                    button { class: "primary", r#type: "submit", disabled: !valid, {l.t("Gründen", "Create")} }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum Asking {
    Leave,
    Close,
    Remove(usize),
    HandOver(usize),
}

#[component]
pub fn Manage(league: League, invite_link: String, onclose: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<LeagueState>();
    let mut asking = use_signal(|| None::<Asking>);
    let id = use_signal(|| league.id.clone());
    let owner = league.i_own_it();
    let count = league.members.len();
    let full = count >= league.limit;
    if let Some(question) = asking() {
        let who = |member| name(&league, member, l);
        let (title, text, action) = match &question {
            Asking::Leave => (
                l.t("Liga verlassen?", "Leave the league?").to_string(),
                l.t(
                    "Deine laufenden Picks sammeln keine Punkte mehr. Bisherige Ergebnisse der anderen bleiben.",
                    "Your running picks stop collecting points. The others keep their past results.",
                ),
                l.t("Verlassen", "Leave"),
            ),
            Asking::Close => (
                l.t("Liga schließen?", "Close the league?").to_string(),
                l.t(
                    "Neue Picks sind dann nicht mehr möglich. Die Ergebnisse bleiben zum Nachlesen.",
                    "New picks are no longer possible. The results stay readable.",
                ),
                l.t("Schließen", "Close league"),
            ),
            Asking::Remove(member) => (
                match l {
                    Language::De => format!("{} entfernen?", who(*member)),
                    Language::En => format!("Remove {}?", who(*member)),
                },
                l.t(
                    "Laufende Picks dieser Person sammeln keine Punkte mehr.",
                    "This person’s running picks stop collecting points.",
                ),
                l.t("Entfernen", "Remove"),
            ),
            Asking::HandOver(member) => (
                format!("{} {}", l.t("Liga übergeben an", "Hand the league to"), who(*member)),
                l.t(
                    "Danach verwaltet diese Person die Liga, nicht mehr du.",
                    "That person then manages the league instead of you.",
                ),
                l.t("Übergeben", "Hand over"),
            ),
        };
        return rsx! {
            Confirm {
                title,
                text,
                action,
                onclose: move |()| asking.set(None),
                onconfirm: move |()| match question {
                    Asking::Leave => {
                        state.leagues.write().retain(|l| l.id != *id.peek());
                        state.current.set(None);
                        onclose.call(());
                    }
                    Asking::Close => state.change(&id.peek(), |league| league.closed = true),
                    Asking::Remove(member) => {
                        state.change(&id.peek(), |league| {
                            league.remove(member);
                        });
                    }
                    Asking::HandOver(member) => {
                        state.change(&id.peek(), |league| league.hand_over(member));
                    }
                },
            }
        };
    }
    rsx! {
        Dialog { title: league.name.clone(), onclose,
            section { class: "stack tight",
                h3 { {l.t("Mitglieder", "Members")} small { " {count} / {league.limit}" } }
                ul { class: "members",
                    for member in league.members.iter() {
                        {
                            let member_id = member.id;
                            rsx! {
                                li { key: "{member_id}",
                                    span { class: "grow",
                                        {name(&league, member_id, l)}
                                        if member_id == league.owner {
                                            small { " · {l.t(\"verwaltet die Liga\", \"runs the league\")}" }
                                        }
                                    }
                                    if owner && !member.is_me && !league.closed {
                                        button { class: "plain", r#type: "button", onclick: move |_| asking.set(Some(Asking::HandOver(member_id))),
                                            {l.t("Übergeben", "Hand over")}
                                        }
                                        button { class: "plain", r#type: "button", onclick: move |_| asking.set(Some(Asking::Remove(member_id))),
                                            {l.t("Entfernen", "Remove")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if owner && !league.closed {
                label { class: "field",
                    {l.t("Höchstens so viele Leute", "At most this many people")}
                    input {
                        r#type: "number",
                        min: "{count.max(*LIMITS.start())}",
                        max: "{LIMITS.end()}",
                        value: "{league.limit}",
                        onchange: move |event| {
                            if let Ok(limit) = event.value().parse() {
                                state.change(&id.peek(), |league| league.set_limit(limit));
                            }
                        },
                    }
                }
                details {
                    summary { {l.t("Leute einladen", "Invite people")} }
                    if full {
                        p { {l.t("Die Liga ist voll. Erhöhe zuerst die Grenze.", "The league is full. Raise the limit first.")} }
                    } else {
                        InviteLink {
                            title: league.name.clone(),
                            link: "{invite_link}/league?invite=sample",
                        }
                        p { class: "note",
                            {l.t("Beispiel: Der Link lädt noch niemanden ein.", "Sample: the link does not invite anyone yet.")}
                        }
                    }
                }
            }
            section { class: "stack tight",
                h3 { {l.t("So funktioniert es", "How it works")} }
                ul { class: "bullets",
                    li { {l.t("Ein Song pro Person und Woche, von Freitag bis Freitag.", "One song per person and week, from Friday to Friday.")} }
                    li {
                        {l.t(
                            "Er muss bei mehr als der Hälfte der anderen fehlen und darf bei niemandem in den Top 20 sein.",
                            "It has to be missing from more than half of the others’ lists and can’t be in anyone’s top 20.",
                        )}
                    }
                    li {
                        {l.t(
                            "Jeden Tag zählt für jede andere Person: Länge der Liste − Platz + 1. Deine eigene Liste zählt nie.",
                            "Every day counts for every other person: list size − rank + 1. Your own list never counts.",
                        )}
                    }
                    li { {l.t("Alle Picks einer Woche enden am vierten Freitag danach.", "All picks of a week end on the fourth Friday after it.")} }
                }
            }
            div { class: "actions",
                button { r#type: "button", disabled: owner && !league.closed, onclick: move |_| asking.set(Some(Asking::Leave)),
                    {l.t("Liga verlassen …", "Leave league…")}
                }
                if owner && !league.closed {
                    button { r#type: "button", onclick: move |_| asking.set(Some(Asking::Close)),
                        {l.t("Liga schließen …", "Close league…")}
                    }
                }
            }
            if owner && !league.closed {
                p { class: "note",
                    {l.t(
                        "Zum Verlassen übergib die Liga zuerst an jemand anderen, oder schließe sie.",
                        "To leave, hand the league to someone else first, or close it.",
                    )}
                }
            }
        }
    }
}
