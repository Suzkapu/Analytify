#[cfg(all(not(target_arch = "wasm32"), not(test)))]
mod desktop;
#[cfg(target_arch = "wasm32")]
mod spotify;
#[cfg(any(test, target_arch = "wasm32"))]
mod stats;
#[cfg(target_arch = "wasm32")]
mod ui;

fn main() {
    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    desktop::run().expect("Cannot start Analytify");
    #[cfg(target_arch = "wasm32")]
    dioxus::launch(ui::app);
}
