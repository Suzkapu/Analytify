use std::fs;
#[test]
#[ignore = "requires Linux AppImage staging directory"]
fn appimage_uses_bundled_launcher_and_scalable_icon() {
    let metadata = fs::read_to_string("target/AppDir/Analytify.desktop").unwrap();
    assert!(metadata.contains("Exec=Analytify\n"));
    assert!(metadata.contains("Icon=Analytify\n"));
    assert_eq!(
        fs::read("target/AppDir/Analytify.svg").unwrap(),
        fs::read("public/symbol.svg").unwrap()
    );
    assert_eq!(
        fs::canonicalize("target/AppDir/AppRun").unwrap(),
        fs::canonicalize("target/AppDir/usr/bin/Analytify").unwrap()
    );
}
