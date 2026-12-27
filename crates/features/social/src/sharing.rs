use crate::{Direction, Item, Person, Share, SocialState, Status, Step, friends::Face};
use analytify_core::{Date, Owner, Period, Playlist};
use analytify_ui::{
    Confirm, Cover, Dialog, Feature, Icon, Language, Link, LoadState, Notice, OneOf, PageHead,
    PanelHead, Segmented, Symbol, use_load, use_ui,
};
use dioxus::prelude::*;

/// Who can see what. Every access belongs to one person and can be ended here.
#[component]
pub fn SharingScreen() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<SocialState>();
    let mut social = state.social;
    let mut ending = use_signal(|| None::<Share>);
    let mut viewing = use_signal(|| None::<Share>);
    let data = social.read();
    let has_friends = !data.friends.is_empty();
    let of = |step: Step| -> Vec<Share> {
        let shares = data.shares.iter().filter(|s| s.next_step() == step);
        shares.cloned().collect()
    };
    let (decisions, waiting, active) = (of(Step::You), of(Step::Them), of(Step::Nobody));
    let pending = decisions.len() + waiting.len();
    let groups = [
        (Direction::Mine, l.t("Von mir geteilt", "Shared by me")),
        (Direction::Theirs, l.t("Mit mir geteilt", "Shared with me")),
    ];
    rsx! {
        PageHead { feature: Feature::Sharing }
        div { class: "share-actions",
            button {
                r#type: "button",
                disabled: !has_friends,
                onclick: move |_| state.sharing.set(Some(Default::default())),
                Symbol { icon: Icon::Plus }
                {l.t("Teilen", "Share")}
            }
            button {
                r#type: "button",
                disabled: !has_friends,
                onclick: move |_| state.requesting.set(Some(Default::default())),
                Symbol { icon: Icon::Send }
                {l.t("Anfragen", "Request")}
            }
        }
        if !has_friends {
            Notice {
                title: l.t("Zum Teilen brauchst du Freunde", "You need friends to share with"),
                Link { class: "button primary", to: "/friends", {l.t("Freunde öffnen", "Open friends")} }
            }
        }
        if pending > 0 {
            section { class: "panel pending",
                PanelHead { title: l.t("Ausstehend", "Pending"), count: pending }
                for share in decisions {
                    div { key: "{share.id}", class: "decision",
                        Face { person: share.person.clone() }
                        span { class: "grow",
                            strong { {question(&share, l)} }
                            small { {terms(&share, l)} }
                        }
                        div { class: "actions",
                            button {
                                class: "primary",
                                r#type: "button",
                                onclick: move |_| social.write().answer_share(share.id, true),
                                {l.t("Annehmen", "Accept")}
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| social.write().answer_share(share.id, false),
                                {l.t("Ablehnen", "Decline")}
                            }
                        }
                    }
                }
                for share in waiting {
                    div { key: "{share.id}", class: "decision",
                        Face { person: share.person.clone() }
                        span { class: "grow",
                            strong { {item_name(&share.item, l)} }
                            small {
                                "{share.person.name} · {l.t(\"wartet auf Antwort\", \"waiting for an answer\")}"
                            }
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                social.write().end_share(share.id);
                                ui.say(l.t("Zurückgezogen", "Withdrawn"));
                            },
                            {l.t("Zurückziehen", "Withdraw")}
                        }
                    }
                }
            }
        }
        div { class: "pair",
            for (direction , title) in groups {
                section { key: "{title}", class: "panel",
                    PanelHead { title }
                    if !active.iter().any(|s| s.direction == direction) {
                        p { class: "quiet", {l.t("Nichts aktiv.", "Nothing active.")} }
                    } else {
                        ul { class: "collection rows people",
                            for share in active.iter().filter(|s| s.direction == direction).cloned() {
                                li { key: "{share.id}", class: "item",
                                    Face { person: share.person.clone() }
                                    span { class: "grow entry",
                                        strong { "{share.person.name}" }
                                        small { {item_name(&share.item, l)} }
                                        small { {terms(&share, l)} }
                                    }
                                    span { class: "aside",
                                        OpenShare { share: share.clone(), onview: move |share| viewing.set(Some(share)) }
                                        button {
                                            class: "plain",
                                            r#type: "button",
                                            onclick: move |_| ending.set(Some(share.clone())),
                                            {l.t("Beenden …", "End…")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if state.sharing.read().is_some() {
            ShareForm {}
        }
        if state.requesting.read().is_some() {
            RequestForm {}
        }
        if let Some(share) = viewing() {
            SharedStats { share, onclose: move |()| viewing.set(None) }
        }
        if let Some(share) = ending() {
            Confirm {
                title: l.t("Freigabe beenden?", "End this share?"),
                text: match l {
                    Language::De => format!(
                        "{}: {}. Der Zugriff endet sofort. Kopien, die schon bei Spotify liegen, bleiben.",
                        share.person.name,
                        item_name(&share.item, l),
                    ),
                    Language::En => format!(
                        "{}: {}. Access ends now. Copies already saved at Spotify stay.",
                        share.person.name,
                        item_name(&share.item, l),
                    ),
                },
                action: l.t("Beenden", "End"),
                onclose: move |()| ending.set(None),
                onconfirm: move |()| {
                    social.write().end_share(share.id);
                    ui.say(l.t("Freigabe beendet", "Share ended"));
                },
            }
        }
    }
}

fn item_name(item: &Item, l: Language) -> String {
    match item {
        Item::Playlist { name, .. } => format!("Playlist {}", l.quoted(name)),
        Item::Stats(period) => format!("Stats, {}", l.period(*period)),
    }
}

fn question(share: &Share, l: Language) -> String {
    let (name, item) = (&share.person.name, item_name(&share.item, l));
    match (share.status, l) {
        (Status::Requested, Language::De) => format!("{name} möchte sehen: {item}"),
        (Status::Requested, Language::En) => format!("{name} would like to see: {item}"),
        (_, Language::De) => format!("{name} teilt mit dir: {item}"),
        (_, Language::En) => format!("{name} shares with you: {item}"),
    }
}

/// What the other side can do and for how long.
fn terms(share: &Share, l: Language) -> String {
    let what = match share.item {
        Item::Playlist { .. } => l.t("Aktualisiert sich", "Stays up to date"),
        Item::Stats(_) => l.t("Nur ansehen, ohne Verlauf", "View only, without history"),
    };
    let until = match share.until {
        Some(day) => format!("{} {}", l.t("bis", "until"), l.full_day(day)),
        None => l.t("ohne Enddatum", "no end date").to_string(),
    };
    format!("{what} · {until}")
}

#[component]
fn OpenShare(share: Share, onview: EventHandler<Share>) -> Element {
    let l = use_ui().language();
    if share.direction == Direction::Mine {
        return rsx! {};
    }
    match share.item.clone() {
        Item::Playlist { id, .. } => rsx! {
            Link { class: "button", to: "/playlists/{id}", {l.t("Öffnen", "Open")} }
        },
        Item::Stats(_) => rsx! {
            button { r#type: "button", onclick: move |_| onview.call(share.clone()), {l.t("Öffnen", "Open")} }
        },
    }
}

/// Someone else's ranking. The heading always says whose it is.
#[component]
fn SharedStats(share: Share, onclose: EventHandler<()>) -> Element {
    let l = use_ui().language();
    let title = match l {
        Language::De => format!("Stats von {}", share.person.name),
        Language::En => format!("Stats of {}", share.person.name),
    };
    rsx! {
        Dialog { title, onclose,
            p { class: "note", {terms(&share, l)} }
            if share.ranking.is_empty() {
                Notice { title: l.t("Noch kein Ranking gespeichert", "No ranking saved yet") }
            }
            ol { class: "collection rows",
                for (index , track) in share.ranking.iter().enumerate() {
                    li { key: "{track.id}", class: "item",
                        strong { class: "numbers", "{index + 1}" }
                        Cover { art: track.album.art.clone(), name: track.title.clone(), url: track.url.clone() }
                        span { class: "entry",
                            strong { "{track.title}" }
                            small { {track.artist_names()} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PeopleChoice(chosen: Option<String>, onchoose: EventHandler<Person>) -> Element {
    let l = use_ui().language();
    let friends = use_context::<SocialState>().social.read().friends.clone();
    rsx! {
        fieldset {
            legend { {l.t("Mit wem?", "With whom?")} }
            for person in friends {
                OneOf {
                    key: "{person.id}",
                    group: "person",
                    checked: chosen.as_ref() == Some(&person.id),
                    onclick: {
                        let person = person.clone();
                        move |()| onchoose.call(person.clone())
                    },
                    "{person.name}"
                }
            }
        }
    }
}

#[component]
fn UntilField(until: Option<Date>, onchange: EventHandler<Option<Date>>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let today = ui.source.read().today();
    let value = until.map(|d| d.to_string()).unwrap_or_default();
    let over = until.is_some_and(|day| day < today);
    rsx! {
        label { class: "field",
            {l.t("Letzter Tag (optional)", "Last day (optional)")}
            input {
                r#type: "date",
                min: "{today}",
                value: "{value}",
                "aria-invalid": over,
                oninput: move |event| onchange.call(Date::parse(&event.value())),
            }
            // Leaving such a day out would mean access without an end.
            if over {
                small { class: "problem", role: "alert",
                    {l.t("Dieser Tag ist schon vorbei.", "This day is already over.")}
                }
            }
        }
    }
}

#[component]
fn ShareForm() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<SocialState>();
    let mut until = use_signal(|| None::<Date>);
    let library = use_load(|| (), |source, ()| source.playlists());
    let draft = (state.sharing)().unwrap_or_default();
    let stats = matches!(draft.item, Some(Item::Stats(_)));
    let data = library.data.read();
    let own: Vec<Playlist> = data
        .iter()
        .flatten()
        .filter(|p| p.owner == Owner::Me)
        .cloned()
        .collect();
    let mut choose = move |item: Item| {
        if let Some(draft) = state.sharing.write().as_mut() {
            draft.item = Some(item);
        }
    };
    let today = ui.source.read().today();
    let ends_in_time = until().is_none_or(|day| day >= today);
    let complete = draft.person.is_some() && draft.item.is_some() && ends_in_time;
    rsx! {
        Dialog {
            title: l.t("Privat teilen", "Share privately"),
            onclose: move |()| state.sharing.set(None),
            PeopleChoice {
                chosen: draft.person.clone(),
                onchoose: move |person: Person| {
                    if let Some(draft) = state.sharing.write().as_mut() {
                        draft.person = Some(person.id);
                    }
                },
            }
            fieldset {
                legend { {l.t("Was?", "What?")} }
                OneOf { group: "item", checked: stats, onclick: move |()| choose(Item::Stats(Period::FourWeeks)),
                    {l.t("Meine Stats", "My stats")}
                    small { {l.t("Gespeicherte Rankings, nie der Verlauf", "Saved rankings, never the history")} }
                }
                if let Some(Item::Stats(period)) = &draft.item {
                    Segmented {
                        label: l.t("Zeitraum", "Period"),
                        options: Period::ALL.map(|p| (p, l.period(p).to_string())).to_vec(),
                        value: *period,
                        onchange: move |period| choose(Item::Stats(period)),
                    }
                }
                LoadState { of: library }
                for playlist in own {
                    {
                        let item = Item::Playlist {
                            id: playlist.id.clone(),
                            name: l.playlist(&playlist),
                        };
                        rsx! {
                            OneOf {
                                key: "{playlist.id}",
                                group: "item",
                                checked: draft.item.as_ref() == Some(&item),
                                onclick: move |()| choose(item.clone()),
                                {l.playlist(&playlist)}
                            }
                        }
                    }
                }
            }
            UntilField { until: until(), onchange: move |day| until.set(day) }
            div { class: "actions end",
                button {
                    class: "primary",
                    r#type: "button",
                    disabled: !complete,
                    onclick: move |_| {
                        send(state, draft.person.as_deref(), draft.item.clone(), Direction::Mine, until());
                        state.sharing.set(None);
                        ui.say(l.t("Angeboten. Der Zugriff beginnt, wenn die Person annimmt.", "Offered. Access starts once they accept."));
                    },
                    Symbol { icon: Icon::Sharing }
                    {l.t("Anbieten", "Offer")}
                }
            }
        }
    }
}

fn send(
    state: SocialState,
    person: Option<&str>,
    item: Option<Item>,
    direction: Direction,
    until: Option<Date>,
) {
    let mut social = state.social;
    let person = {
        let social = social.peek();
        let found = social
            .friends
            .iter()
            .find(|p| Some(p.id.as_str()) == person);
        found.cloned()
    };
    let Some((person, item)) = person.zip(item) else {
        return;
    };
    social.write().add_share(person, item, direction, until);
}

#[component]
fn RequestForm() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<SocialState>();
    let mut period = use_signal(Period::default);
    let draft = (state.requesting)().unwrap_or_default();
    let missing = draft.person.is_none();
    rsx! {
        Dialog {
            title: l.t("Stats anfragen", "Request stats"),
            onclose: move |()| state.requesting.set(None),
            PeopleChoice {
                chosen: draft.person.clone(),
                onchoose: move |person: Person| {
                    if let Some(draft) = state.requesting.write().as_mut() {
                        draft.person = Some(person.id);
                    }
                },
            }
            Segmented {
                label: l.t("Zeitraum", "Period"),
                options: Period::ALL.map(|p| (p, l.period(p).to_string())).to_vec(),
                value: period(),
                onchange: move |p| period.set(p),
            }
            p { class: "note",
                {l.t(
                    "Die Person entscheidet selbst und kann ablehnen. Du siehst nur Rankings, nie den Verlauf.",
                    "They decide and can decline. You only see rankings, never the history.",
                )}
            }
            div { class: "actions end",
                button {
                    class: "primary",
                    r#type: "button",
                    disabled: missing,
                    onclick: move |_| {
                        let item = Some(Item::Stats(period()));
                        send(state, draft.person.as_deref(), item, Direction::Theirs, None);
                        state.requesting.set(None);
                        ui.say(l.t("Anfrage gesendet", "Request sent"));
                    },
                    {l.t("Anfragen", "Send request")}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_item_is_named_the_way_its_language_does() {
        let playlist = Item::Playlist {
            id: "night".into(),
            name: "Night Drive".into(),
        };
        assert_eq!(item_name(&playlist, Language::De), "Playlist „Night Drive“");
        assert_eq!(item_name(&playlist, Language::En), "Playlist “Night Drive”");
        let stats = Item::Stats(Period::SixMonths);
        assert_eq!(item_name(&stats, Language::En), "Stats, 6 months");
    }
}
