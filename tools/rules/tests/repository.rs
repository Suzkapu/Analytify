//! The workflows in this repository follow the rules.

use analytify_rules::{jobs_missing_from_gate, workflow_problems};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn workflows() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows")
}

#[test]
fn every_workflow_follows_the_rules() {
    let mut checked = 0;
    let mut problems = Vec::new();
    for entry in fs::read_dir(workflows()).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        problems.extend(
            workflow_problems(&text)
                .into_iter()
                .map(|p| format!("{name}: {p}")),
        );
        checked += 1;
    }
    assert!(checked >= 4, "only {checked} workflows were found");
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_quality_gate_waits_for_every_check() {
    let text = fs::read_to_string(workflows().join("quality.yml")).unwrap();
    assert_eq!(jobs_missing_from_gate(&text, "gate"), Vec::<String>::new());
}

/// Builds of a commit that nobody needs any more would keep the newest one waiting. The tests of
/// `checks.yml` run to the end for every push.
#[test]
fn a_new_push_stops_older_builds_except_where_releases_come_from() {
    let start = |file: &str| {
        let text = fs::read_to_string(workflows().join(file)).unwrap();
        text.split_once("\njobs:\n").unwrap().0.to_owned()
    };
    // The run number is different every time, so nothing on these two branches is ever stopped.
    let releases =
        r#"contains(fromJSON('["main", "development"]'), github.ref_name) && github.run_id"#;
    // Other workflows call Quality, and the name keeps it apart from them.
    for (file, name) in [("quality.yml", "quality"), ("packages.yml", "packages")] {
        let expected = format!(
            "\nconcurrency:\n  group: {name}-${{{{ {releases} || github.ref }}}}\n  cancel-in-progress: true\n"
        );
        assert!(start(file).contains(&expected), "{file}");
    }
    assert!(!start("checks.yml").contains("concurrency:"));
}

/// Some packages have so many rules that one job reaches its time limit.
#[test]
fn a_package_split_into_parts_misses_none_of_them() {
    let text = fs::read_to_string(workflows().join("quality.yml")).unwrap();
    assert!(text.contains(r#"--shard "$PART""#));
    let mut packages = BTreeMap::<_, Vec<_>>::new();
    for line in text.lines() {
        let entry = line.trim().strip_prefix("- { package: ");
        if let Some((package, part)) = entry.and_then(|entry| entry.split_once(", part: ")) {
            let part = part.trim_end_matches(" }");
            packages.entry(package).or_default().push(part);
        }
    }
    for (package, mut parts) in packages.clone() {
        parts.sort_unstable();
        let all: Vec<_> = (0..parts.len())
            .map(|part| format!("{part}/{}", parts.len()))
            .collect();
        assert_eq!(parts, all, "{package}");
    }
    assert!(packages["analytify-storage"].len() > 1);
}

/// A broken rule can make every test draw the widget. Drawn without optimisation, that reached the
/// time limit on a slow computer and kept the website from being published.
#[test]
fn tests_draw_the_widget_quickly() {
    let text = fs::read_to_string(workflows().join("../../Cargo.toml")).unwrap();
    let (_, profile) = text
        .split_once("[profile.dev.package.analytify-widget]\n")
        .expect("a profile for the widget");
    assert!(profile.starts_with("opt-level = 2\n"));
}

#[test]
fn the_website_waits_for_every_check() {
    let text = fs::read_to_string(workflows().join("deploy.yml")).unwrap();
    // Only these two run afterwards, see below.
    assert_eq!(jobs_missing_from_gate(&text, "publish"), ["look", "back"]);
    assert!(
        text.contains("uses: ./.github/workflows/quality.yml"),
        "Quality does not run before publishing"
    );
}

/// Whoever looks at the published website never holds the key of the server, and only a page that
/// really failed brings the previous version back.
#[test]
fn a_published_website_is_opened_and_can_go_back() {
    let text = fs::read_to_string(workflows().join("deploy.yml")).unwrap();
    let part = |from: &str, to: &str| {
        let rest = text.split_once(from).expect(from).1;
        rest.split_once(to).map_or(rest, |(part, _)| part)
    };
    let look = part("\n  look:\n", "\n  back:\n");
    assert!(look.contains("needs: publish"));
    assert!(look.contains("every_page_opens_on_a_phone_and_a_computer"));
    assert!(!look.contains("secrets.") && !look.contains("environment:"));
    let back = part("\n  back:\n", "\n  unknown:\n");
    assert!(back.contains("needs: [publish, look]"));
    assert!(back.contains("needs.look.outputs.pages == 'failure'"));
    assert!(back.contains("deploy/web.sh --back"));
}

/// Android mounts its shared storage a moment after it says that it has started. The test of the app
/// restarts Android, so it keeps what it read from the screen elsewhere.
#[test]
fn the_test_of_the_android_app_does_not_need_the_shared_storage() {
    let text = fs::read_to_string(workflows().join("../../deploy/try-android.sh")).unwrap();
    assert!(!text.contains("/sdcard"));
}
