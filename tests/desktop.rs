#[path = "../src/desktop.rs"]
mod desktop;
#[test]
fn routes_only_public_assets() {
    assert_eq!(desktop::route("/callback?code=secret"), Some("index.html"));
    assert_eq!(desktop::route("/pkg/app.wasm"), Some("pkg/app.wasm"));
    for bad in [
        "/../Cargo.toml",
        "/.git/config",
        "//etc/passwd",
        "/pkg/../../src/main.rs",
        "/pkg/a\\b",
        "/src/main.rs",
    ] {
        assert_eq!(desktop::route(bad), None);
    }
}
