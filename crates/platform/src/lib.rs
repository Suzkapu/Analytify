//! Everything the app needs from the device it runs on.
//!
//! Screens call these functions and never touch browser APIs themselves. The website uses
//! `browser.rs`, the desktop and Android apps use `native.rs`. Tests run without a device.

#[cfg(target_arch = "wasm32")]
#[path = "browser.rs"]
mod device;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
#[path = "native.rs"]
mod device;
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
#[path = "headless.rs"]
mod device;
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
pub mod pretend;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use device::folder;
#[cfg(all(feature = "native", target_os = "linux"))]
pub use device::graphics;
#[cfg(target_arch = "wasm32")]
pub use device::{CloseRequest, Focus, focused, on_close_request};
pub use device::{
    WayBack, add_widget, can_add_widget, clear_all, copy_text, detach, device_language,
    empty_widget, fill_widget, has_widget, is_online, keep_app, leave_app, local_moment, millis,
    now, on_connection_change, on_dark_change, on_return, origin, path_and_query, pause,
    prefers_dark, random_bytes, read, remove, replace_path, save_file, set_bar_color, set_title,
    share_link, widget_pictures, write,
};

/// What happened to a link the user wanted to pass on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handover {
    Shared,
    /// There is no share menu on this device, so the link went to the clipboard.
    Copied,
    /// The user closed the share menu.
    Cancelled,
    Failed,
}

/// Where a file for the person ended up.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FileSaved {
    /// Among the downloads, under this name.
    Downloads(String),
    Failed,
}

/// Where a value lives and how long it stays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Store {
    /// On this device until someone deletes it.
    Device,
    /// Until this tab closes, or the app on a computer. Used for session credentials.
    Tab,
}

/// The browser refused to save. This happens in private windows or with site data blocked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StorageBlocked;

/// Android adds an ending of its own to a file whose kind does not fit its name.
#[cfg(any(test, target_os = "android"))]
fn kind_of(name: &str) -> &'static str {
    match name.rsplit_once('.') {
        Some((_, "json")) => "application/json",
        Some((_, "csv")) => "text/csv",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_file_is_announced_as_what_its_name_says() {
        let kinds = ["a-2026-05-14.json", "b.csv", "c"].map(super::kind_of);
        let expected = ["application/json", "text/csv", "application/octet-stream"];
        assert_eq!(kinds, expected);
    }
}
