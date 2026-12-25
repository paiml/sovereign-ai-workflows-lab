//! A scene gets what the manifest holds, or a reason.

use proof_stage::record::record;
use serde_json::{json, Value};

fn manifest() -> Value {
    let step = json!({"says": "It says.", "runs": [{"run": "ls", "printed": "a\n", "ms": 4.5}]});
    let demo = |id: &str, steps: &[&Value]| json!({"id": id, "result": "PASS", "steps": steps, "at": "L01"});
    let demos = [demo("a", &[]), demo("b", &[&step, &step])];
    json!({"schema": "s", "commit": "abc", "measured_at": "today", "demos": demos})
}

#[test]
fn the_record_is_what_the_manifest_holds() {
    let record = record(&manifest().to_string(), "b").unwrap();
    assert_eq!(
        (&record.from[..], record.steps.len()),
        ("commit abc, today", 2)
    );
    let step = &record.steps[1];
    let run = &step.runs[0];
    assert_eq!(
        (&step.says[..], &run.run[..], &run.printed[..]),
        ("It says.", "ls", "a\n")
    );
    assert_eq!(run.ms, 4.5);
}

#[test]
fn what_is_missing_is_not_filled_in() {
    let why = |id: &str, place: &str, value: Value| {
        let mut manifest = manifest();
        *manifest.pointer_mut(place).expect("a place") = value;
        record(&manifest.to_string(), id).expect_err(place)
    };
    let same = || json!("s");
    assert_eq!(
        why("c", "/schema", same()),
        "the demo c is not in the manifest"
    );
    assert_eq!(
        why("a", "/schema", same()),
        "the demo a is PASS with 0 steps"
    );
    assert_eq!(
        why("b", "/demos/1/result", json!("FAIL")),
        "the demo b is FAIL with 2 steps"
    );
    for place in ["/commit", "/measured_at", "/demos", "/demos/1/steps/0/says"] {
        assert!(why("b", place, json!(null)).starts_with("manifest: "));
    }
    let no_time = json!({"run": "ls", "printed": "a\n"});
    assert!(why("b", "/demos/1/steps/0/runs/0", no_time).contains("missing field `ms`"));
    let mut no_commit = manifest();
    no_commit.as_object_mut().unwrap().remove("commit");
    let why = record(&no_commit.to_string(), "b").unwrap_err();
    assert!(why.contains("missing field `commit`"));
    assert!(record("no json", "b").is_err());
}
