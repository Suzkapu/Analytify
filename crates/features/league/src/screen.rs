use crate::{
    JoinProblem, League, LeagueState, Pick,
    manage::{Create, Manage},
    pick_form::PickForm,
    round_start,
    table::{Podium, Points, Table},
};
use analytify_core::Date;
use analytify_ui::{
    Collection, Cover, Dialog, Feature, Icon, Language, Notice, PageHead, Symbol, use_ui,
};
use dioxus::prelude::*;

pub(crate) fn name(league: &League, member: usize, l: Language) -> String {
    match league.member(member) {
        Some(m) if m.is_me => l.t("Du", "You").to_string(),
        Some(m) => m.name.clone(),
        None => l.t("Ehemaliges Mitglied", "Former member").to_string(),
    }
}

#[derive(Clone, PartialEq)]
enum Open {
    Create,
    Manage,
    Pick,
    Table,
    Points(Pick),
}

/// The current week of one league. `open` is false while the service has leagues switched off.
#[component]
pub fn LeagueScreen(open: bool, invite_link: String) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<LeagueState>();
    let mut prefs = ui.prefs;
    let mut dialog = use_signal(|| None::<Open>);
    let today = ui.source.read().today();
    let favourite = prefs.read().favourite_league.clone();
    let league = state.shown(favourite.as_deref());
    let invitations: Vec<_> = {
        let leagues = state.leagues.read();
        let pending = leagues.iter().filter(|l| l.invited_until.is_some());
        pending.cloned().collect()
    };
    let is_favourite = league
        .as_ref()
        .is_some_and(|l| favourite.as_ref() == Some(&l.id));
    let joined = state.joined();
    let star_id = league.as_ref().map(|l| l.id.clone());

    rsx! {
        PageHead {
            feature: Feature::League,
            note: league.as_ref().map(|l| l.name.clone()).unwrap_or_default(),
            if let Some(id) = star_id {
                button {
                    class: if is_favourite { "icon-button accent" } else { "icon-button" },
                    r#type: "button",
                    "aria-pressed": is_favourite,
                    "aria-label": l.t("Diese Liga zuerst zeigen", "Show this league first"),
                    title: l.t("Diese Liga zuerst zeigen", "Show this league first"),
                    onclick: move |_| {
                        prefs.write().favourite_league = (!is_favourite).then(|| id.clone());
                    },
                    Symbol { icon: if is_favourite { Icon::StarFilled } else { Icon::Star } }
                }
            }
        }
        if !open {
            Notice {
                title: l.t("Song League macht gerade Pause", "Song League is paused"),
                text: l.t(
                    "Neue Ligen und Picks sind abgeschaltet. Bisherige Ergebnisse bleiben sichtbar.",
                    "New leagues and picks are switched off. Past results stay visible.",
                ),
            }
        }
        for invitation in invitations {
            Invitation { key: "{invitation.id}", league: invitation, today, open }
        }
        if let Some(league) = league {
            Week {
                league: league.clone(),
                today,
                open,
                onpick: move |()| dialog.set(Some(Open::Pick)),
            }
            div { class: "week",
                Recommendations {
                    league: league.clone(),
                    today,
                    onpoints: move |pick| dialog.set(Some(Open::Points(pick))),
                }
                section { class: "stack tight",
                    h2 { {l.t("Wer führt?", "Who is ahead?")} }
                    Podium { league: league.clone(), today, onopen: move |()| dialog.set(Some(Open::Table)) }
                }
            }
            div { class: "toolbar",
                label { class: "league-choice",
                    span { {l.t("Liga", "League")} }
                    select {
                        value: "{league.id}",
                        onchange: move |event| state.current.set(Some(event.value())),
                        for option in joined {
                            option { key: "{option.id}", value: "{option.id}", selected: option.id == league.id, "{option.name}" }
                        }
                    }
                }
                button { r#type: "button", onclick: move |_| dialog.set(Some(Open::Manage)),
                    {l.t("Mitglieder und Regeln", "Members and rules")}
                }
                button { r#type: "button", disabled: !open, onclick: move |_| dialog.set(Some(Open::Create)),
                    {l.t("Neue Liga", "New league")}
                }
            }
            match dialog() {
                Some(Open::Pick) => rsx! {
                    PickForm { league: league.clone(), today, onclose: move |()| dialog.set(None) }
                },
                Some(Open::Manage) => rsx! {
                    Manage { league: league.clone(), invite_link, onclose: move |()| dialog.set(None) }
                },
                Some(Open::Table) => rsx! {
                    Dialog { title: l.t("Tabelle", "Standings"), onclose: move |()| dialog.set(None),
                        Table { league: league.clone(), today }
                    }
                },
                Some(Open::Points(pick)) => rsx! {
                    Dialog {
                        title: l.t("Woher kommen die Punkte?", "Where do the points come from?"),
                        onclose: move |()| dialog.set(None),
                        Points { league: league.clone(), pick, today }
                    }
                },
                _ => rsx! {},
            }
        } else {
            Notice {
                title: l.t("Empfiehl einen Song, den noch niemand kennt", "Recommend a song nobody knows yet"),
                text: l.t(
                    "Jede Woche ein Song. Landet er in den Top-Songs der anderen, bekommst du Punkte. Niemand muss abstimmen.",
                    "One song a week. You get points when it reaches the others’ top songs. Nobody has to vote.",
                ),
                button {
                    class: "primary",
                    r#type: "button",
                    disabled: !open,
                    onclick: move |_| dialog.set(Some(Open::Create)),
                    {l.t("Liga gründen", "Create a league")}
                }
            }
        }
        if dialog() == Some(Open::Create) {
            Create { onclose: move |()| dialog.set(None) }
        }
    }
}

