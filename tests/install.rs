use std::fs;
#[test]
fn installable_app_with_own_icons() {
    let text = fs::read_to_string("public/index.html").unwrap();
    assert!(text.contains("rel=\"manifest\""));
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read("public/app.webmanifest").unwrap()).unwrap();
    assert_eq!(manifest["name"], "Analytify");
    assert_eq!(manifest["display"], "standalone");
    assert_eq!(manifest["start_url"], "/");
    assert!(manifest["icons"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i["sizes"] == "any" && i["type"] == "image/svg+xml"));
    assert_eq!(manifest["icons"][0]["src"], "/symbol.svg");
}
#[test]
#[ignore = "run after packaging"]
fn worker_contains_only_public_offline_files() {
    let files = fs::read_to_string("public/pkg/offline.txt").unwrap();
    for path in [
        "/index.html",
        "/wordmark.svg",
        "/pkg/analytify_bg.wasm",
        "/stats.css",
    ] {
        assert!(files.lines().any(|f| f == path));
    }
    assert!(!files.contains("/callback"));
    assert!(!files.contains("spotify.com"));
    assert!(fs::metadata("public/worker.js").unwrap().len() > 0);
}
#[test]
#[ignore = "run after packaging"]
fn cold_start_uses_vector_geometry_and_honors_reduced_motion() {
    let html = fs::read_to_string("public/index.html").unwrap();
    let css = fs::read_to_string("public/stats.css").unwrap();
    assert!(html.contains("startup.svg"));
    let logo = fs::read_to_string("public/startup.svg").unwrap();
    assert!(logo.contains("viewBox="));
    assert!(logo.contains("prefers-reduced-motion"));
    assert!(logo.contains("polyline"));
    assert!(!logo.contains(".mp4"));
    assert!(css.contains("prefers-reduced-motion"));
}

#[test]
#[ignore = "requires packaged WebAssembly"]
fn browser_entry_points_come_from_wasm_bindgen() {
    // Compare the actual compiler outputs. Independent bindgen invocations
    // can order their internal closure shims differently.
    for file in ["analytify.js", "analytify_bg.wasm"] {
        assert!(
            fs::read(format!("public/pkg/{file}")).unwrap()
                == fs::read(format!("target/client/{file}")).unwrap()
        );
    }
    let generated = fs::read_to_string("target/worker/offline.js").unwrap();
    let deployed = fs::read_to_string("public/worker.js").unwrap();
    let (data, body) = deployed.split_once(';').unwrap();
    assert!(body == generated.split_once(';').unwrap().1);
    let array = &data[data.find('[').unwrap()..=data.rfind(']').unwrap()];
    let wasm: Vec<u8> = serde_json::from_str(array).unwrap();
    assert!(wasm == fs::read("target/worker/offline_bg.wasm").unwrap());
}
