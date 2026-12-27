use super::StatsState;
use crate::{GenreShare, GenreShares, genre_shares, genres::earlier_shares};
use analytify_core::{Date, Period, matches};
use analytify_ui::{Cover, Icon, LoadState, Notice, Symbol, use_load, use_ui};
use dioxus::prelude::*;

const VISIBLE: usize = 10;

/// Share of the top artists by genre, optionally against an earlier day.
#[component]
pub fn GenreView(period: Period, current: Date, earlier: Option<Date>) -> Element {
    let l = use_ui().language();
    let mut state = use_context::<StatsState>();
    let mut show_all = use_signal(|| false);
    let mut expanded = use_signal(|| None::<Option<String>>);
    let choice = use_memo(use_reactive!(|(period, current, earlier)| {
        (period, current, earlier)
    }));
    let rankings = use_load(
        move || (choice(), (state.refresh)()).0,
        |source, (period, current, earlier)| {
            let source = source.clone();
            let (period, current, earlier) = (*period, *current, *earlier);
            Box::pin(async move {
                let now = source.top_artists(period, current).await?;
                let before = match earlier {
                    Some(date) => Some(source.top_artists(period, date).await?),
                    None => None,
                };
                Ok((now, before))
            })
        },
    );

    let data = rankings.data.read();
    let Some((now, before)) = data.as_ref() else {
        return rsx! {
            LoadState { of: rankings }
        };
    };
    let shares = match genre_shares(now) {
        GenreShares::Complete(shares) => shares,
        GenreShares::Empty => {
            return rsx! {
                Notice { title: l.t("Noch keine Artists in diesem Ranking", "No artists in this ranking yet") }
            };
        }
        GenreShares::Incomplete { missing } => {
            let text = match l {
                analytify_ui::Language::De => format!(
                    "Für {missing} Artists fehlt die Antwort der Quelle. Ohne sie wären die Anteile falsch."
                ),
                analytify_ui::Language::En => format!(
                    "The source did not answer for {missing} artists. The shares would be wrong without them."
                ),
            };
            return rsx! {
                Notice { title: l.t("Genres sind unvollständig", "Genres are incomplete"), text,
                    button { r#type: "button", onclick: move |_| rankings.retry(),
                        Symbol { icon: Icon::Refresh }
                        {l.t("Noch einmal versuchen", "Try again")}
                    }
                }
            };
        }
    };
    let old = before
        .as_ref()
        .and_then(|before| earlier_shares(now, before));
    let past = |name: &Option<String>| {
        old.as_ref()
            .map(|old| old.iter().find(|s| s.name == *name).cloned())
    };
    // Both days share one scale, otherwise the bars could not be compared.
    let longest = shares
        .iter()
        .chain(old.iter().flatten())
        .map(|s| s.exact)
        .fold(0.01, f64::max);

    let query = (state.query)();
    let unknown = l.t("Ohne Genre", "Unknown");
    let filtered = !query.trim().is_empty();
    let found: Vec<_> = shares
        .iter()
        .filter(|s| matches(&query, &[s.name.as_deref().unwrap_or(unknown)]))
        .cloned()
        .collect();
    let limit = if show_all() || filtered {
        found.len()
    } else {
        VISIBLE
    };
    let visible: Vec<_> = found.into_iter().take(limit).collect();
    let rest = 100_u32.saturating_sub(visible.iter().map(|s| s.percent).sum());
    let hidden = shares.len() - visible.len();

    rsx! {
        LoadState { of: rankings }
        p { class: "note",
            {l.t(
                "Anteil an deinen Top-Artists. Jeder Artist zählt einmal und verteilt sich auf seine Genres.",
                "Share of your top artists. Every artist counts once and is split across their genres.",
            )}
        }
        if before.is_some() && old.is_none() {
            p { class: "note", role: "status",
                {l.t(
                    "Mit dem früheren Tag geht hier kein Vergleich, zum Beispiel weil seine Genres nicht gespeichert wurden.",
                    "The earlier day can’t be compared here, for example because its genres were not saved.",
                )}
            }
        }
        if visible.is_empty() {
            Notice { title: l.t("Kein Genre passt zur Suche", "No genre matches"),
                button { r#type: "button", onclick: move |_| state.query.set(String::new()),
                    {l.t("Suche leeren", "Clear search")}
                }
            }
        } else {
            ul { class: "collection rows genres",
                for share in visible {
                    {
                        let name = share.name.clone();
                        let open = expanded.read().as_ref() == Some(&name);
                        let earlier = past(&name);
                        rsx! {
                            GenreRow {
                                key: "{name:?}",
                                label: name.clone().unwrap_or(unknown.to_string()),
                                share,
                                earlier,
                                longest,
                                open,
                                onclick: move |()| expanded.set((!open).then(|| name.clone())),
                            }
                        }
                    }
                }
                if hidden > 0 {
                    li { class: "item",
                        span { class: "grow", {l.t("Weitere", "Other")} small { " ({hidden})" } }
                        strong { class: "numbers", "{rest} %" }
                        if !filtered {
                            button { r#type: "button", onclick: move |_| show_all.set(true),
                                {l.t("Alle zeigen", "Show all")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn GenreRow(
    label: String,
    share: GenreShare,
    /// Outer `None` without a comparison. Inner `None` if the genre was absent back then.
    earlier: Option<Option<GenreShare>>,
    longest: f64,
    open: bool,
    onclick: EventHandler<()>,
) -> Element {
    let l = use_ui().language();
    let width = |exact: f64| exact / longest * 100.0;
    let now = width(share.exact);
    let then = earlier
        .as_ref()
        .map(|e| e.as_ref().map_or(0.0, |e| width(e.exact)));
    let old_text = earlier
        .as_ref()
        .map(|e| match e.as_ref().map_or(0, |e| e.percent) {
            0 => l.t("vorher nicht dabei", "absent before").to_string(),
            percent => format!("{} {percent} %", l.t("vorher", "before")),
        });
    rsx! {
        li { class: "item wide genre",
            button {
                class: "entry",
                r#type: "button",
                "aria-expanded": open,
                onclick: move |_| onclick.call(()),
                span { class: "line between",
                    strong { "{label}" }
                    span { class: "numbers",
                        if let Some(old) = old_text {
                            small { "{old}  " }
                        }
                        strong { "{share.percent} %" }
                    }
                }
                span { class: "bar", "aria-hidden": "true",
                    span { class: "bar-now", style: "width:{now}%" }
                    if let Some(then) = then {
                        span {
                            class: "bar-change",
                            style: "left:{now.min(then)}%;width:{(now - then).abs()}%",
                        }
                        span { class: "bar-then", style: "left:{then}%" }
                    }
                }
            }
            if open {
                ul { class: "expanded genre-artists",
                    for artist in share.artists.iter() {
                        li { key: "{artist.id}",
                            Cover {
                                art: artist.art.clone(),
                                name: artist.name.clone(),
                                url: artist.url.clone(),
                                round: true,
                            }
                            span { "{artist.name}" }
                        }
                    }
                }
            }
        }
    }
}