/// Everything someone should know before joining.
#[component]
fn Invitation(league: League, today: Date, open: bool) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<LeagueState>();
    let problem = league.join_problem(today).map(|problem| match problem {
        JoinProblem::Full => l.t("Die Liga ist voll.", "The league is full."),
        JoinProblem::Closed => l.t("Die Liga ist geschlossen.", "The league is closed."),
        JoinProblem::Expired => l.t("Die Einladung ist abgelaufen.", "The invitation expired."),
    });
    let names: Vec<_> = league.members.iter().map(|m| m.name.as_str()).collect();
    let until = league
        .invited_until
        .map(|day| l.full_day(day))
        .unwrap_or_default();
    let (join, decline) = (league.id.clone(), league.id.clone());
    rsx! {
        details { class: "panel invitation",
            summary { {l.t("Einladung in", "Invitation to")} " {league.name}" }
            p { {l.t("Dabei sind: ", "Members: ")} {names.join(", ")} }
            ul { class: "bullets",
                li {
                    {l.t(
                        "Jeden Freitag um Mitternacht beginnt eine neue Runde",
                        "A new round starts every Friday at midnight",
                    )}
                    " ({league.zone})."
                }
                li {
                    {l.t(
                        "Zum Punkten braucht es deine täglichen Top-Songs der letzten 4 Wochen.",
                        "Scoring needs your daily top songs of the last 4 weeks.",
                    )}
                }
                li {
                    {l.t(
                        "Die anderen sehen nur, auf welchem Platz ein empfohlener Song bei dir steht. Deine übrigen Stats und dein Verlauf bleiben privat.",
                        "Others only see at which rank a recommended song is in your list. The rest of your stats and your history stay private.",
                    )}
                }
            }
            if let Some(problem) = problem {
                p { strong { "{problem}" } }
            }
            div { class: "actions",
                button {
                    class: "primary",
                    r#type: "button",
                    disabled: problem.is_some() || !open,
                    onclick: move |_| {
                        state.change(&join, |league| {
                            league.join(today);
                        });
                        state.current.set(Some(join.clone()));
                    },
                    {l.t("Beitreten", "Join")}
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        state.leagues.write().retain(|l| l.id != decline);
                        ui.say(l.t("Einladung abgelehnt", "Invitation declined"));
                    },
                    {l.t("Ablehnen", "Decline")}
                }
                small { "{l.t(\"Gültig bis\", \"Valid until\")} {until}" }
            }
        }
    }
}

#[component]
fn Week(league: League, today: Date, open: bool, onpick: EventHandler<()>) -> Element {
    let l = use_ui().language();
    let round = round_start(today);
    let next = round.plus(7);
    let left = next.days_since(today) as usize;
    rsx! {
        section { class: "panel week-head",
            div { class: "grow",
                small { {l.t("Woche ab", "Week from")} " {l.day(round)}" }
                if let Some(pick) = league.my_pick(today) {
                    div { class: "my-pick",
                        Cover {
                            art: pick.track.album.art.clone(),
                            name: pick.track.title.clone(),
                            url: pick.track.url.clone(),
                        }
                        span {
                            strong { "{pick.track.title}" }
                            small { "{pick.track.artist_names()} · {l.t(\"dein Pick\", \"your pick\")}" }
                        }
                    }
                } else if league.closed {
                    h2 { {l.t("Diese Liga ist geschlossen", "This league is closed")} }
                } else {
                    h2 { {l.t("Dein Pick fehlt noch", "You have not picked yet")} }
                }
                p {
                    {l.t("Nächster Reset", "Next reset")}
                    " {l.weekday_and_day(next)}, 00:00 ({league.zone}). "
                    if left == 1 {
                        {l.t("Das ist morgen.", "That is tomorrow.")}
                    }
                }
            }
            if league.my_pick(today).is_none() && !league.closed {
                button { class: "primary", r#type: "button", disabled: !open, onclick: move |_| onpick.call(()),
                    {l.t("Song wählen", "Choose a song")}
                }
            }
        }
    }
}

#[component]
fn Recommendations(league: League, today: Date, onpoints: EventHandler<Pick>) -> Element {
    let l = use_ui().language();
    let picks = league.active_picks(today);
    rsx! {
        section { class: "stack tight",
            h2 { {l.t("Hör mal rein", "Give these a listen")} }
            if picks.is_empty() {
                Notice {
                    title: l.t("Noch keine Empfehlungen", "No recommendations yet"),
                    text: l.t("Mach den Anfang.", "Be the first."),
                }
            }
            Collection { feature: Feature::League, class: "picks",
                for pick in picks {
                    {
                        let score = league.score(&pick, today);
                        let chosen = pick.clone();
                        rsx! {
                            li { key: "{pick.track.id}", class: "item",
                                Cover {
                                    art: pick.track.album.art.clone(),
                                    name: pick.track.title.clone(),
                                    url: pick.track.url.clone(),
                                }
                                button { class: "entry", r#type: "button", onclick: move |_| onpoints.call(chosen.clone()),
                                    strong { "{pick.track.title}" }
                                    small { {pick.track.artist_names()} }
                                    small {
                                        {name(&league, pick.member, l)}
                                        " · {l.t(\"bis\", \"until\")} {l.day(pick.last_day())}"
                                    }
                                }
                                span { class: "aside",
                                    strong { class: "numbers",
                                        {l.count(score.total(), ("Punkt", "Punkte"), ("point", "points"))}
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
