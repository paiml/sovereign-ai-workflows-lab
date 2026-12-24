//! The proof manifest may only say what a tool has measured. The script runs here with stand-ins for its tools.
#![cfg(unix)]

use serde_json::{json, Value};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::Command;

/// What each tool answers on a good day.
const GOOD: [(&str, &str); 5] = [
    ("git", "[ $1 = status ] || echo 0123456789ab"),
    ("pv", "echo provable-contracts"),
    ("bashrs", "true"),
    ("cargo", "echo 'test result: ok. 3 passed; 0 failed'"),
    (
        "pmat",
        r#"[ $1 = comply ] || echo '{"score":{"total":95.31,"grade":"A"}}'"#,
    ),
];

/// Run the script with these stand-ins. Returns the exit code, stderr and `quality_gates`.
fn run(tools: &[(&str, &str)]) -> (Option<i32>, String, Value) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let real = "awk bash cat cp dirname find grep gzip jq mkdir mktemp rm sed strings wc";
    for name in real.split(' ') {
        let homes = ["/usr/bin", "/bin", "/usr/local/bin", "/opt/homebrew/bin"];
        let mut places = homes.iter().map(|d| Path::new(d).join(name));
        let program = places.find(|p| p.exists()).expect(name);
        symlink(program, bin.join(name)).unwrap();
    }
    for (name, body) in tools {
        let file = bin.join(name);
        std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&file, PermissionsExt::from_mode(0o755)).unwrap();
    }
    let manifest = dir.path().join("manifest.json");
    let mut script = Command::new(bin.join("bash"));
    script
        .arg("scripts/generate-proof-manifest.sh")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .env("PATH", &bin)
        .env("PROOF_OUT", &manifest);
    let out = script.output().unwrap();
    let text = std::fs::read_to_string(&manifest).expect("the manifest is always written");
    let mut json: Value = serde_json::from_str(&text).unwrap();
    let says = String::from_utf8(out.stderr).unwrap();
    (out.status.code(), says, json["quality_gates"].take())
}

#[test]
fn good_tools_make_a_green_proof() {
    let (code, says, gates) = run(&GOOD);
    assert_eq!((code, says.as_str()), (Some(0), ""), "{gates}");
    assert_eq!(gates["pmat_tdg_score"], json!(95.3));
    assert_eq!(gates["unit_tests"], "3 PASS");
}

#[test]
fn a_missing_tool_is_not_measured_and_makes_the_proof_red() {
    for (gone, field) in [
        ("pv", "pv_contracts"),
        ("bashrs", "bashrs_lint"),
        ("cargo", "unit_tests"),
        ("pmat", "pmat_comply"),
        ("pmat", "pmat_tdg_grade"),
    ] {
        let rest = GOOD.into_iter().filter(|(name, _)| *name != gone);
        let (code, says, gates) = run(&rest.collect::<Vec<_>>());
        assert_eq!(gates[field], "not measured", "{gone} is missing");
        assert_eq!(code, Some(1), "{gone} is missing: {says}");
    }
}

#[test]
fn a_bad_answer_makes_the_proof_red() {
    let score = r#"[ $1 = comply ] || echo '{"score":{"grade":"A"}}'"#;
    let grade = r#"[ $1 = comply ] || echo '{"score":{"total":55,"grade":"D+"}}'"#;
    for (tool, answer, field, value) in [
        (
            "pv",
            "[ $1 != validate ] && echo provable-contracts",
            "pv_contracts",
            json!("FAIL"),
        ),
        (
            "pv",
            "echo a pipe viewer",
            "pv_contracts",
            json!("not measured"),
        ),
        ("bashrs", "false", "bashrs_lint", json!("FAIL")),
        ("cargo", "false", "unit_tests", json!("FAIL")),
        ("cargo", "echo no tests", "unit_tests", json!("FAIL")),
        ("pmat", "[ $1 != comply ]", "pmat_comply", json!("FAIL")),
        ("pmat", score, "pmat_tdg_score", json!(null)),
        ("pmat", grade, "pmat_tdg_grade", json!("D+")),
        ("pmat", "echo {", "pmat_tdg_grade", json!("not measured")),
        ("git", "echo ' M README.md'", "hygiene", json!("PASS")),
    ] {
        let mut tools = GOOD;
        tools.iter_mut().find(|t| t.0 == tool).unwrap().1 = answer;
        let (code, says, gates) = run(&tools);
        assert_eq!(gates[field], value, "{tool} answers {answer}");
        assert_eq!(code, Some(1), "{tool} answers {answer}: {says}");
    }
}
