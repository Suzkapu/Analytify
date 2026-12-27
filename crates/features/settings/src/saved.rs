use crate::screen::Section;
use analytify_platform::FileSaved;
use analytify_ui::{Confirm, FileField, Language, use_ui};
use dioxus::prelude::*;
use std::pin::Pin;

/// Whether songs, rankings and plays of this account stay on the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SavedState {
    /// The source does not allow it, so nothing is there.
    Off,
    On,
    /// They should stay, but the device or the saved data stops it.
    Failed,
}

/// Why something with the saved data did not work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SavedProblem {
    /// The device does not allow it, or there is no space left.
    Blocked,
    Damaged,
    Newer,
    OtherAccount,
}

impl SavedProblem {
    pub fn text(self, l: Language) -> &'static str {
        match self {
            Self::Blocked => l.t(
                "Das Gerät hat es nicht zugelassen. Vielleicht ist kein Platz mehr frei.",
                "The device did not allow it. There may be no space left.",
            ),
            Self::Damaged => l.t(
                "Diese Daten sind beschädigt oder nicht von Analytify. Es wurde nichts geändert.",
                "This data is damaged or not from Analytify. Nothing was changed.",
            ),
            Self::Newer => l.t(
                "Diese Daten sind von einer neueren Version. Aktualisiere zuerst Analytify.",
                "This data is from a newer version. Update Analytify first.",
            ),
            Self::OtherAccount => l.t(
                "Diese Daten gehören zu einem anderen Konto. Es wurde nichts geändert.",
                "This data belongs to another account. Nothing was changed.",
            ),
        }
    }
}

/// What an import added.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Added {
    pub rankings: usize,
    pub plays: usize,
}

/// What a file contains.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Export {
    /// The only one that can be brought back.
    Everything,
    /// Tables for a spreadsheet.
    Plays,
    Rankings,
}

impl Export {
    const ALL: [Self; 3] = [Self::Everything, Self::Plays, Self::Rankings];

    fn label(self, l: Language) -> &'static str {
        match self {
            Self::Everything => l.t("Als Datei sichern", "Export as a file"),
            Self::Plays => l.t("Wiedergaben als Tabelle", "Plays as a table"),
            Self::Rankings => l.t("Rankings als Tabelle", "Rankings as a table"),
        }
    }
}

pub type Answer<T> = Pin<Box<dyn Future<Output = Result<T, SavedProblem>>>>;

/// The saved music of the active account, without knowing how it is kept.
#[derive(Clone, PartialEq)]
pub struct SavedData {
    pub state: SavedState,
    /// The last lists stay on this device until someone signs out, also without saving.
    pub remembered: bool,
    /// There can be more of it on the server.
    pub online: bool,
    pub export: Callback<Export, Answer<FileSaved>>,
    /// Takes the text of an exported file.
    pub import: Callback<String, Answer<Added>>,
    /// Deletes the saved music of this account.
    pub clear: Callback<(), Answer<()>>,
    /// Deletes the saved music of every account on this device.
    pub wipe: Callback<(), Answer<()>>,
}

fn exported(result: Result<FileSaved, SavedProblem>, l: Language) -> String {
    match result {
        Ok(FileSaved::Downloads(name)) => match l {
            Language::De => format!("„{name}“ liegt bei deinen Downloads."),
            Language::En => format!("“{name}” is in your downloads."),
        },
        Ok(FileSaved::Failed) => SavedProblem::Blocked.text(l).into(),
        Err(problem) => problem.text(l).into(),
    }
}

fn imported(result: Result<Added, SavedProblem>, l: Language) -> String {
    match result {
        Ok(added) if added == Added::default() => l
            .t("Es war schon alles da.", "Everything was already here.")
            .into(),
        Ok(Added { rankings, plays }) => {
            let rankings = l.count(rankings, ("Ranking", "Rankings"), ("ranking", "rankings"));
            let plays = l.count(plays, ("Wiedergabe", "Wiedergaben"), ("play", "plays"));
            match l {
                Language::De => format!("Hinzugefügt: {rankings} und {plays}."),
                Language::En => format!("Added {rankings} and {plays}."),
            }
        }
        Err(problem) => problem.text(l).into(),
    }
}

