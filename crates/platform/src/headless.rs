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
