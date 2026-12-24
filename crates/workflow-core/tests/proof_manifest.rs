//! The proof manifest may only say what a tool has measured.

use std::path::Path;
use std::process::Command;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Run the manifest script with only these programs in reach. Returns exit code, stderr and manifest.
fn run_with(programs: &[&str]) -> (Option<i32>, String, serde_json::Value) {
    let dir = std::env::temp_dir().join(format!("proof-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    for name in programs {
        let real = ["/usr/bin", "/bin", "/usr/local/bin"].map(|d| Path::new(d).join(name));
        let real = real.iter().find(|p| p.exists()).expect(name);
        std::os::unix::fs::symlink(real, dir.join(name)).unwrap();
    }
    let file = dir.join("manifest.json");
    let mut script = Command::new("/bin/bash");
    script.arg("scripts/generate-proof-manifest.sh");
    script
        .current_dir(ROOT)
        .env("PATH", &dir)
        .env("PROOF_OUT", &file);
    let out = script.output().unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let says = String::from_utf8(out.stderr).unwrap();
    (
        out.status.code(),
        says,
        serde_json::from_str(&text).unwrap(),
    )
}

#[test]
fn a_missing_tool_is_not_measured_and_makes_the_proof_red() {
    let (code, says, manifest) = run_with(&["bash", "cat", "dirname", "git", "grep", "jq"]);
    let gates = &manifest["quality_gates"];
    let tools = ["pv_contracts", "bashrs_lint", "pmat_comply"];
    for name in tools.iter().chain(&["pmat_tdg_grade", "unit_tests"]) {
        assert_eq!(gates[name], "not measured", "{name}");
    }
    assert_eq!(gates["pmat_tdg_score"], serde_json::Value::Null);
    assert_eq!(code, Some(1), "{says}");
    assert!(says.contains("RED"), "{says}");
}
