//! Stand-in without a device, so that `cargo test` can build every screen.

use crate::{Handover, StorageBlocked, Store};
use analytify_core::{Date, Moment};

pub fn read(_: Store, _: &str) -> Option<String> {
    None
}
pub fn write(_: Store, _: &str, _: &str) -> Result<(), StorageBlocked> {
    Err(StorageBlocked)
}
pub fn remove(_: Store, _: &str) {}
pub fn clear_all() {}
pub async fn copy_text(_: &str) -> bool {
    false
}
pub async fn share_link(_: &str, _: &str) -> Handover {
    Handover::Failed
}
pub fn now() -> Moment {
    Moment::new(Date::new(2026, 5, 14), 12, 0)
}
/// Reads the time as written. There is no local time zone here.
pub fn local_moment(timestamp: &str) -> Option<Moment> {
    let (date, time) = timestamp.split_once('T')?;
    let mut parts = time.split(':');
    Some(Moment::new(
        Date::parse(date)?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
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
pub fn path_and_query() -> (String, String) {
    ("/".into(), String::new())
}
pub fn replace_path(_: &str) {}
pub fn set_title(_: &str) {}
pub fn device_language() -> String {
    "en".into()
}
pub fn prefers_dark() -> bool {
    true
}
pub fn on_dark_change(_: impl FnMut(bool) + 'static) {}
pub fn leave_app() {}

pub struct WayBack;

impl WayBack {
    pub fn registered(path: &str) -> String {
        format!("{}{path}", origin())
    }
    pub async fn prepare(_: &'static str) -> Option<Self> {
        None
    }
    pub fn address(&self) -> String {
        origin()
    }
    pub async fn visit(self, _: &str, _: &str) -> Option<String> {
        None
    }
}
