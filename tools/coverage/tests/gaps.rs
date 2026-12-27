//! A gap that grows has to be noticed, whatever the reason.

use analytify_coverage::{Gaps, lines, problems, run, table};
use std::collections::BTreeMap;

const PAGE: &str = "crates/page/src/lib.rs";
const PHONE: &str = "crates/phone/src/lib.rs";
/// Ten lines, and tests from line 8.
const TEXT: &str = "fn a() {\n1;\n2;\n3;\n4;\n}\n\n#[cfg(test)]\nmod tests {\n}\n";

fn files() -> BTreeMap<String, String> {
    let file = |name: &str, text: &str| (name.to_string(), text.to_string());
    [
        file(PAGE, TEXT),
        file(PHONE, "// fn not\npub fn ring() {}\n"),
        file(
            "crates/words/src/lib.rs",
            "// no fn here\npub mod a;\npub trait B {\n    fn b();\n}\n",
        ),
    ]
    .into()
}

/// What `llvm-cov` says about the page, with these lines left out.
fn missing(left_out: &[usize]) -> String {
    let mut text = format!("SF:/w/{PAGE}\nFN:1,a\n");
    for line in 1..=9 {
        let times = if left_out.contains(&line) { 0 } else { 4 };
        text += &format!("DA:{line},{times}\n");
    }
    text + "LF:9\nend_of_record\n"
}

fn check(lcov: &str, gaps: &str) -> Vec<String> {
    let files = files();
    let gaps = Gaps::read(gaps).unwrap();
    problems(&lines(lcov, "/w", &files), &files, &gaps)
}

const NEVER: &str = "# Why\n\nnever crates/phone/src/lib.rs Only on a phone\n";

#[test]
fn one_more_line_without_a_test_fails_and_is_named() {
    let known = format!("2 {PAGE}\n{NEVER}");
    assert!(check(&missing(&[2, 3]), &known).is_empty());
    assert!(check(&missing(&[3]), &known).is_empty());
    let found = check(&missing(&[2, 3, 5]), &known);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with(&format!("{PAGE}: 3 lines without a test, 2 were known.")));
    assert!(found[0].ends_with("Lines 2-3, 5"), "{}", found[0]);
    // A file that is not listed has no gap at all.
    assert_eq!(check(&missing(&[4]), NEVER).len(), 1);
    assert!(check(&missing(&[]), NEVER).is_empty());
}

#[test]
fn a_line_counts_once_any_program_ran_it_and_tests_do_not_count() {
    assert_eq!(check(&missing(&[2]), NEVER).len(), 1);
    assert!(check(&(missing(&[2]) + &missing(&[3])), NEVER).is_empty());
    assert!(check(&(missing(&[3]) + &missing(&[2])), NEVER).is_empty());
    assert!(check(&missing(&[8, 9]), NEVER).is_empty());
    assert_eq!(check(&missing(&[7]), NEVER).len(), 1);
    // Libraries of others are not ours to test.
    let foreign = missing(&[]) + "SF:/home/other/src/lib.rs\nDA:1,0\n";
    assert!(check(&foreign, NEVER).is_empty());
}

#[test]
fn a_file_without_numbers_needs_a_reason() {
    let found = check(&missing(&[]), "");
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with(&format!("{PHONE}: no test program contains this file.")));
    let measured = format!("{}SF:/w/{PHONE}\nDA:2,1\n", missing(&[]));
    assert!(check(&measured, "").is_empty());
    let found = check(&measured, NEVER);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with(&format!("{PHONE} is measured now.")));
}

#[test]
fn a_file_that_is_gone_leaves_the_list() {
    let found = check(&missing(&[]), &format!("{NEVER}3 crates/old/src/lib.rs"));
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("crates/old/src/lib.rs is gone."));
}

#[test]
fn a_list_with_a_mistake_is_refused() {
    for wrong in ["many a.rs", "a.rs", "never a.rs", "-1 a.rs"] {
        assert!(Gaps::read(wrong).is_err(), "{wrong}");
    }
    assert!(Gaps::read("1 a.rs\n2 a.rs").is_err());
    assert!(Gaps::read("never a.rs x\nnever a.rs y").is_err());
}

#[test]
fn a_renewed_list_fits_and_keeps_the_reasons() {
    let lines = lines(&missing(&[2, 4]), "/w", &files());
    let renewed = Gaps::read(NEVER).unwrap().renewed(&lines);
    let same = Gaps::read(&format!("2 {PAGE}\n{NEVER}")).unwrap();
    assert_eq!(Gaps::read(&renewed).unwrap(), same);
    let done = same.renewed(&self::lines(&missing(&[]), "/w", &files()));
    assert_eq!(Gaps::read(&done).unwrap(), Gaps::read(NEVER).unwrap());
}

#[test]
fn the_table_sums_up_every_area() {
    let text = table(&lines(&missing(&[2, 4]), "/w", &files()));
    assert!(text.contains("| crates/page | 71.4% |"), "{text}");
    assert!(text.contains("| Everything | 71.4% |"), "{text}");
}

#[test]
fn only_what_ships_or_checks_counts() {
    for counted in [PAGE, "apps/client/src/app.rs", "tools/rules/src/lib.rs"] {
        assert!(run::counts(counted), "{counted}");
    }
    for other in [
        "crates/page/tests/use.rs",
        "apps/client/src/tests/page.rs",
        "crates/page/src/tests.rs",
        "crates/page/build.rs",
        "crates/page/src/style.css",
    ] {
        assert!(!run::counts(other), "{other}");
    }
}

#[test]
fn programs_are_found_between_other_messages() {
    let answer = r#"{"reason":"compiler-artifact","executable":null}
not a message
{"reason":"compiler-artifact","executable":"/t/deps/page-1"}
{"reason":"build-finished","success":true}"#;
    assert_eq!(run::programs(answer), ["/t/deps/page-1"]);
}

#[test]
fn a_helper_for_tests_does_not_hide_what_follows() {
    let text = "#[cfg(test)]\nfn a() {}\nfn b() {}\n".to_string();
    let files = [("a/src/lib.rs".to_string(), text)].into();
    let lines = lines("SF:/w/a/src/lib.rs\nDA:3,0\n", "/w", &files);
    assert_eq!(problems(&lines, &files, &Gaps::default()).len(), 1);
}
