use crate::{FileSaved, Handover, StorageBlocked, Store};
use analytify_core::Moment;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;

const PREFIX: &str = "analytify.";

fn window() -> web_sys::Window {
    web_sys::window().expect("the website always runs in a window")
}

fn storage(store: Store) -> Option<web_sys::Storage> {
    match store {
        Store::Device => window().local_storage(),
        Store::Tab => window().session_storage(),
    }
    .ok()
    .flatten()
}

pub fn read(store: Store, key: &str) -> Option<String> {
    storage(store)?.get_item(&format!("{PREFIX}{key}")).ok()?
}

pub fn write(store: Store, key: &str, value: &str) -> Result<(), StorageBlocked> {
    storage(store)
        .ok_or(StorageBlocked)?
        .set_item(&format!("{PREFIX}{key}"), value)
        .map_err(|_| StorageBlocked)
}

pub fn remove(store: Store, key: &str) {
    if let Some(storage) = storage(store) {
        let _ = storage.remove_item(&format!("{PREFIX}{key}"));
    }
}

/// Deletes everything Analytify saved here. Other data on the same address stays.
pub fn clear_all() {
    for storage in [Store::Device, Store::Tab].into_iter().filter_map(storage) {
        let keys: Vec<_> = (0..storage.length().unwrap_or(0))
            .filter_map(|i| storage.key(i).ok().flatten())
            .filter(|key| key.starts_with(PREFIX))
            .collect();
        for key in keys {
            let _ = storage.remove_item(&key);
        }
    }
}

/// Hands a file to the browser as a download.
pub fn save_file(name: &str, text: &str) -> FileSaved {
    match download(name, text) {
        Ok(()) => FileSaved::Downloads(name.into()),
        Err(_) => FileSaved::Failed,
    }
}

fn download(name: &str, text: &str) -> Result<(), JsValue> {
    thread_local! {
        /// The browser may still read a file after the click, so its address stays until the next.
        static LAST: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    }
    let parts = js_sys::Array::of1(&text.into());
    let file = web_sys::Blob::new_with_str_sequence(&parts)?;
    let address = web_sys::Url::create_object_url_with_blob(&file)?;
    if let Some(old) = LAST.replace(Some(address.clone())) {
        let _ = web_sys::Url::revoke_object_url(&old);
    }
    let document = window().document().ok_or(JsValue::NULL)?;
    let link: web_sys::HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
    link.set_href(&address);
    link.set_download(name);
    link.click();
    Ok(())
}

pub async fn copy_text(text: &str) -> bool {
    // The clipboard is missing on pages without HTTPS.
    let navigator = window().navigator();
    let available = js_sys::Reflect::get(&navigator, &"clipboard".into())
        .is_ok_and(|clipboard| !clipboard.is_undefined());
    available
        && JsFuture::from(navigator.clipboard().write_text(text))
            .await
            .is_ok()
}

/// Opens the share menu of the device. Copies the link where there is none.
pub async fn share_link(title: &str, url: &str) -> Handover {
    let navigator = window().navigator();
    let can_share =
        js_sys::Reflect::get(&navigator, &"share".into()).is_ok_and(|share| !share.is_undefined());
    if can_share {
        let data = web_sys::ShareData::new();
        data.set_title(title);
        data.set_url(url);
        return match JsFuture::from(navigator.share_with_data(&data)).await {
            Ok(_) => Handover::Shared,
            Err(_) => Handover::Cancelled,
        };
    }
    if copy_text(url).await {
        Handover::Copied
    } else {
        Handover::Failed
    }
}

fn moment(date: &js_sys::Date) -> Moment {
    Moment::from_utc(date.get_time() as i64, -date.get_timezone_offset() as i16)
}

pub fn now() -> Moment {
    moment(&js_sys::Date::new_0())
}

/// Turns a timestamp such as `2026-05-14T10:00:00Z` into the local day and time.
pub fn local_moment(timestamp: &str) -> Option<Moment> {
    let date = js_sys::Date::new(&JsValue::from_str(timestamp));
    (!date.get_time().is_nan()).then(|| moment(&date))
}

/// Runs to the end, whatever happens to the page that started it.
pub fn detach(work: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(work);
}

/// Lets this much time pass.
pub async fn pause(time: Duration) {
    let time = i32::try_from(time.as_millis()).unwrap_or(i32::MAX);
    let mut wake = |done: js_sys::Function, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, time);
    };
    let _ = JsFuture::from(js_sys::Promise::new(&mut wake)).await;
}

pub fn millis() -> f64 {
    js_sys::Date::now()
}

pub fn random_bytes() -> [u8; 32] {
    let mut bytes = [0; 32];
    window()
        .crypto()
        .and_then(|crypto| crypto.get_random_values_with_u8_array(&mut bytes))
        .expect("sign-in needs a secure random source");
    bytes
}

pub fn origin() -> String {
    window().location().origin().unwrap_or_default()
}

pub fn path_and_query() -> (String, String) {
    let location = window().location();
    (
        location.pathname().unwrap_or_default(),
        location.search().unwrap_or_default(),
    )
}

/// Changes the address without loading anything. Removes one-time codes from the history.
pub fn replace_path(path: &str) {
    if let Ok(history) = window().history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(path));
    }
}

/// A website is left by closing its tab.
pub fn leave_app() {}

/// A website can't have a widget.
pub fn can_add_widget() -> bool {
    false
}
pub fn add_widget() -> bool {
    false
}
pub fn has_widget() -> bool {
    false
}
pub fn widget_pictures() -> Vec<String> {
    Vec::new()
}
pub fn fill_widget(_: &str, _: &[(String, Vec<u8>)], _: &[String]) -> Result<(), StorageBlocked> {
    Err(StorageBlocked)
}
pub fn empty_widget() {}

