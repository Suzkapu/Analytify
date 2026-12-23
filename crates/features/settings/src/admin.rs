use crate::screen::Section;
use analytify_core::Moment;
use analytify_ui::{Dialog, Language, Notice, Segmented, Switch, use_ui};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState {
    Done,
    Failed,
    /// The owner withdrew the permission. Nobody may start this job again.
    Stopped,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Job {
    pub name: String,
    pub state: JobState,
    pub last_success: Moment,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    NoAction,
    Warned,
    Removed,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Report {
    pub about: String,
    pub text: String,
    pub decision: Option<(Outcome, String)>,
}

#[derive(Clone, PartialEq, Debug)]
struct Activity {
    what: String,
    worked: bool,
}

/// Service-wide state. With a real server every change is checked there again.
#[derive(Clone, Copy, PartialEq)]
pub struct AdminState {
    jobs: Signal<Vec<Job>>,
    reports: Signal<Vec<Report>>,
    activity: Signal<Vec<Activity>>,
    pub leagues_open: Signal<bool>,
    hours: Signal<u32>,
    announcement: Signal<String>,
}

impl AdminState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            jobs: Signal::new(Vec::new()),
            reports: Signal::new(Vec::new()),
            activity: Signal::new(Vec::new()),
            leagues_open: Signal::new(true),
            hours: Signal::new(24),
            announcement: Signal::new(String::new()),
        })
    }

    /// Replaces everything, so that nothing stays behind when the source changes.
    pub fn load(mut self, jobs: Vec<Job>, reports: Vec<Report>) {
        self.jobs.set(jobs);
        self.reports.set(reports);
        self.activity.set(Vec::new());
        self.leagues_open.set(true);
        self.hours.set(24);
        self.announcement.set(String::new());
    }

    /// Files a new report about someone.
    pub fn report(mut self, about: String, text: String) {
        self.reports.write().push(Report {
            about,
            text,
            decision: None,
        });
    }

    fn note(mut self, what: impl Into<String>, worked: bool) {
        self.activity.write().insert(
            0,
            Activity {
                what: what.into(),
                worked,
            },
        );
    }
}

/// Runs a failed job again. Returns false if that is not allowed.
fn retry(job: &mut Job, now: Moment) -> bool {
    if job.state != JobState::Failed {
        return false;
    }
    job.state = JobState::Done;
    job.last_success = now;
    true
}

#[component]
pub fn AdminScreen() -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut state = use_context::<AdminState>();
    let service = l.t("Ganzer Dienst", "Entire service");
    let mut reviewing = use_signal(|| None::<usize>);
    let mut draft = use_signal(|| state.announcement.peek().clone());
    let now = Moment::new(ui.source.read().today(), 12, 24);
    rsx! {
        p { class: "note",
            {l.t(
                "Beispiel ohne Server. Deine Änderungen gelten nur, bis du die Seite neu lädst.",
                "Sample without a server. Your changes last until you reload the page.",
            )}
        }
        Section { title: l.t("Zustand", "Service health"), scope: service,
            ul { class: "collection rows",
                for (index , job) in state.jobs.read().iter().cloned().enumerate() {
                    li { key: "{index}", class: "item",
                        span { class: "grow",
                            strong { "{job.name}" }
                            br {}
                            small {
                                "{job_state(job.state, l)} · {l.t(\"zuletzt erfolgreich\", \"last success\")} {l.day(job.last_success.date)}, {job.last_success.clock()}"
                            }
                        }
                        if job.state == JobState::Failed {
                            button {
                                r#type: "button",
                                onclick: move |_| {
                                    let worked = retry(&mut state.jobs.write()[index], now);
                                    state.note(format!("{}: {}", l.t("Wiederholt", "Retried"), job.name), worked);
                                },
                                {l.t("Wiederholen", "Retry")}
                            }
                        }
                    }
                }
            }
        }
        Section { title: l.t("Aktualisierungen & Grenzen", "Updates & limits"), scope: service,
            p { {l.t("Kürzester Abstand zwischen zwei Rankings", "Shortest interval between two rankings")} }
            Segmented {
                label: l.t("Abstand", "Interval"),
                options: [6, 12, 24].map(|h| (h, format!("{h} {}", l.t("Stunden", "hours")))).to_vec(),
                value: (state.hours)(),
                onchange: move |hours| {
                    state.hours.set(hours);
                    state.note(format!("{}: {hours} h", l.t("Abstand geändert", "Interval changed")), true);
                },
            }
        }
        Section { title: l.t("Ankündigungen & Funktionen", "Announcements & features"), scope: service,
            Switch {
                label: l.t("Neue Ligen erlauben", "Allow new leagues"),
                hint: l.t("Bestehende Ligen laufen immer weiter.", "Existing leagues always keep running."),
                checked: (state.leagues_open)(),
                onchange: move |on| {
                    state.leagues_open.set(on);
                    state.note(if on { l.t("Neue Ligen erlaubt", "New leagues allowed") } else { l.t("Neue Ligen gestoppt", "New leagues paused") }, true);
                },
            }
            label { class: "field",
                {l.t("Ankündigung", "Announcement")}
                textarea { rows: "2", initial_value: "{draft}", oninput: move |e| draft.set(e.value()) }
            }
            if !draft.read().trim().is_empty() {
                Notice { title: l.t("Vorschau", "Preview"), text: draft() }
            }
            button {
                r#type: "button",
                disabled: draft() == (state.announcement)(),
                onclick: move |_| {
                    state.announcement.set(draft());
                    state.note(l.t("Ankündigung geändert", "Announcement changed"), true);
                },
                {l.t("Übernehmen", "Publish")}
            }
        }
        Section { title: l.t("Meldungen & Einsprüche", "Reports & appeals"), scope: service,
            ul { class: "collection rows",
                for (index , report) in state.reports.read().iter().cloned().enumerate() {
                    li { key: "{index}", class: "item",
                        span { class: "grow",
                            strong { "{report.about}" }
                            br {}
                            small { "{report.text}" }
                            if let Some((outcome , reason)) = &report.decision {
                                br {}
                                small { "{outcome_name(*outcome, l)}: {reason}" }
                            }
                        }
                        if report.decision.is_none() {
                            button { r#type: "button", onclick: move |_| reviewing.set(Some(index)),
                                {l.t("Prüfen", "Review")}
                            }
                        }
                    }
                }
            }
        }
        Section { title: l.t("Protokoll", "Activity"), scope: service,
            if state.activity.read().is_empty() {
                p { class: "note", {l.t("Noch keine Änderungen.", "No changes yet.")} }
            }
            ul { class: "stack tight",
                for (index , entry) in state.activity.read().iter().enumerate() {
                    li { key: "{index}", class: "line between",
                        span { "{entry.what}" }
                        small { if entry.worked { {l.t("erfolgreich", "succeeded")} } else { {l.t("abgelehnt", "refused")} } }
                    }
                }
            }
        }
        if let Some(index) = reviewing() {
            ReviewDialog {
                report: state.reports.read()[index].clone(),
                onclose: move |()| reviewing.set(None),
                ondecide: move |decision: (Outcome, String)| {
                    let about = state.reports.read()[index].about.clone();
                    state.reports.write()[index].decision = Some(decision);
                    state.note(format!("{}: {about}", l.t("Meldung entschieden", "Report decided")), true);
                    reviewing.set(None);
                },
            }
        }
    }
}

