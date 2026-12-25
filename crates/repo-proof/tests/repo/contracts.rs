//! A contract that holds, and contracts that do not.

use super::place::Place;
use repo_proof::contracts::contracts;
use serde_json::json;

const FAULT: &str = "echo 'fault planted: x'; echo 'fault refused: x';";

/// A repo with one contract: what the check says about it. `pv` is what the tool `pv` does.
fn check(pv: &str, contract: &str) -> (&'static str, String, serde_json::Value) {
    let place = Place::new();
    place.tool("pv", pv).file("contracts/a.yaml", contract);
    place
        .file("b.yaml", "not a contract")
        .file("contracts/README.md", "");
    let found = place.look(contracts);
    let why = [&found.failed[..], &found.unknown[..]].concat().join("; ");
    (found.word(), why, found.detail)
}

fn with_test(command: &str) -> String {
    let command = json!(command);
    format!("falsification_tests:\n- id: FALSIFY-A-001\n  test: {command}\n")
}

#[test]
fn a_good_contract_is_green_with_its_numbers() {
    let other = "echo fault planted: y; echo fault refused: y;";
    let command = format!("echo fault planted: z; {other} echo fault refused: z; echo 2 passed");
    let (word, why, detail) = check(
        "[ \"$2\" = contracts/a.yaml ] && echo Contract is valid",
        &with_test(&command),
    );
    assert_eq!((word, &why[..]), ("PASS", ""));
    let test = json!({"id": "FALSIFY-A-001", "test": command, "result": "PASS", "ran": 2});
    let faults = json!({"planted": 2, "refused": 2});
    let row = json!({"path": "contracts/a.yaml", "valid": true, "result": "PASS", "tests": [test], "faults": faults});
    assert_eq!(detail, json!([row]));
}

/// The contract is red for this reason, and its row says so too.
fn red(pv: &str, contract: &str, why: &str) {
    let (word, said, detail) = check(pv, contract);
    let row = &detail[0]["result"];
    assert_eq!((word, row), ("FAIL", &json!("FAIL")), "{contract}");
    assert!(said.contains(why), "{contract}: {said}");
}

#[test]
fn a_contract_that_does_not_hold_is_red() {
    let good = with_test(&format!("{FAULT} echo 1 passed"));
    for pv in ["echo Contract is valid; exit 1", "echo error"] {
        red(pv, &good, "pv validate does not accept it");
    }
    let valid = "echo Contract is valid";
    red(valid, "falsification_tests: []\n", "no fault is planted");
    red(valid, "a: [", "a.yaml: did not find");
    red(valid, &with_test("echo 1 passed"), "no fault is planted");
    let (plant, refuse) = ("echo fault planted: y;", "echo fault refused: x;");
    for (rest, why) in [
        (
            "echo fault planted: x; echo 1 passed".into(),
            r#"["x", "x"], refused ["x"]"#,
        ),
        (
            format!("{plant} {refuse} echo 1 passed"),
            r#"refused ["x", "x"]"#,
        ),
        ("echo 0 passed".into(), "FALSIFY-A-001: 0 passed, 0 failed"),
        ("echo '1 passed; 1 failed'".into(), "1 passed, 1 failed"),
        ("echo 1 passed; echo why >&2; exit 1".into(), ": why"),
        ("true".into(), "FALSIFY-A-001: 0 passed"),
    ] {
        red(valid, &with_test(&format!("{FAULT} {rest}")), why);
    }
}

#[test]
fn a_test_does_not_find_the_fault_of_another_test() {
    let test =
        |id: &str, words: &str| json!({"id": id, "test": format!("{words} echo '3 passed'")});
    let one = test("A", "echo fault planted: x;");
    let two = test(
        "B",
        "echo fault planted: y; echo fault refused: y; echo fault refused: x;",
    );
    let place = Place::new();
    place.tool("pv", "echo Contract is valid");
    place.file(
        "contracts/a.yaml",
        &with_test(&format!("{FAULT} echo 1 passed")),
    );
    place.file(
        "contracts/b.yaml",
        &json!({"falsification_tests": [one, two, test("C", "echo 1 failed;")]}).to_string(),
    );
    let found = place.look(contracts);
    assert_eq!(found.detail[0]["result"], "PASS");
    let bad = &found.detail[1];
    assert_eq!(
        (&bad["result"], &bad["faults"]),
        (&json!("FAIL"), &json!({"planted": 2, "refused": 2}))
    );
    let row = |n: usize| {
        (
            bad["tests"][n]["result"] == "FAIL",
            bad["tests"][n]["ran"].as_u64(),
        )
    };
    assert_eq!(
        [0, 1, 2].map(row),
        [(true, Some(3)), (true, Some(3)), (true, Some(4))]
    );
    assert_eq!(found.failed.len(), 3, "{:?}", found.failed);
}

#[test]
fn a_repo_without_a_contract_is_not_measured() {
    let found = Place::new().look(contracts);
    assert_eq!((found.word(), found.unknown.len()), ("not measured", 1));
}
