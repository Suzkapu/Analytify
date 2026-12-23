use std::{fs, path::Path};
fn embed(dir: &Path, out: &mut String) {
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            embed(&path, out);
            continue;
        }
        let name = path
            .strip_prefix("public")
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        out.push_str(&format!(
            "{name:?}=>Some(include_bytes!({:?})),",
            path.canonicalize().unwrap()
        ));
    }
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_BUNDLE").is_some() {
        println!("cargo:rerun-if-changed=public");
        assert!(
            Path::new("public/pkg/analytify_bg.wasm").exists(),
            "package web assets first"
        );
        let mut src = String::from("fn embedded(name:&str)->Option<&'static [u8]>{match name{");
        embed(Path::new("public"), &mut src);
        src.push_str("_=>None}}");
        fs::write(
            Path::new(&std::env::var_os("OUT_DIR").unwrap()).join("embed.rs"),
            src,
        )
        .unwrap();
    }
}
