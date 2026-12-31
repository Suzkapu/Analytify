//! What the desktop and Android apps have in common. The differences are in `desktop.rs` and
//! `android.rs`.

use crate::{FileSaved, Handover, StorageBlocked, Store};
use analytify_core::Moment;
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod system;
#[cfg(not(target_os = "android"))]
#[path = "desktop.rs"]
mod system;

#[cfg(target_os = "linux")]
#[path = "beat.rs"]
mod beat;
#[cfg(target_os = "linux")]
#[path = "graphics.rs"]
pub mod graphics;

// Android hands every return address to the whole app. A computer has a connection per sign-in.
#[cfg(any(target_os = "android", test))]
#[path = "returns.rs"]
mod returns;

#[path = "widget.rs"]
mod widget;

pub use system::{
    WayBack, add_widget, can_add_widget, copy_text, folder, leave_app, path_and_query, save_file,
    share_link,
};

/// Links that leave the app lead to the website.
const WEBSITE: &str = "https://analytify.dynv6.net";

type Values = BTreeMap<String, String>;

#[derive(Default)]
struct Saved {
    device: Values,
    tab: Values,
}

fn file(store: Store) -> Option<PathBuf> {
    let name = match store {
        Store::Device => "settings.json",
        // Android ends apps in the background all the time, so the session has to survive that.
        // The folder is closed to other apps. On a computer the session ends with the app.
        Store::Tab if system::KEEPS_SESSION => "session.json",
        Store::Tab => return None,
    };
    Some(system::folder()?.join(name))
}

fn saved() -> MutexGuard<'static, Saved> {
    static SAVED: OnceLock<Mutex<Saved>> = OnceLock::new();
    let load = |store| {
        let text = std::fs::read_to_string(file(store)?).ok()?;
        serde_json::from_str(&text).ok()
    };
    SAVED
        .get_or_init(|| {
            Mutex::new(Saved {
                device: load(Store::Device).unwrap_or_default(),
                tab: load(Store::Tab).unwrap_or_default(),
            })
        })
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Saved {
    fn values(&mut self, store: Store) -> &mut Values {
        match store {
            Store::Device => &mut self.device,
            Store::Tab => &mut self.tab,
        }
    }

    /// Replaces the file in one step, so that a crash never leaves half of it.
    fn keep(&mut self, store: Store) -> Result<(), StorageBlocked> {
        let Some(path) = file(store) else {
            return Ok(());
        };
        let mut write = || -> std::io::Result<()> {
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            let draft = path.with_extension("new");
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let text = serde_json::to_vec(self.values(store))?;
            std::io::Write::write_all(&mut options.open(&draft)?, &text)?;
            std::fs::rename(draft, &path)
        };
        write().map_err(|_| StorageBlocked)
    }
}

pub fn read(store: Store, key: &str) -> Option<String> {
    saved().values(store).get(key).cloned()
}

pub fn write(store: Store, key: &str, value: &str) -> Result<(), StorageBlocked> {
    let mut saved = saved();
    saved.values(store).insert(key.into(), value.into());
    saved.keep(store)
}

pub fn remove(store: Store, key: &str) {
    let mut saved = saved();
    if saved.values(store).remove(key).is_some() {
        let _ = saved.keep(store);
    }
}

/// Deletes everything Analytify saved here.
pub fn clear_all() {
    let mut saved = saved();
    for store in [Store::Device, Store::Tab] {
        saved.values(store).clear();
        if let Some(path) = file(store) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn moment(time: DateTime<Local>) -> Moment {
    Moment::from_utc(
        time.timestamp_millis(),
        (time.offset().local_minus_utc() / 60) as i16,
    )
}

pub fn now() -> Moment {
    moment(Local::now())
}

/// Turns a timestamp such as `2026-05-14T10:00:00Z` into the local day and time.
pub fn local_moment(timestamp: &str) -> Option<Moment> {
    let time = DateTime::parse_from_rfc3339(timestamp).ok()?;
    Some(moment(time.with_timezone(&Local)))
}

/// Runs to the end, whatever happens to the page that started it.
pub fn detach(work: impl Future<Output = ()> + Send + 'static) {
    tokio::spawn(work);
}

/// Lets this much time pass.
pub async fn pause(time: Duration) {
    tokio::time::sleep(time).await;
}

pub fn millis() -> f64 {
    chrono::Utc::now().timestamp_millis() as f64
}

pub fn random_bytes() -> [u8; 32] {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("sign-in needs a secure random source");
    bytes
}

pub fn origin() -> String {
    WEBSITE.into()
}

/// Apps have no address bar.
pub fn replace_path(_: &str) {}

/// The window always carries the name of the app.
pub fn set_title(_: &str) {}
/// Android draws its bars before the app starts, so their colour belongs to the package.
pub fn set_bar_color(_: &str) {}

pub fn device_language() -> String {
    sys_locale::get_locale().unwrap_or_default()
}

/// The real answer comes from the page itself right after the start.
pub fn prefers_dark() -> bool {
    true
}
pub fn on_dark_change(_: impl FnMut(bool) + 'static) {}

/// A website opens without a connection only if the browser keeps it. An app is on the device anyway.
pub fn keep_app() {}
/// Only the browser reports this. Apps notice it when a request fails.
pub fn is_online() -> bool {
    true
}
pub fn on_connection_change(_: impl FnMut(bool) + 'static) {}
pub fn on_return(_: impl FnMut() + 'static) {}

fn widget() -> Option<widget::Folder> {
    // Only Android has a home screen for it.
    let folder = system::folder().filter(|_| cfg!(target_os = "android"))?;
    Some(widget::Folder::new(&folder))
}

/// Whether someone put the widget on the home screen. `Widget.kt` notes that in a file, because the
/// app is often closed at that moment.
pub fn has_widget() -> bool {
    let folder = system::folder().filter(|_| cfg!(target_os = "android"));
    folder.is_some_and(|folder| folder.join("widget-placed").exists())
}

/// The names of the pictures that the widget has already.
pub fn widget_pictures() -> Vec<String> {
    widget().map_or(Vec::new(), |folder| folder.pictures())
}

/// Shows this on the home screen from now on, also while the app is closed.
pub fn fill_widget(
    content: &str,
    pictures: &[(String, Vec<u8>)],
    keep: &[String],
) -> Result<(), StorageBlocked> {
    let folder = widget().ok_or(StorageBlocked)?;
    let filled = folder.fill(content, pictures, keep);
    system::redraw_widget();
    filled.map_err(|_| StorageBlocked)
}

pub fn empty_widget() {
    if let Some(folder) = widget() {
        let _ = folder.empty();
        system::redraw_widget();
    }
}
