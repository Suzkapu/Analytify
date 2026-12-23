mod startup;
use std::{
    collections::hash_map::DefaultHasher,
    fs::{self, OpenOptions},
    hash::{Hash, Hasher},
    io::Write,
    path::Path,
    process::Command,
};
fn generate(name: &str, target: &str, out: &str) {
    assert!(Command::new("wasm-bindgen")
        .args([
            "--target",
            target,
            "--no-typescript",
            "--out-dir",
            out,
            &format!("target/wasm32-unknown-unknown/release/{name}.wasm")
        ])
        .status()
        .unwrap()
        .success());
}
fn list(folder: &Path, files: &mut Vec<String>) {
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            list(&path, files);
        } else if matches!(
            path.extension().and_then(|v| v.to_str()),
            Some("js" | "wasm")
        ) {
            files.push(format!(
                "/{}",
                path.strip_prefix("public").unwrap().display()
            ));
        }
    }
}
fn main() {
    fs::write("public/startup.svg", startup::draw()).unwrap();
    generate("analytify", "web", "public/pkg");
    // Generated bindings must start without inline scripts under the site's CSP.
    writeln!(
        OpenOptions::new()
            .append(true)
            .open("public/pkg/analytify.js")
            .unwrap(),
        "await __wbg_init();"
    )
    .unwrap();
    let mut files: Vec<String> = [
        "index.html",
        "stats.css",
        "startup.svg",
        "symbol.svg",
        "wordmark.svg",
        "app.webmanifest",
    ]
    .iter()
    .map(|name| format!("/{name}"))
    .collect();
    list(Path::new("public/pkg"), &mut files);
    files.sort();
    let mut hash = DefaultHasher::new();
    for file in &files {
        file.hash(&mut hash);
        fs::read(format!("public{file}")).unwrap().hash(&mut hash);
    }
    fs::write("public/pkg/offline.txt", files.join("\n")).unwrap();
    assert!(Command::new("cargo")
        .args([
            "build",
            "--locked",
            "-p",
            "offline",
            "--release",
            "--target",
            "wasm32-unknown-unknown"
        ])
        .env(
            "ASSET_VERSION",
            format!("analytify-shell-{:x}", hash.finish())
        )
        .status()
        .unwrap()
        .success());
    generate("offline", "no-modules", "target/worker");
    // Worker registration must finish synchronously, before the install event.
    let wasm = fs::read("target/worker/offline_bg.wasm").unwrap();
    let glue = fs::read_to_string("target/worker/offline.js").unwrap();
    fs::write(
        "public/worker.js",
        format!("{glue}\nwasm_bindgen.initSync({{module:new Uint8Array({wasm:?})}});"),
    )
    .unwrap();
}
