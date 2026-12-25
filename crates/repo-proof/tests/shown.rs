//! A claim of a lesson in the output of a command.

use repo_proof::shown::{hide_times, shows};

const TIME: &str = "at=2026-01-31T12:34:56Z";

#[test]
fn a_claim_stands_there_as_whole_words() {
    for (printed, claim) in [
        ("a\nMIT License\n", "MIT"),
        ("MIT License", "MIT License"),
        ("count=12", "count=12"),
        ("count=12", "12"),
        ("It took 12.", "12"),
        ("12, then 13", "12"),
        ("tests/harness.rs", "rs"),
        ("7,8,9", "7,8,9"),
        ("xa a a", "a a"),
        ("é 1 é", "1"),
        ("--since <time>", "--since <time>"),
        ("on branch 'main'", "main"),
        ("1/3 tests", "3 tests"),
        ("error: denied", "error"),
        ("see a .rs file", ".rs"),
        (TIME, "at"),
        ("x2026-01-31T12:34:56Z", "x"),
        ("12,2026-01-31T12:34:56Z", "12"),
    ] {
        assert!(shows(printed, claim), "{claim:?} is in {printed:?}");
    }
    for (printed, claim) in [
        ("MIT", "GPL"),
        ("MIT", "MI"),
        ("MIT", "IT"),
        ("count=12", "count=1"),
        ("12.5", "12"),
        ("12.5", "5"),
        (".5", "5"),
        ("1,000", "1"),
        ("7,8,9", "8"),
        ("a-b", "a"),
        ("a_b", "b"),
        ("1é", "1"),
        ("a.rs", ".rs"),
        ("x2026-01-31T12:34:56Zy", "xy"),
        ("one\ntwo", "one\ntwo"),
        ("you can't", "you can"),
        ("it’s", "s"),
        (TIME, "34"),
        (TIME, "2026"),
        (TIME, "time"),
        (TIME, "<time>"),
    ] {
        assert!(!shows(printed, claim), "{claim:?} is not in {printed:?}");
    }
}

#[test]
fn only_a_whole_time_is_hidden() {
    assert_eq!(hide_times(TIME), "at=<time>");
    let two = "é2026-01-31T12:00:00Z, 2026-01-31T12:00:01Z\n";
    assert_eq!(hide_times(two), "é<time>, <time>\n");
    for text in [
        "",
        "2026-01-31",
        "2026-01-31T12:00:00",
        "2026-01-31 12:00:00Z",
        "2026-01031T12:00:00Z",
        "2026-01-3xT12:00:00Z",
        "2026-01-31T12:00:00+00:00",
        "ééééééééééé",
    ] {
        assert_eq!(hide_times(text), text);
    }
}
