use crate::{Person, SocialState};
use analytify_core::matches;
use analytify_ui::{
    Collection, Confirm, Dialog, Feature, Icon, InviteLink, Language, Link, Notice, PageHead,
    PanelHead, Popover, SearchField, Switch, Symbol, open_page, use_ui,
};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
enum Asking {
    Remove(Person),
    Block(Person),
    Unblock(Person),
    Report(Person),
}

/// Friends and requests. `onreport` receives the name and what happened.
#[component]
pub fn FriendsScreen(
    /// The address of an invitation, without its code.
    invite_link: String,
    onreport: EventHandler<(String, String)>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<SocialState>();
    let mut social = state.social;
    let mut invite = use_signal(|| 1_u32);
    let mut inviting = use_signal(|| false);
    let mut asking = use_signal(|| None::<Asking>);
    let data = social.read();
    let query = (state.query)();
    let found: Vec<_> = data
        .friends
        .iter()
        .filter(|p| matches(&query, &[&p.name]))
        .cloned()
        .collect();
    let has_requests = !data.incoming.is_empty() || !data.sent.is_empty();
    rsx! {
        PageHead { feature: Feature::Friends }
        div { class: if has_requests { "beside" } else { "stack" },
            if has_requests {
                section { class: "panel requests",
                    if !data.incoming.is_empty() {
                        PanelHead {
                            title: if data.incoming.len() == 1 {
                                l.t("Offene Anfrage", "Pending request")
                            } else {
                                l.t("Offene Anfragen", "Pending requests")
                            },
                            count: data.incoming.len(),
                        }
                        for person in data.incoming.iter().cloned() {
                            div { key: "{person.id}", class: "request",
                                div { class: "line",
                                    Face { person: person.clone() }
                                    strong { class: "grow", "{person.name}" }
                                    button {
                                        class: "plain quiet",
                                        r#type: "button",
                                        onclick: {
                                            let person = person.clone();
                                            move |_| asking.set(Some(Asking::Block(person.clone())))
                                        },
                                        {l.t("Blockieren", "Block")}
                                    }
                                }
                                div { class: "reply",
                                    button {
                                        class: "primary",
                                        r#type: "button",
                                        onclick: {
                                            let id = person.id.clone();
                                            move |_| social.write().answer_request(&id, true)
                                        },
                                        {l.t("Annehmen", "Accept")}
                                    }
                                    button {
                                        r#type: "button",
                                        onclick: move |_| social.write().answer_request(&person.id, false),
                                        {l.t("Ablehnen", "Decline")}
                                    }
                                }
                            }
                        }
                        p { class: "note",
                            {l.t(
                                "Annehmen teilt noch nichts. Freigaben entscheidest du einzeln.",
                                "Accepting shares nothing yet. You decide about each share.",
                            )}
                        }
                    }
                    if !data.sent.is_empty() {
                        details { class: "sent",
                            summary {
                                Symbol { icon: Icon::Send }
                                span { class: "grow", {l.t("Gesendete Einladungen", "Sent invitations")} }
                                span { class: "count", "{data.sent.len()}" }
                            }
                            for person in data.sent.iter().cloned() {
                                div { key: "{person.id}", class: "line",
                                    Face { person: person.clone() }
                                    span { class: "grow",
                                        strong { "{person.name}" }
                                        small { {l.t("wartet auf Antwort", "waiting for an answer")} }
                                    }
                                    button {
                                        r#type: "button",
                                        onclick: move |_| social.write().cancel_request(&person.id),
                                        {l.t("Zurückziehen", "Withdraw")}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section { class: "panel stack contacts",
                PanelHead { title: Feature::Friends.name(l), count: data.friends.len(),
                    Popover {
                        title: l.t("Freund hinzufügen", "Add a friend"),
                        icon: Icon::UserPlus,
                        text: l.t("Freund hinzufügen", "Add friend"),
                        open: inviting,
                        p {
                            {l.t(
                                "Eine Person kann den Code einmal verwenden. Danach bestätigst du die Anfrage.",
                                "One person can use the code once. You then confirm their request.",
                            )}
                        }
                        InviteLink {
                            title: l.t("Vergleichen wir unsere Musik in Analytify?", "Want to compare our music in Analytify?"),
                            link: "{invite_link}/friends?invite=sample-{invite}",
                        }
                        p { class: "note",
                            {l.t("Beispiel: Der Link lädt noch niemanden ein.", "Sample: the link does not invite anyone yet.")}
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                invite += 1;
                                inviting.set(false);
                                ui.say(l.t("Einladung zurückgezogen", "Invitation cancelled"));
                            },
                            {l.t("Einladung zurückziehen", "Cancel invitation")}
                        }
                    }
                }
                if data.friends.is_empty() {
                    Notice {
                        title: l.t("Noch keine Freunde hier", "No friends here yet"),
                        text: l.t(
                            "Teile deinen Link, um jemanden einzuladen.",
                            "Share your link to invite someone.",
                        ),
                    }
                } else {
                    SearchField {
                        label: l.t("Freunde suchen", "Search friends"),
                        value: query,
                        oninput: move |text| state.query.set(text),
                    }
                    if found.is_empty() {
                        Notice { title: l.t("Niemand heißt so", "Nobody by that name") }
                    }
                    Collection { feature: Feature::Friends, class: "contents people",
                        for person in found {
                            {
                                let open = state.open_friend.read().as_ref() == Some(&person.id);
                                let id = person.id.clone();
                                rsx! {
                                    li {
                                        key: "{person.id}",
                                        class: "item wide",
                                        class: if open { "active" },
                                        Face { person: person.clone() }
                                        button {
                                            class: "entry",
                                            r#type: "button",
                                            "aria-expanded": open,
                                            onclick: move |_| state.open_friend.set((!open).then(|| id.clone())),
                                            strong { "{person.name}" }
                                            small { {shares_text(data.shares_with(&person.id), l)} }
                                        }
                                        if open {
                                            FriendActions {
                                                person: person.clone(),
                                                onask: move |question| asking.set(Some(question)),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if !data.blocked.is_empty() {
                    details {
                        summary { {l.t("Blockiert", "Blocked")} " ({data.blocked.len()})" }
                        for person in data.blocked.iter().cloned() {
                            div { key: "{person.id}", class: "line between",
                                strong { "{person.name}" }
                                button {
                                    r#type: "button",
                                    onclick: move |_| asking.set(Some(Asking::Unblock(person.clone()))),
                                    {l.t("Freigeben …", "Unblock…")}
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(question) = asking() {
            Question { question, onreport, onclose: move |()| asking.set(None) }
        }
    }
}

fn shares_text(count: usize, l: Language) -> String {
    match count {
        0 => l.t("Nichts geteilt", "Nothing shared").to_string(),
        n => l.count(n, ("Freigabe", "Freigaben"), ("share", "shares")),
    }
}

/// People have no picture here, so everyone gets their initial.
#[component]
pub fn Face(person: Person) -> Element {
    rsx! {
        span { class: "face", "aria-hidden": "true",
            {person.name.chars().take(1).flat_map(char::to_uppercase).collect::<String>()}
        }
    }
}

#[component]
fn FriendActions(person: Person, onask: EventHandler<Asking>) -> Element {
    let l = use_ui().language();
    let state = use_context::<SocialState>();
    let id = person.id.clone();
    let (remove, block, report) = (person.clone(), person.clone(), person);
    rsx! {
        div { class: "expanded stack tight",
            div { class: "actions",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        state.share_with(&id);
                        open_page(Feature::Sharing.path());
                    },
                    {l.t("Etwas teilen", "Share something")}
                }
                Link { class: "button", to: Feature::Compare.path(), {l.t("Playlists vergleichen", "Compare playlists")} }
                Link { class: "button", to: Feature::League.path(), {l.t("In die Liga einladen", "Invite to a league")} }
            }
            div { class: "actions",
                button { class: "plain", r#type: "button", onclick: move |_| onask.call(Asking::Remove(remove.clone())),
                    {l.t("Entfernen …", "Remove…")}
                }
                button { class: "plain", r#type: "button", onclick: move |_| onask.call(Asking::Block(block.clone())),
                    {l.t("Blockieren …", "Block…")}
                }
                button { class: "plain", r#type: "button", onclick: move |_| onask.call(Asking::Report(report.clone())),
                    {l.t("Melden …", "Report…")}
                }
            }
        }
    }
}

/// `Lena blockieren?` in German, `Block Lena?` in English.
fn about(l: Language, person: &Person, de: &str, en: &str, end: &str) -> String {
    match l {
        Language::De => format!("{} {de}", person.name),
        Language::En => format!("{en} {}{end}", person.name),
    }
}

#[component]
fn Question(
    question: Asking,
    onreport: EventHandler<(String, String)>,
    onclose: EventHandler<()>,
) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut social = use_context::<SocialState>().social;
    let mut end_shares = use_signal(|| true);
    let mut text = use_signal(String::new);
    match question {
        Asking::Block(person) => rsx! {
            Confirm {
                title: about(l, &person, "blockieren?", "Block", "?"),
                text: l.t(
                    "Ihr könnt euch nicht mehr schreiben oder einladen. Alle Freigaben zwischen euch enden sofort.",
                    "You can no longer contact or invite each other. Every share between you ends now.",
                ),
                action: l.t("Blockieren", "Block"),
                onclose,
                onconfirm: move |()| social.write().block(&person.id),
            }
        },
        Asking::Unblock(person) => rsx! {
            Confirm {
                title: about(l, &person, "freigeben?", "Unblock", "?"),
                text: l.t(
                    "Anfragen sind dann wieder möglich. Freundschaft und alte Freigaben kommen nicht zurück.",
                    "Requests are possible again. The friendship and old shares do not come back.",
                ),
                action: l.t("Freigeben", "Unblock"),
                onclose,
                onconfirm: move |()| social.write().unblock(&person.id),
            }
        },
        Asking::Remove(person) => {
            let shares = social.read().shares_with(&person.id);
            rsx! {
                Dialog { title: about(l, &person, "entfernen?", "Remove", "?"), onclose,
                    if shares > 0 {
                        p {
                            {l.t("Zwischen euch gibt es noch: ", "Still between you: ")}
                            strong { {shares_text(shares, l)} }
                        }
                        Switch {
                            label: l.t("Freigaben auch beenden", "Also end the shares"),
                            hint: l.t(
                                "Sonst bleiben sie bestehen, bis du sie unter Freigaben beendest.",
                                "Otherwise they stay until you end them under Sharing.",
                            ),
                            checked: end_shares(),
                            onchange: move |on| end_shares.set(on),
                        }
                    }
                    div { class: "actions end",
                        button { r#type: "button", onclick: move |_| onclose.call(()), {l.t("Abbrechen", "Cancel")} }
                        button {
                            class: "primary",
                            r#type: "button",
                            onclick: move |_| {
                                social.write().remove_friend(&person.id, end_shares());
                                onclose.call(());
                            },
                            {l.t("Entfernen", "Remove")}
                        }
                    }
                }
            }
        }
        Asking::Report(person) => rsx! {
            Dialog { title: about(l, &person, "melden", "Report", ""), onclose,
                label { class: "field",
                    {l.t("Was ist passiert?", "What happened?")}
                    textarea { rows: "4", maxlength: "1000", initial_value: "{text}", oninput: move |e| text.set(e.value()) }
                    small {
                        {l.t(
                            "Das lesen nur die Leute, die Analytify betreiben. Die gemeldete Person erfährt es nicht.",
                            "Only the people running Analytify read this. The reported person is not told.",
                        )}
                    }
                }
                div { class: "actions end",
                    button {
                        class: "primary",
                        r#type: "button",
                        disabled: text.read().trim().is_empty(),
                        onclick: move |_| {
                            onreport.call((person.name.clone(), text()));
                            onclose.call(());
                            ui.say(l.t("Beispiel: Die Meldung liegt jetzt unter Admin-Einstellungen.", "Sample: the report is now under Admin settings."));
                        },
                        {l.t("Melden", "Send report")}
                    }
                }
            }
        },
    }
}
