use std::fs;
#[test]
fn android_prerelease_has_stable_identity() {
    let xml = fs::read_to_string("android/AndroidManifest.xml").unwrap();
    assert!(xml.contains("package=\"net.dynv6.analytify.preview\""));
    assert!(xml.contains("android.intent.category.LAUNCHER"));
    assert!(!xml.contains("android:debuggable=\"true\""));
    assert!(xml.contains("@drawable/symbol"));
}
#[test]
fn obtainium_uses_signed_prereleases() {
    let workflow = fs::read_to_string(".github/workflows/packages.yml").unwrap();
    for required in [
        "apksigner verify",
        "--prerelease",
        "ANDROID_KEYSTORE_BASE64",
        "environment: prerelease",
        "--version-code",
        "--version-name",
    ] {
        assert!(workflow.contains(required), "{required}");
    }
}

#[test]
#[ignore = "requires built Android ARM64 library"]
fn native_load_segments_support_16_kib_pages() {
    let elf = fs::read("target/aarch64-linux-android/release/libanalytify.so").unwrap();
    assert_eq!(&elf[..5], b"\x7fELF\x02");
    let u16_at = |pos: usize| u16::from_le_bytes(elf[pos..pos + 2].try_into().unwrap()) as usize;
    let u64_at = |pos: usize| u64::from_le_bytes(elf[pos..pos + 8].try_into().unwrap()) as usize;
    assert_eq!(u16_at(18), 183);
    let mut loads = 0;
    for i in 0..u16_at(56) {
        let offset = u64_at(32) + u16_at(54) * i;
        if elf[offset..offset + 4] == [1, 0, 0, 0] {
            loads += 1;
            assert!(u64_at(offset + 48) >= 16384);
        }
    }
    assert!(loads > 0);
}
