//! Each part says what its place in the manifest says, and is never green without a measurement.

use repo_proof::parts::{contract, demo, numbers, simulation};
use serde_json::{json, Value};

fn holds(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "{part} is not in {html}");
    }
}

#[test]
fn a_demo_shows_what_was_typed_and_printed() {
    let runs = json!([{"run": "echo '<b>'", "printed": "<b>\n"}, {"run": "ls", "printed": ""}]);
    let steps = json!([{"says": "A tag. (`<b>`)", "runs": runs}]);
    let html = demo(
        &json!({"title": "L1", "at": "L01", "result": "PASS", "github_url": "https://x/l01.md", "steps": steps}),
    );
    holds(
        &html,
        &[
            "<b class=\"green\">PASS</b> L1 <small>commands: 2, at L01</small>",
            "<p>A tag. (<code>&lt;b&gt;</code>)</p>",
            "$ echo &#39;&lt;b&gt;&#39;</span>\n&lt;b&gt;\n",
            "<a href=\"https://x/l01.md\">",
        ],
    );
}

#[test]
fn a_contract_shows_its_tests_and_faults() {
    let test = json!({"id": "FALSIFY-A-001", "test": "cargo test a", "result": "FAIL", "ran": 3});
    let faults = json!({"planted": 4, "refused": 2});
    let html =
        contract(&json!({"path": "a.yaml", "result": "FAIL", "faults": faults, "tests": [test]}));
    holds(
        &html,
        &[
            "<b class=\"red\">FAIL</b> a.yaml <small>faults planted: 4, found: 2</small>",
            "<b class=\"red\">FAIL</b> FALSIFY-A-001: tests that ran: 3, <code>cargo test a</code>",
        ],
    );
}

#[test]
fn a_simulation_has_its_place_and_its_file() {
    let html = simulation(
        &json!({"id": "gate", "title": "The Gate", "says": "It opens.", "wasm": "gate_sim"}),
    );
    holds(
        &html,
        &[
            "<h2>The Gate</h2>",
            "It opens.",
            "<div id=\"gate\" class=\"simulation\">",
            "\"./sim/gate_sim.js\"",
        ],
    );
}

#[test]
fn the_numbers_stand_in_the_table() {
    let rule = json!({"id": "CB-1", "state": "failed", "reason": "It needs a login."});
    let manifest = json!({
        "tests": {"passed": 12, "failed": 0}, "coverage": {"covered": 40, "lines": 41}, "grade": {"grade": "A+", "score": 99.1},
        "scripts": {"files": 4, "errors": 0, "warnings": 5}, "comply": {"pass": 75, "warn": 2, "fail": 1, "skip": 9, "failed": [rule]},
        "quality_gates": {"tests": "PASS", "coverage_target": "FAIL", "grade": "PASS", "bashrs_lint": "PASS", "pmat_comply": "PASS"},
    });
    holds(
        &numbers(&manifest),
        &[
            "<td>12 passed, 0 failed</td><td><b class=\"green\">PASS</b>",
            "<td>40 of 41</td><td><b class=\"red\">FAIL</b>",
            "<td>A+ (99.1)</td>",
            "<td>4 files, 0 errors, 5 warnings</td>",
            "<td>75 pass, 2 warn, 1 fail, 9 do not apply</td>",
            "<li>CB-1 is failed: It needs a login.</li>",
            "commit</th><td></td><td><b class=\"grey\">not measured</b>",
        ],
    );
}

#[test]
fn nothing_is_green_without_a_measurement() {
    for part in [demo, contract, simulation, numbers] {
        let html = part(&Value::Null);
        assert!(
            !html.contains("class=\"green\"") && html.contains("not measured"),
            "{html}"
        );
    }
}