/// Comes back from another website in the same tab.
pub struct WayBack {
    path: &'static str,
}

impl WayBack {
    /// Only on Android the app can start again before the browser is done.
    pub async fn resume(_: &str, _: &str) -> Option<String> {
        None
    }

    /// The address to register at the other website.
    pub fn registered(path: &str) -> String {
        format!("{}{path}", origin())
    }

    pub async fn prepare(path: &'static str) -> Option<Self> {
        Some(Self { path })
    }

    pub fn address(&self) -> String {
        Self::registered(self.path)
    }

    /// Opens another page in this tab, which ends the app. The answer arrives with the next page
    /// load, see `path_and_query`.
    pub async fn visit(self, url: &str, _proof: &str) -> Option<String> {
        window().location().assign(url).ok()?;
        std::future::pending().await
    }
}

/// The name of the tab. Set directly because the server's policy forbids running text as code.
pub fn set_title(title: &str) {
    if let Some(document) = window().document() {
        document.set_title(title);
    }
}

/// The colour of the browser's own bars on a phone.
pub fn set_bar_color(color: &str) {
    let bar = window()
        .document()
        .and_then(|document| document.query_selector("meta[name=theme-color]").ok()?);
    if let Some(bar) = bar {
        let _ = bar.set_attribute("content", color);
    }
}

pub fn device_language() -> String {
    window().navigator().language().unwrap_or_default()
}

fn dark_query() -> Option<web_sys::MediaQueryList> {
    window()
        .match_media("(prefers-color-scheme: dark)")
        .ok()
        .flatten()
}

pub fn prefers_dark() -> bool {
    dark_query().is_none_or(|query| query.matches())
}

/// Calls back whenever the system switches between light and dark, for as long as the app runs.
pub fn on_dark_change(mut changed: impl FnMut(bool) + 'static) {
    if let Some(query) = dark_query() {
        let callback = Closure::<dyn FnMut()>::new(move || changed(prefers_dark()));
        query.set_onchange(Some(callback.as_ref().unchecked_ref()));
        callback.forget();
        // The browser drops the listener together with the query object.
        std::mem::forget(query);
    }
}

/// Calls back whenever someone comes back to this tab from another one or from another app.
pub fn on_return(mut returned: impl FnMut() + 'static) {
    let Some(document) = window().document() else {
        return;
    };
    let page = document.clone();
    let callback = Closure::<dyn FnMut()>::new(move || {
        if !page.hidden() {
            returned();
        }
    });
    let listener = callback.as_ref().unchecked_ref();
    let _ = document.add_event_listener_with_callback("visibilitychange", listener);
    callback.forget();
}

/// Lets the browser keep the app itself, so that it opens without a connection.
pub fn keep_app() {
    // Workers are missing on pages without HTTPS and in some private windows.
    let navigator = window().navigator();
    let available = js_sys::Reflect::get(&navigator, &"serviceWorker".into())
        .is_ok_and(|workers| !workers.is_undefined());
    if available {
        let started = navigator.service_worker().register("/offline-worker.js");
        wasm_bindgen_futures::spawn_local(async move {
            // Without it the app works as before, only not offline.
            let _ = JsFuture::from(started).await;
        });
    }
}

/// The element that has the keyboard.
pub struct Focus(Option<web_sys::HtmlElement>);

pub fn focused() -> Focus {
    let element = window().document().and_then(|page| page.active_element());
    Focus(element.and_then(|element| element.dyn_into().ok()))
}

impl Focus {
    /// Hands the keyboard back once the page is drawn, unless something else has it by then.
    pub fn restore(self) {
        detach(async move {
            pause(Duration::ZERO).await;
            let now = window().document().and_then(|page| page.active_element());
            if let (Some(element), true) = (self.0, now.is_none_or(|now| now.tag_name() == "BODY"))
            {
                let _ = element.focus();
            }
        });
    }
}

#[wasm_bindgen]
extern "C" {
    type CloseWatcher;
    #[wasm_bindgen(constructor, catch)]
    fn new() -> Result<CloseWatcher, JsValue>;
    #[wasm_bindgen(method, setter)]
    fn set_onclose(this: &CloseWatcher, then: &js_sys::Function);
    #[wasm_bindgen(method)]
    fn destroy(this: &CloseWatcher);
}

/// Waits for Back on a phone, or Escape, until it is dropped.
pub struct CloseRequest(Option<(CloseWatcher, Closure<dyn FnMut()>)>);

/// Calls back once when the person wants to close what has opened last. Without this, Back leaves the
/// page. Browsers without it never call.
pub fn on_close_request(asked: impl FnMut() + 'static) -> CloseRequest {
    CloseRequest(CloseWatcher::new().ok().map(|watcher| {
        let callback = Closure::<dyn FnMut()>::new(asked);
        watcher.set_onclose(callback.as_ref().unchecked_ref());
        (watcher, callback)
    }))
}

impl Drop for CloseRequest {
    fn drop(&mut self) {
        if let Some((watcher, _)) = &self.0 {
            watcher.destroy();
        }
    }
}

pub fn is_online() -> bool {
    window().navigator().on_line()
}

/// Calls back whenever the connection is lost or back, for as long as the app runs.
pub fn on_connection_change(mut changed: impl FnMut(bool) + 'static) {
    let callback = Closure::<dyn FnMut()>::new(move || changed(is_online()));
    let listener = callback.as_ref().unchecked_ref();
    for event in ["online", "offline"] {
        let _ = window().add_event_listener_with_callback(event, listener);
    }
    callback.forget();
}
