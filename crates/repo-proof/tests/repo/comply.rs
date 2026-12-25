//! The rules with a good answer, a red answer, and no answer. `pmat` is a small script that prints what the test says.

use super::place::Place;
use repo_proof::comply::comply;
use repo_proof::found::Found;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What `pmat` says when its last check, CB-3, has this status.
fn rules(last: &str) -> String {
    let checks = [("CB-1: a", "Pass"), ("CB-2: b", "Skip"), ("CB-3: c", last)];
    let checks = checks.map(|(name, status)| json!({"name": name, "status": status}));
    json!({"current_version": "3.0", "checks": checks}).to_string()
}

/// The result when `pmat` says `answer`, `.pmat.yaml` holds `off`, and the repo names these checks with a reason.
fn check(answer: &str, off: &str, named: &[(&str, &str)]) -> Found {
    let place = Place::new();
    place.tool(
        "pmat",
        &format!("cat <<'END'\nsome words\n{answer}\nEND\nexit 1"),
    );
    if !off.is_empty() {
        place.file(".pmat.yaml", off);
    }
    let named = named
        .iter()
        .map(|(id, why)| (id.to_string(), why.to_string()));
    let named: BTreeMap<String, String> = named.collect();
    place.look(|repo| comply(repo, &named))
}

const OFF: &str =
    "comply:\n  checks:\n    cb-2:\n      enabled: false\n    cb-1:\n      enabled: true\n";
const LOGIN: (&str, &str) = ("cb-3", "It needs a login.");

#[test]
fn every_red_rule_needs_a_reason() {
    let all_good = check(&rules("Warn"), "", &[]);
    assert_eq!(all_good.word(), "PASS");
    let counts =
        json!({"version": "3.0", "pass": 1, "warn": 1, "fail": 0, "skip": 1, "failed": []});
    assert_eq!(all_good.detail, counts);
    let named = check(&rules("Fail"), "", &[LOGIN]);
    assert_eq!((named.word(), &named.detail["fail"]), ("PASS", &json!(1)));
    let row = json!({"id": "CB-3", "state": "failed", "reason": "It needs a login."});
    assert_eq!(named.detail["failed"], json!([row]));
    for (last, off, named, why) in [
        ("Fail", "", vec![], "CB-3 is failed, and no reason"),
        (
            "Fail",
            "",
            vec![("CB-3", " ")],
            "CB-3 is failed, and no reason",
        ),
        (
            "Fail",
            OFF,
            vec![LOGIN],
            "CB-2 is switched off, and no reason",
        ),
        ("Pass", "", vec![LOGIN], "a reason is given for CB-3, but"),
    ] {
        let red = check(&rules(last), off, &named);
        assert_eq!((red.word(), red.failed.len()), ("FAIL", 1), "{why}");
        assert!(red.failed[0].contains(why), "{:?}", red.failed);
    }
    assert_eq!(check(&rules("Pass"), OFF, &[("CB-2", "x")]).word(), "PASS");
}

#[test]
fn no_change_of_the_settings_is_hidden() {
    let silent = "comply:\n  suppressions:\n    - rules: [cb-1]\n      reason: x\n";
    let limit = "comply:\n  checks:\n    cb-1:\n      threshold: 9\n";
    for (file, text, state) in [
        (".pmat.yml", OFF, "CB-2 is switched off,"),
        (".pmat.yaml", silent, "CB-1 is silenced,"),
        (".pmat.yaml", limit, "CB-1 is changed,"),
    ] {
        let place = Place::new();
        let answer = rules("Pass");
        place
            .tool("pmat", &format!("echo '{answer}'"))
            .file(file, text);
        let red = place.look(|repo| comply(repo, &BTreeMap::new()));
        assert_eq!((red.word(), red.failed.len()), ("FAIL", 1), "{state}");
        assert!(red.failed[0].contains(state), "{:?}", red.failed);
    }
}

#[test]
fn an_answer_that_is_not_known_is_not_green() {
    let nameless = json!({"checks": [{"status": "Pass"}, {"status": "Fail"}]});
    for answer in [
        &rules("New"),
        "{\"checks\": []}",
        "{\"a\": 1}",
        "{ broken",
        "no",
        &nameless.to_string(),
    ] {
        let found = check(answer, "", &[]);
        assert_eq!(
            (found.word(), found.detail),
            ("not measured", Value::Null),
            "{answer}"
        );
    }
    assert_eq!(
        check(&rules("Pass"), "comply: [", &[]).word(),
        "not measured"
    );
    let no_pmat = Place::new().look(|repo| comply(repo, &BTreeMap::new()));
    assert_eq!(no_pmat.word(), "not measured");
}
