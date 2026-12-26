//! A release only goes out with the right key, and its files are looked at once more afterwards.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const DEPLOY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy");

/// An empty folder of its own.
fn folder(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("analytify-release-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join("out")).unwrap();
    path
}

fn sh(folder: &Path, command: &str) -> String {
    let output = Command::new("bash")
        .args(["-ec", command])
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// Signs a package with an invented key. The tool of Android is a stand-in that only copies.
fn sign(name: &str, options: &[&str]) -> (bool, String, bool) {
    let here = folder(name);
    fs::write(here.join("out/app-unsigned.apk"), "app").unwrap();
    let key = sh(
        &here,
        "openssl req -x509 -newkey rsa:2048 -nodes -subj /CN=Invented -keyout key -out cert 2> /dev/null; cat key cert
        mkdir -p build-tools/34.0.0
        printf '#!/usr/bin/env bash\nif [ $1 = sign ]; then cp \"${@: -1}\" \"${@: -2:1}\"; fi\n' > build-tools/34.0.0/apksigner
        chmod +x build-tools/34.0.0/apksigner",
    );
    let output = Command::new("bash")
        .arg(format!("{DEPLOY}/sign-android.sh"))
        .args(options)
        .current_dir(&here)
        .env("KEY", key)
        .env("ANDROID_HOME", &here)
        .output()
        .unwrap();
    let signed = here.join("out/app.apk").exists();
    fs::remove_dir_all(here).unwrap();
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.success(), said, signed)
}

/// Android refuses an update with another key, so every phone would be stuck on its old version.
#[test]
fn an_app_is_never_released_with_an_unknown_key() {
    let (passed, said, signed) = sign("key", &[]);
    assert!(!passed && !signed);
    assert!(
        said.contains("not the key of the earlier releases"),
        "{said}"
    );
}

/// The test in the emulator has no access to the real key and makes one of its own.
#[test]
fn only_the_test_in_the_emulator_may_use_another_key() {
    let (passed, said, signed) = sign("try", &["--try"]);
    assert!(passed && signed, "{said}");
    let read = |file: &str| fs::read_to_string(format!("{DEPLOY}/{file}")).unwrap();
    assert!(read("try-android.sh").contains("sign-android.sh --try\n"));
    assert!(!read("../.github/workflows/packages.yml").contains("--try"));
}

/// What `check-release.sh` says about a release with these files.
fn problems(name: &str, files: &[&str], change: &str) -> Option<String> {
    let here = folder(name);
    for file in files {
        fs::write(here.join("out").join(file), *file).unwrap();
    }
    sh(&here.join("out"), "sha256sum Analytify* > SHA256SUMS");
    sh(&here.join("out"), change);
    let output = Command::new("bash")
        .arg(format!("{DEPLOY}/check-release.sh"))
        .arg(here.join("out"))
        .output()
        .unwrap();
    fs::remove_dir_all(here).unwrap();
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    (!output.status.success()).then_some(said)
}

const FILES: [&str; 6] = [
    "Analytify-0.0.1-android-aarch64.apk",
    "Analytify-0.0.1-linux-aarch64.AppImage",
    "Analytify-0.0.1-linux-amd64.deb",
    "Analytify-0.0.1-linux-arm64.deb",
    "Analytify-0.0.1-linux-x86_64.AppImage",
    "Analytify-0.0.1-windows-x86_64-setup.exe",
];

#[test]
fn a_complete_release_passes() {
    assert_eq!(problems("complete", &FILES, ":"), None);
}

#[test]
fn a_release_without_one_of_the_apps_is_noticed() {
    for (index, missing) in FILES.iter().enumerate() {
        let others: Vec<_> = FILES.into_iter().filter(|file| file != missing).collect();
        let said = problems(&format!("missing-{index}"), &others, ":").expect(missing);
        let ending = missing.rsplit(['-', '.']).next().unwrap();
        assert!(
            said.contains("::error::") && said.contains(ending),
            "{said}"
        );
    }
}

#[test]
fn a_damaged_or_unlisted_file_is_noticed() {
    let damaged = format!("echo more >> {}", FILES[0]);
    assert!(problems("damaged", &FILES, &damaged).is_some());
    let unlisted = "sed -i /apk/d SHA256SUMS";
    assert!(problems("unlisted", &FILES, unlisted).is_some());
    assert!(problems("no-list", &FILES, "rm SHA256SUMS").is_some());
}

/// The files come from the release page like for everyone else, without any key.
#[test]
fn published_files_are_checked_after_every_release() {
    let path = format!("{DEPLOY}/../.github/workflows/packages.yml");
    let text = fs::read_to_string(path).unwrap();
    let check = text
        .split_once("\n  check:\n")
        .expect("a job named check")
        .1;
    assert!(check.contains("needs: publish"));
    assert!(check.contains("gh release download"));
    assert!(check.contains("deploy/check-release.sh"));
    assert!(!check.contains("secrets."));
}