#[component]
fn ReviewDialog(
    report: Report,
    onclose: EventHandler<()>,
    ondecide: EventHandler<(Outcome, String)>,
) -> Element {
    let l = use_ui().language();
    let mut outcome = use_signal(|| Outcome::NoAction);
    let mut reason = use_signal(String::new);
    rsx! {
        Dialog { title: report.about, onclose,
            p { "{report.text}" }
            Segmented {
                label: l.t("Entscheidung", "Decision"),
                options: [Outcome::NoAction, Outcome::Warned, Outcome::Removed]
                    .map(|o| (o, outcome_name(o, l).to_string()))
                    .to_vec(),
                value: outcome(),
                onchange: move |value| outcome.set(value),
            }
            label { class: "field",
                {l.t("Begründung", "Reason")}
                textarea { rows: "3", initial_value: "{reason}", oninput: move |e| reason.set(e.value()) }
                small { {l.t("Beide Seiten bekommen eine eigene Nachricht mit dieser Begründung. Wer gemeldet hat, bleibt anonym.", "Both sides get their own message with this reason. The person who reported stays anonymous.")} }
            }
            div { class: "actions end",
                button {
                    class: "primary",
                    r#type: "button",
                    disabled: reason.read().trim().is_empty(),
                    onclick: move |_| ondecide.call((outcome(), reason.read().trim().to_string())),
                    {l.t("Entscheiden", "Decide")}
                }
            }
        }
    }
}

fn job_state(state: JobState, l: Language) -> &'static str {
    match state {
        JobState::Done => l.t("Läuft", "Running"),
        JobState::Failed => l.t("Fehlgeschlagen", "Failed"),
        JobState::Stopped => l.t(
            "Von der Person gestoppt, kein neuer Versuch möglich",
            "Stopped by its owner, can’t be retried",
        ),
    }
}

fn outcome_name(outcome: Outcome, l: Language) -> &'static str {
    match outcome {
        Outcome::NoAction => l.t("Keine Maßnahme", "No action"),
        Outcome::Warned => l.t("Verwarnung", "Warning"),
        Outcome::Removed => l.t("Inhalt entfernt", "Content removed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::Date;

    #[test]
    fn a_job_stopped_by_its_owner_stays_stopped() {
        let old = Moment::new(Date::new(2026, 5, 12), 3, 0);
        let now = Moment::new(Date::new(2026, 5, 14), 12, 0);
        let mut job = Job {
            name: "Ranking".into(),
            state: JobState::Stopped,
            last_success: old,
        };
        assert!(!retry(&mut job, now));
        assert_eq!((job.state, job.last_success), (JobState::Stopped, old));

        job.state = JobState::Failed;
        assert!(retry(&mut job, now));
        assert_eq!((job.state, job.last_success), (JobState::Done, now));
        assert!(!retry(&mut job, now));
    }
}
