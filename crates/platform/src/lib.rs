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

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use device::folder;
pub use device::{
    WayBack, clear_all, copy_text, device_language, is_online, keep_app, leave_app, local_moment,
    millis, now, on_connection_change, on_dark_change, origin, path_and_query, prefers_dark,
    random_bytes, read, remove, replace_path, save_file, set_bar_color, set_title, share_link,
    write,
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
