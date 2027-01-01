//! Fills the widget on the home screen. A home screen draws it without the app, so it gets everything
//! in advance.

use crate::session::{Phase, Session};
use analytify_core::{Period, Source};
use analytify_platform::{self as platform, Store};
use analytify_settings::WIDGET_WANTED;
use analytify_ui::{Language, Preferences, use_ui};
use analytify_widget::{Music, Picture, poster, widget};
use dioxus::prelude::*;
use std::time::Duration;

/// The open page comes first. By then its lists are there too, and nobody has to be asked twice.
const CALM: Duration = Duration::from_secs(4);
/// Covers are far smaller. Anything else is not one.
const LARGEST: usize = 2_000_000;

/// Keeps the widget up to date while the app is open.
pub fn use_widget(session: Session) {
    let ui = use_ui();
    // Goes up with every change, so that a late answer never shows the music of someone who left.
    let mut latest = use_hook(|| CopyValue::new(0_u32));
    use_effect(move || {
        let phase = (session.phase)();
        let source = ui.source.read().clone();
        let prefs = ui.prefs.read().clone();
        let l = ui.language();
        let _ = (ui.returned)();
        let round = *latest.peek() + 1;
        latest.set(round);
        match phase {
            Phase::Checking => {}
            Phase::SignedOut(_) => platform::empty_widget(),
            Phase::Sample | Phase::Spotify => {
                spawn(async move {
                    platform::pause(CALM).await;
                    let wanted = platform::read(Store::Tab, WIDGET_WANTED).is_some();
                    if *latest.peek() != round || !(platform::has_widget() || wanted) {
                        return;
                    }
                    let is_current = move || *latest.peek() == round;
                    fill(&source, phase == Phase::Sample, &prefs, l, is_current).await;
                });
            }
        }
    });
}

async fn fill(
    source: &Source,
    sample: bool,
    prefs: &Preferences,
    l: Language,
    is_current: impl Fn() -> bool,
) {
    let (period, today) = (Period::FourWeeks, source.today());
    // Without songs the widget keeps the last ones.
    let Ok(songs) = source.top_songs(period, today).await else {
        return;
    };
    let artists = source.top_artists(period, today).await;
    let plays = source.plays().await;
    let music = Music {
        songs: songs.entries,
        artists: artists.map_or(Vec::new(), |artists| artists.entries),
        plays: plays.map_or(Vec::new(), |log| log.plays),
        period,
        today,
        sample,
    };
    let Some(mut widget) = widget(&music, prefs, l) else {
        return;
    };
    let known = platform::widget_pictures();
    let mut new = Vec::new();
    for picture in &mut widget.pictures {
        if !known.contains(&picture.file) {
            new.push(file(picture).await);
        }
    }
    let keep: Vec<_> = widget.pictures.iter().map(|p| p.file.clone()).collect();
    if is_current() {
        // A full device keeps the widget as it was. That is no reason to disturb anyone.
        let _ = platform::fill_widget(&widget.to_text(), &new, &keep);
    }
}

/// The file of a picture. One that can't be loaded is drawn, and the next time asks again.
async fn file(picture: &mut Picture) -> (String, Vec<u8>) {
    let loaded = match picture.url.clone() {
        Some(url) => load(url).await,
        None => None,
    };
    let bytes = loaded.filter(|bytes| (1..=LARGEST).contains(&bytes.len()));
    let bytes = bytes.unwrap_or_else(|| {
        picture.give_up();
        poster(picture.seed)
    });
    (picture.file.clone(), bytes)
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
use native::load;
#[cfg(target_arch = "wasm32")]
use web::load;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native {
    use super::LARGEST;
    use std::time::Duration;

    pub async fn load(url: String) -> Option<Vec<u8>> {
        let client = reqwest::Client::builder().https_only(true);
        let client = client.timeout(Duration::from_secs(20)).build().ok()?;
        let answer = client.get(url).send().await.ok()?;
        let answer = answer.error_for_status().ok()?;
        let length = answer.content_length().unwrap_or_default();
        if length > LARGEST as u64 {
            return None;
        }
        Some(answer.bytes().await.ok()?.to_vec())
    }
}

/// A website has no widget.
#[cfg(target_arch = "wasm32")]
mod web {
    pub async fn load(_: String) -> Option<Vec<u8>> {
        None
    }
}

/// Without a device a test says what the internet answers.
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
async fn load(url: String) -> Option<Vec<u8>> {
    use platform::pretend::{Request, ask};
    let request = Request {
        way: "GET",
        url,
        key: None,
        body: String::new(),
    };
    let (status, text) = ask(request).await?;
    (status == 200).then(|| text.into_bytes())
}
