mod startup;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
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
fn copy_assets(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for item in fs::read_dir(source).unwrap() {
        let item = item.unwrap();
        let dest = destination.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_assets(&item.path(), &dest);
        } else {
            fs::copy(item.path(), dest).unwrap();
        }
    }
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
    // This bindgen target emits a self-starting ES module with standard fetch
    // and WebAssembly APIs. No Deno executable is needed.
    generate("analytify", "deno", "target/client");
    copy_assets(Path::new("target/client"), Path::new("public/pkg"));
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
    // Service workers cannot await a fetch during module evaluation. Link the
    // worker bytes at build time, retaining bindgen's synchronous entry point.
    generate("offline", "module", "target/worker");
    let bindings = fs::read_to_string("target/worker/offline.js").unwrap();
    let body = bindings
        .strip_prefix("import source wasmModule from \"./offline_bg.wasm\";")
        .expect("wasm-bindgen changed its WebAssembly import");
    let bytes = fs::read("target/worker/offline_bg.wasm").unwrap();
    let linked =
        format!("const wasmModule = new WebAssembly.Module(new Uint8Array({bytes:?}));{body}");
    fs::write("public/worker.js", linked).unwrap();
}
