//! A contract that holds, and contracts that do not.
#![cfg(unix)]

mod place;
use place::Place;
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

#[test]
fn a_contract_that_does_not_hold_is_red() {
    let valid = "echo Contract is valid";
    let good = with_test(&format!("{FAULT} echo 1 passed"));
    let run = |rest: &str| with_test(&format!("{FAULT} {rest}"));
    for (pv, contract, why) in [
        (
            "echo Contract is valid; exit 1",
            good.clone(),
            "pv validate does not accept it",
        ),
        ("echo error", good.clone(), "pv validate does not accept it"),
        (
            valid,
            with_test("echo 1 passed"),
            "0 faults planted, 0 refused",
        ),
        (
            valid,
            run("echo 'fault planted: y'; echo 1 passed"),
            "2 faults planted, 1 refused",
        ),
        (
            valid,
            run("echo 'fault planted: y'; echo 'fault refused: x'; echo 1 passed"),
            "or not the same ones",
        ),
        (
            valid,
            run("echo 0 passed"),
            "FALSIFY-A-001: 0 passed, 0 failed",
        ),
        (
            valid,
            run("echo '1 passed; 1 failed'"),
            "FALSIFY-A-001: 1 passed, 1 failed",
        ),
        (
            valid,
            run("echo 1 passed; echo why >&2; exit 1"),
            "0 failed: why",
        ),
        (valid, run("true"), "FALSIFY-A-001: 0 passed"),
        (
            valid,
            "falsification_tests: []\n".into(),
            "0 faults planted",
        ),
        (valid, "a: [".into(), "a.yaml: did not find"),
    ] {
        let (word, said, detail) = check(pv, &contract);
        assert_eq!(
            (word, &detail[0]["result"]),
            ("FAIL", &json!("FAIL")),
            "{contract}"
        );
        assert!(said.contains(why), "{contract}: {said}");
    }
}

#[test]
fn a_red_test_is_named_and_counted() {
    let run = with_test(&format!("{FAULT} echo '1 passed; 2 failed'"));
    let (_, _, detail) = check("echo Contract is valid", &run);
    let test = &detail[0]["tests"][0];
    assert_eq!((&test["result"], &test["ran"]), (&json!("FAIL"), &json!(3)));
}

#[test]
fn a_repo_without_a_contract_is_not_measured() {
    let found = Place::new().look(contracts);
    assert_eq!((found.word(), found.unknown.len()), ("not measured", 1));
}
