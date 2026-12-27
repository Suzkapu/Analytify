//! Lets WebKitGTK find the function in `crates/platform/src/beat.rs`. A program normally keeps its
//! functions to itself.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let is = |name: &str| std::env::var_os(name).is_some();
    let linux = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "linux");
    if linux && is("CARGO_FEATURE_DESKTOP") {
        println!("cargo::rustc-link-arg-bins=-Wl,--export-dynamic-symbol=drmWaitVBlank");
    }
}
