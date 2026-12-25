//! The rules with a good answer, a red answer, and no answer. `pmat` is a small script that prints what the test says.

use super::place::Place;
use repo_proof::comply::comply;
use repo_proof::found::Found;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What `pmat` says when its last check, CB-3, has this status.
fn rules(last: &str) -> String {
    answer([("CB-1: a", "Pass"), ("CB-2: b", "Skip"), ("CB-3: c", last)])
}

fn answer(checks: [(&str, &str); 3]) -> String {
    let checks = checks.map(|(name, status)| json!({"name": name, "status": status}));
    json!({"current_version": "3.0", "checks": checks}).to_string()
}

/// The result when `pmat` says `answer`, `.pmat.yaml` and `.pmat.yml` hold these texts, and the repo gives these reasons.
fn check(answer: &str, settings: [&str; 2], reasons: &str) -> Found {
    let place = Place::new();
    let script = format!("cat <<'END'\nsome words\n{answer}\nEND\nexit 1");
    place.tool("pmat", &script);
    for (file, text) in [".pmat.yaml", ".pmat.yml"].iter().zip(settings) {
        if !text.is_empty() {
            place.file(file, text);
        }
    }
    let reasons: BTreeMap<String, String> = serde_json::from_str(reasons).unwrap();
    place.look(|repo| comply(repo, &reasons))
}

const NONE: [&str; 2] = ["", ""];
const OFF: &str = "comply: {checks: {cb-2: {enabled: false}, cb-1: {enabled: true}}}";
const LIMIT: &str = "comply: {checks: {cb-1: {threshold: 9}}}";
const ALL: &str = "comply: {thresholds: {coverage: 1}}";
const SILENT: &str = "comply: {suppressions: [{rules: [cb-3], reason: x}]}";
const LOGIN: &str = r#"{"cb-3": "It needs a login."}"#;

#[test]
fn every_red_rule_needs_a_reason() {
    let all_good = check(&rules("Warn"), NONE, "{}");
    assert_eq!(all_good.word(), "PASS");
    let counts =
        json!({"version": "3.0", "pass": 1, "warn": 1, "fail": 0, "skip": 1, "failed": []});
    assert_eq!(all_good.detail, counts);
    let named = check(&rules("Fail"), NONE, LOGIN);
    assert_eq!((named.word(), &named.detail["fail"]), ("PASS", &json!(1)));
    let row = json!({"id": "CB-3", "state": "failed", "reason": "It needs a login."});
    assert_eq!(named.detail["failed"], json!([row]));
    for (last, settings, reasons, why) in [
        ("Fail", NONE, "{}", "CB-3 is failed, and no reason"),
        ("Fail", NONE, r#"{"CB-3": " "}"#, "CB-3 is failed,"),
        ("Fail", [OFF, ""], LOGIN, "CB-2 is switched off,"),
        ("Pass", NONE, LOGIN, "a reason is given for CB-3, but"),
        ("Pass", ["", OFF], "{}", "CB-2 is switched off,"),
        ("Fail", [SILENT, OFF], "{}", "CB-3 is failed and silenced,"),
        ("Pass", [LIMIT, ""], "{}", "CB-1 is changed,"),
        ("Pass", [ALL, ""], "{}", "COVERAGE is changed,"),
    ] {
        let red = check(&rules(last), settings, reasons);
        assert_eq!((red.word(), red.failed.len()), ("FAIL", 1), "{why}");
        assert!(red.failed[0].contains(why), "{:?}", red.failed);
    }
    let off = check(&rules("Pass"), [OFF, ""], r#"{"CB-2": "x"}"#);
    assert_eq!(off.word(), "PASS");
}

#[test]
fn one_reason_is_for_one_check() {
    let two = |a: &str, b: &str| {
        let answer = answer([("CB-1: a", "Pass"), (a, "Fail"), (b, "Fail")]);
        check(&answer, NONE, r#"{"cb-9 [x]": "It needs a login."}"#)
    };
    let scores = two("CB-9: Score [x]", "CB-9: Score [y]").failed;
    assert_eq!(scores.len(), 1, "{scores:?}");
    assert!(scores[0].contains("CB-9 [Y] is failed,"), "{scores:?}");
    assert_eq!(two("CB-9: a", "CB-9: b").word(), "not measured");
}

#[test]
fn an_answer_that_is_not_known_is_not_green() {
    let nameless = json!({"checks": [{"status": "Pass"}, {"status": "Fail"}]}).to_string();
    let new = rules("New");
    let none = ["{\"checks\": []}", "{\"a\": 1}", "{ broken", "no"];
    for answer in [&new[..], &nameless].into_iter().chain(none) {
        let found = check(answer, NONE, "{}");
        let expected = ("not measured", Value::Null);
        assert_eq!((found.word(), found.detail), expected, "{answer}");
    }
    let broken = check(&rules("Pass"), ["comply: [", ""], "{}");
    assert_eq!(broken.word(), "not measured");
    let no_pmat = Place::new().look(|repo| comply(repo, &BTreeMap::new()));
    assert_eq!(no_pmat.word(), "not measured");
}
