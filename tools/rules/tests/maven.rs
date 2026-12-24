//! `deploy/maven.gradle` asks Google's copy of Maven Central first.

use std::{fs, path::Path, process::Command};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/maven.gradle");

/// The project that the Dioxus tool writes names its sources in the same two places.
const PROJECT: &str = r#"
buildscript { repositories { google(); mavenCentral() } }
allprojects { repositories { google(); mavenCentral() } }
tasks.register("sources") {
    val build = buildscript.repositories.map { (it as MavenArtifactRepository).url }
    val app = repositories.map { (it as MavenArtifactRepository).url }
    doLast { listOf(build, app).forEach { println(it.joinToString(" ")) } }
}
"#;

#[test]
#[ignore = "requires Gradle"]
fn the_copy_comes_first_and_the_original_stays() {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("maven");
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(project.join("home/init.d")).unwrap();
    fs::write(project.join("settings.gradle.kts"), "").unwrap();
    fs::write(project.join("build.gradle.kts"), PROJECT).unwrap();
    // The place where deploy/android.sh puts it.
    fs::copy(SCRIPT, project.join("home/init.d/maven.gradle")).unwrap();
    let output = Command::new("gradle")
        .args(["--no-daemon", "--offline", "--quiet", "sources"])
        .env("GRADLE_USER_HOME", project.join("home"))
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let said = String::from_utf8(output.stdout).unwrap();
    let expected = "https://maven-central.storage-download.googleapis.com/maven2 \
        https://dl.google.com/dl/android/maven2/ https://repo.maven.apache.org/maven2/";
    assert_eq!(said.lines().collect::<Vec<_>>(), [expected; 2]);
}
