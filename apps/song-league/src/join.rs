use crate::{
    app::Route,
    server::{self, Fault, Offer},
};
use analytify_ui::{Language, Notice, use_lang};
use dioxus::prelude::*;

/// What went wrong, with a button if trying again can help.
#[component]
pub fn Problem(fault: Fault, onretry: EventHandler<()>) -> Element {
    let l = use_lang();
    let (title, text) = fault.explain(l);
    rsx! {
        div { role: "alert",
            Notice { title, text,
                if fault.may_pass() {
                    button { r#type: "button", onclick: move |_| onretry.call(()),
                        {l.t("Noch einmal versuchen", "Try again")}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Waiting() -> Element {
    let l = use_lang();
    rsx! {
        p { class: "notice", role: "status", {l.t("Wird geladen …", "Loading…")} }
    }
}

/// Opens an invitation. The secret follows the # in the address, which browsers never send.
#[component]
pub fn JoinPage(link: String) -> Element {
    let asked = link.clone();
    let mut offer = use_resource(move || {
        let link = asked.clone();
        async move {
            if link.is_empty() {
                return Err(Fault::Unknown);
            }
            server::look(&link).await
        }
    });
    let answer = offer.read().clone();
    rsx! {
        match answer {
            None => rsx! { Waiting {} },
            Some(Err(fault)) => rsx! { Problem { fault, onretry: move |()| offer.restart() } },
            Some(Ok(offer)) => rsx! { Accept { link, offer } },
        }
    }
}

fn heading(offer: &Offer, l: Language) -> String {
    match (&offer.renews, offer.from.as_str()) {
        (Some(name), _) => format!("{}, {name}", l.t("Willkommen zurück", "Welcome back")),
        (None, "") => l
            .t(
                "Willkommen in der Song League",
                "Welcome to the Song League",
            )
            .into(),
        (None, from) => match l {
            Language::De => format!("{from} lädt dich in die Song League ein"),
            Language::En => format!("{from} invites you to the Song League"),
        },
    }
}

#[component]
fn Accept(link: String, offer: Offer) -> Element {
    let l = use_lang();
    let navigator = use_navigator();
    let mut name = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut fault = use_signal(|| None::<Fault>);
    let returns = offer.renews.is_some();
    let ready = !busy() && (returns || !name.read().trim().is_empty());
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let link = link.clone();
        async move {
            if busy() {
                return;
            }
            busy.set(true);
            let result = server::join(&link, &name.peek().clone()).await;
            busy.set(false);
            match result {
                // The used link does not stay in the way back.
                Ok(()) => {
                    navigator.replace(Route::Account {});
                }
                Err(problem) => fault.set(Some(problem)),
            }
        }
    };
    rsx! {
        form { class: "panel stack narrow", onsubmit: submit,
            h1 { {heading(&offer, l)} }
            if returns {
                p { {l.t(
                    "Der Link meldet dich auf diesem Gerät an. Andere Geräte werden dabei abgemeldet, und dein Scrobbler braucht einen neuen Schlüssel.",
                    "The link signs you in on this device. Other devices are signed out, and your scrobbler needs a new key.",
                )} }
            } else {
                p { {l.t(
                    "Empfiehl jede Woche einen Song. Du bekommst Punkte, wenn die anderen ihn oft hören.",
                    "Recommend one song every week. You get points when the others listen to it a lot.",
                )} }
                ul { class: "bullets",
                    li { {l.t(
                        "Die anderen sehen deinen Namen, deine Empfehlungen und wie weit oben ein empfohlener Song bei dir steht. Deine übrigen Songs sehen sie nicht.",
                        "The others see your name, your picks and how high a recommended song is on your list. They don’t see your other songs.",
                    )} }
                    li { {l.t(
                        "Will jemand einen Song empfehlen, der schon bekannt ist, sagt die App das. Sie sagt nicht, bei wem. In einer kleinen Liga lässt sich das manchmal erraten.",
                        "If someone wants to recommend a song that is already known, the app says so. It doesn’t say by whom. In a small league that can sometimes be guessed.",
                    )} }
                    li { {l.t(
                        "Plays werden nach 100 Tagen gelöscht, und sofort, wenn du die Liga verlässt. In einer Sicherungskopie noch bis zu 7 Tage später.",
                        "Plays are deleted after 100 days, and at once when you leave the league. A backup copy keeps them for up to 7 more days.",
                    )} }
                }
                label { class: "field",
                    {l.t("Dein Name in der Liga", "Your name in the league")}
                    input {
                        required: true,
                        maxlength: "40",
                        autocomplete: "nickname",
                        initial_value: "{name}",
                        oninput: move |event| {
                            name.set(event.value());
                            fault.set(None);
                        },
                    }
                }
            }
            if let Some(fault) = fault() {
                p { class: "fault", role: "alert",
                    strong { {fault.explain(l).0} "." }
                    " "
                    {fault.explain(l).1}
                }
            }
            div { class: "actions end",
                button { class: "primary", r#type: "submit", disabled: !ready,
                    if returns {
                        {l.t("Auf diesem Gerät anmelden", "Sign in on this device")}
                    } else {
                        {l.t("Beitreten", "Join")}
                    }
                }
            }
        }
    }
}
