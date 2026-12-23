//! Everything the app needs from the device it runs on.
//!
//! Screens call these functions and never touch browser APIs themselves. The website uses
//! `browser.rs`. Desktop and Android get their own module here once those apps are built.

#[cfg(target_arch = "wasm32")]
#[path = "browser.rs"]
mod device;
#[cfg(not(target_arch = "wasm32"))]
#[path = "headless.rs"]
mod device;

pub use device::{
    clear_all, copy_text, device_language, local_moment, millis, now, on_dark_change, open_here,
    origin, path_and_query, prefers_dark, random_bytes, read, remove, replace_path, set_title,
    share_link, write,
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

/// Where a value lives and how long it stays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Store {
    /// On this device until someone deletes it.
    Device,
    /// Until this tab closes. Used for session credentials.
    Tab,
}

/// The browser refused to save. This happens in private windows or with site data blocked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StorageBlocked;