/// Take the saved music along, bring it back or delete it.
#[component]
pub fn SavedMusic(saved: SavedData) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let mut confirm = use_signal(|| false);
    // One thing at a time, also if someone taps twice.
    let mut busy = use_signal(|| false);
    let mut round = use_signal(|| 0);
    let (export, import, clear) = (saved.export, saved.import, saved.clear);
    rsx! {
        Section {
            title: l.t("Gespeicherte Musik", "Saved music"),
            scope: l.t("Dieses Gerät", "This device"),
            if saved.state == SavedState::Failed {
                p { role: "alert",
                    {l.t(
                        "Neue Daten können gerade nicht gespeichert werden.",
                        "New data cannot be saved right now.",
                    )}
                }
            }
            p {
                {l.t(
                    "Eine Datei mit allem, was Analytify von diesem Konto gespeichert hat. Bewahre sie auf, um später alles zurückzuholen.",
                    "One file with everything Analytify saved of this account. Keep it to bring everything back later.",
                )}
            }
            p {
                {l.t(
                    "Die Tabellen sind nur zum Ansehen, etwa in Excel oder LibreOffice. Sie lassen sich nicht zurückholen.",
                    "The tables are only for reading, for example in Excel or LibreOffice. They cannot be brought back.",
                )}
            }
            div { class: "actions",
                for what in Export::ALL {
                    button {
                        r#type: "button",
                        disabled: busy(),
                        onclick: move |_| {
                            let answer = export.call(what);
                            busy.set(true);
                            async move {
                                ui.say(exported(answer.await, l));
                                busy.set(false);
                            }
                        },
                        {what.label(l)}
                    }
                }
                button {
                    r#type: "button",
                    disabled: busy(),
                    onclick: move |_| confirm.set(true),
                    {l.t("Gespeicherte Musik löschen …", "Delete saved music…")}
                }
            }
            // A browser stays silent if the same file is chosen again, so every import gets a new field.
            for number in [round()] {
                FileField {
                    key: "{number}",
                    id: "import-{number}",
                    label: l.t("Gesicherte Datei zurückholen", "Bring back an exported file"),
                    accept: ".json,application/json",
                    disabled: busy(),
                    onpick: move |text: Option<String>| {
                        busy.set(true);
                        // A file that is not text cannot be an export.
                        let answer = text.map(|text| import.call(text));
                        spawn(async move {
                            let result = match answer {
                                Some(answer) => answer.await,
                                None => Err(SavedProblem::Damaged),
                            };
                            ui.say(imported(result, l));
                            busy.set(false);
                            round += 1;
                        });
                    },
                }
            }
        }
        if confirm() {
            Confirm {
                title: l.t("Gespeicherte Musik löschen?", "Delete saved music?"),
                text: if saved.online {
                    l.t(
                        "Alle gespeicherten Songs, Rankings und Wiedergaben dieses Kontos werden von diesem Gerät entfernt. Sync geht hier aus. Was online ist, bleibt dort und kommt zurück, wenn du Sync wieder einschaltest.",
                        "This removes all saved songs, rankings and plays of this account from this device. Sync turns off here. What is online stays there and comes back when you turn sync on again.",
                    )
                } else {
                    l.t(
                        "Alle gespeicherten Songs, Rankings und Wiedergaben dieses Kontos werden von diesem Gerät entfernt. Nur eine gesicherte Datei bringt sie zurück.",
                        "This removes all saved songs, rankings and plays of this account from this device. Only an exported file brings them back.",
                    )
                },
                action: l.t("Löschen", "Delete"),
                onclose: move |()| confirm.set(false),
                onconfirm: move |()| {
                    let answer = clear.call(());
                    busy.set(true);
                    spawn(async move {
                        ui.say(match answer.await {
                            Ok(()) => l.t("Gelöscht.", "Deleted."),
                            Err(problem) => problem.text(l),
                        });
                        busy.set(false);
                    });
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_problem_has_its_own_explanation() {
        use SavedProblem::*;
        let all = [Blocked, Damaged, Newer, OtherAccount];
        let texts = [Language::De, Language::En].map(|l| all.map(|p| p.text(l)));
        let texts: std::collections::HashSet<_> = texts.concat().into_iter().collect();
        assert_eq!(texts.len(), 8);
        assert!(texts.iter().all(|text| text.ends_with('.')));
    }

    #[test]
    fn every_export_has_its_own_button() {
        let labels = |l| Export::ALL.map(|what| what.label(l));
        let expected = [
            "Export as a file",
            "Plays as a table",
            "Rankings as a table",
        ];
        assert_eq!(labels(Language::En), expected);
        assert!(labels(Language::De)[1].starts_with("Wiedergaben "));
    }

    #[test]
    fn a_result_says_what_happened() {
        let l = Language::En;
        let name = FileSaved::Downloads("music.json".into());
        assert_eq!(exported(Ok(name), l), "“music.json” is in your downloads.");
        let blocked = SavedProblem::Blocked.text(l);
        assert_eq!(exported(Ok(FileSaved::Failed), l), blocked);
        assert_eq!(exported(Err(SavedProblem::Blocked), l), blocked);
        let added = |rankings, plays| imported(Ok(Added { rankings, plays }), l);
        assert_eq!(added(0, 0), "Everything was already here.");
        assert_eq!(added(1, 0), "Added 1 ranking and 0 plays.");
        assert_eq!(added(0, 2), "Added 0 rankings and 2 plays.");
        let other = SavedProblem::OtherAccount;
        assert_eq!(imported(Err(other), l), other.text(l));
    }
}
