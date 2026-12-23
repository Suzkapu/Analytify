use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{future_to_promise, JsFuture};
use web_sys::{Cache, ExtendableEvent, FetchEvent, ServiceWorkerGlobalScope, Url};
fn scope() -> ServiceWorkerGlobalScope {
    js_sys::global().unchecked_into()
}
const VERSION: &str = env!("ASSET_VERSION");
const FILES: &str = include_str!("../../../public/pkg/offline.txt");
async fn open() -> Result<Cache, JsValue> {
    JsFuture::from(scope().caches()?.open(VERSION))
        .await?
        .dyn_into()
}
#[wasm_bindgen(start)]
pub fn start() {
    let install = Closure::<dyn Fn(ExtendableEvent)>::new(|event: ExtendableEvent| {
        let _ = event.wait_until(&future_to_promise(async {
            let files: js_sys::Array = FILES.lines().map(JsValue::from_str).collect();
            JsFuture::from(open().await?.add_all_with_str_sequence(&files)).await
        }));
    });
    scope().set_oninstall(Some(install.as_ref().unchecked_ref()));
    install.forget();
    let activate = Closure::<dyn Fn(ExtendableEvent)>::new(|event: ExtendableEvent| {
        let _ = event.wait_until(&future_to_promise(async {
            let storage = scope().caches()?;
            let keys = JsFuture::from(storage.keys()).await?;
            for key in js_sys::Array::from(&keys)
                .iter()
                .filter_map(|k| k.as_string())
            {
                if key.starts_with("analytify-shell-") && key != VERSION {
                    JsFuture::from(storage.delete(&key)).await?;
                }
            }
            Ok(JsValue::UNDEFINED)
        }));
    });
    scope().set_onactivate(Some(activate.as_ref().unchecked_ref()));
    activate.forget();
    let fetch = Closure::<dyn Fn(FetchEvent)>::new(|event: FetchEvent| {
        let req = event.request();
        let Ok(url) = Url::new(&req.url()) else {
            return;
        };
        if req.method() != "GET"
            || url.origin() != scope().location().origin()
            || !url.search().is_empty()
        {
            return;
        }
        let mut path = url.pathname();
        if path == "/" {
            path = "/index.html".into();
        }
        if !FILES.lines().any(|file| file == path) {
            return;
        }
        let _ = event.respond_with(&future_to_promise(async move {
            let cached = JsFuture::from(open().await?.match_with_str(&path)).await?;
            if cached.is_undefined() {
                return JsFuture::from(scope().fetch_with_request(&req)).await;
            }
            Ok(cached)
        }));
    });
    scope().set_onfetch(Some(fetch.as_ref().unchecked_ref()));
    fetch.forget();
}
