//! Stand-in without a device, so that `cargo test` can build every screen.

use crate::{FileSaved, Handover, StorageBlocked, Store, pretend};
use analytify_core::{Date, Moment};
use std::{cell::RefCell, collections::BTreeMap, time::Duration};

thread_local! {
    /// Every test runs on its own thread and therefore starts with an empty device.
    static SAVED: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

fn place(store: Store, key: &str) -> String {
    format!("{store:?}/{key}")
}
pub fn read(store: Store, key: &str) -> Option<String> {
    SAVED.with_borrow(|saved| saved.get(&place(store, key)).cloned())
}
pub fn write(store: Store, key: &str, value: &str) -> Result<(), StorageBlocked> {
    if pretend::is_full() {
        return Err(StorageBlocked);
    }
    SAVED.with_borrow_mut(|saved| saved.insert(place(store, key), value.into()));
    Ok(())
}
pub fn remove(store: Store, key: &str) {
    SAVED.with_borrow_mut(|saved| saved.remove(&place(store, key)));
}
pub fn clear_all() {
    SAVED.with_borrow_mut(BTreeMap::clear);
}
pub async fn copy_text(_: &str) -> bool {
    false
}
/// Tests find the text as a value of this tab under the name of the file.
pub fn save_file(name: &str, text: &str) -> FileSaved {
    match write(Store::Tab, name, text) {
        Ok(()) => FileSaved::Downloads(name.into()),
        Err(StorageBlocked) => FileSaved::Failed,
    }
}
pub async fn share_link(title: &str, link: &str) -> Handover {
    pretend::share(title, link)
}
pub fn now() -> Moment {
    Moment::new(Date::new(2026, 5, 14), 12, 0)
}
/// Test fixtures use UTC with up to millisecond precision.
pub fn local_moment(timestamp: &str) -> Option<Moment> {
    let (date, time) = timestamp.strip_suffix('Z')?.split_once('T')?;
    let mut parts = time.split(':');
    let hour: u16 = parts.next()?.parse().ok()?;
    let minute: u16 = parts.next()?.parse().ok()?;
    let seconds = parts.next()?;
    let (whole, fraction) = seconds.split_once('.').unwrap_or((seconds, ""));
    let second: u16 = whole.parse().ok()?;
    if hour >= 24 || minute >= 60 || second >= 60 || parts.next().is_some() || fraction.len() > 3 {
        return None;
    }
    let ms: u16 = format!("{fraction:0<3}").parse().ok()?;
    let start = Moment::new(Date::parse(date)?, hour, minute);
    Some(Moment::from_utc(
        start.utc_ms + i64::from(second) * 1000 + i64::from(ms),
        0,
    ))
}
/// Nothing really waits without a device, so one look is enough.
pub fn detach(work: impl Future<Output = ()> + 'static) {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    let _ = std::pin::pin!(work).poll(&mut context);
}

pub async fn pause(time: Duration) {
    pretend::pause(time).await;
}

pub fn millis() -> f64 {
    0.0
}
pub fn random_bytes() -> [u8; 32] {
    [7; 32]
}
pub fn origin() -> String {
    "http://127.0.0.1:8080".into()
}
/// A test saves the address that the browser opened, if it is not the first page.
pub fn path_and_query() -> (String, String) {
    let opened = read(Store::Tab, "browser.opened").unwrap_or("/".into());
    let (path, query) = opened.split_at(opened.find('?').unwrap_or(opened.len()));
    (path.into(), query.into())
}
pub fn replace_path(_: &str) {}
pub fn set_title(title: &str) {
    pretend::name_tab(title);
}
pub fn set_bar_color(_: &str) {}
pub fn device_language() -> String {
    "en".into()
}
pub fn prefers_dark() -> bool {
    true
}
pub fn on_dark_change(_: impl FnMut(bool) + 'static) {}
pub fn keep_app() {}
pub fn is_online() -> bool {
    pretend::is_connected()
}
pub fn on_connection_change(_: impl FnMut(bool) + 'static) {}
pub fn on_return(tell: impl FnMut() + 'static) {
    pretend::listen(tell);
}
pub fn leave_app() {}
pub use pretend::{
    add_widget, can_add_widget, empty_widget, fill_widget, has_widget, widget_pictures,
};

pub struct WayBack;

impl WayBack {
    /// A test saves what the browser comes back with. Without `proof` it is ignored, as on a device.
    pub async fn resume(_: &str, proof: &str) -> Option<String> {
        read(Store::Tab, "browser.answer")
            .filter(|query| query.split('&').any(|part| part == proof))
    }

    pub fn registered(path: &str) -> String {
        format!("{}{path}", origin())
    }
    pub async fn prepare(_: &'static str) -> Option<Self> {
        Some(Self)
    }
    pub fn address(&self) -> String {
        origin()
    }
    /// Afterwards a test finds the address here.
    pub async fn visit(self, url: &str, proof: &str) -> Option<String> {
        let _ = write(Store::Tab, "browser.visited", url);
        Self::resume("", proof).await
    }
}
