//! Each check reads a good answer, a red answer, and no answer. The tools are small scripts that print what the test says.

use super::place::Place;
use repo_proof::checks;
use repo_proof::found::Found;
use serde_json::{json, Value};

fn word_and_detail(found: Found) -> (&'static str, Value) {
    (found.word(), found.detail)
}

/// The tool prints `text` and ends badly, as some do when something is red.
fn says(text: &str) -> String {
    format!("cat <<'END'\n{text}\nEND\nexit 1")
}

#[test]
fn the_grade_is_read() {
    let place = Place::new();
    let grade = |text: &str| word_and_detail(place.tool("pmat", &says(text)).look(checks::grade));
    let good = grade(r#"{"score": {"total": 91.26, "grade": "A-"}}"#);
    assert_eq!(good, ("PASS", json!({"grade": "A-", "score": 91.3})));
    assert_eq!(
        grade(r#"{"score": {"total": 80, "grade": "B+"}}"#).0,
        "FAIL"
    );
    for none in [
        "",
        "{}",
        r#"{"score": {"grade": "A"}}"#,
        r#"{"score": {"total": 91}}"#,
    ] {
        assert_eq!(grade(none), ("not measured", Value::Null), "{none}");
    }
}

#[test]
fn every_script_is_checked() {
    let place = Place::new();
    let lint = |text: &str| {
        place.tool("bashrs", &says(&format!("INFO Linting\n{text}")));
        word_and_detail(place.look(checks::scripts))
    };
    let said = |errors: u64, warnings: u64| {
        json!({"file": "a.sh", "summary": {"errors": errors, "warnings": warnings}}).to_string()
    };
    assert_eq!(lint(&said(0, 0)).0, "not measured", "there is no script");
    place.file("a.sh", "true\n").file("b/c.sh", "true\n");
    let detail = json!({"files": 2, "errors": 0, "warnings": 6});
    assert_eq!(lint(&said(0, 3)), ("PASS", detail));
    assert_eq!(lint(&said(1, 0)).0, "FAIL");
    for none in [
        "0 error(s), 0 warning(s)",
        "{\"summary\": {\"errors\": 0}}",
        "",
    ] {
        assert_eq!(lint(none).0, "not measured", "{none}");
    }
}

#[test]
fn a_change_that_is_not_in_the_commit_is_named() {
    let place = Place::new();
    assert_eq!(place.look(checks::clean).word(), "PASS");
    place
        .file(".gitignore", "target\n")
        .file("b.txt", "")
        .commit();
    place.late("target", "").late(".git/info/exclude", "bin\n");
    assert_eq!(place.look(checks::clean).word(), "PASS");
    place.file("a.txt", "").late("b.txt", "b").tool("tool", "");
    let named = ["A  a.txt", " M b.txt", "bin/tool"].map(|f| format!("not in the commit: {f}"));
    assert_eq!(place.look(checks::clean).failed, named);
    place.tool("git", "exit 1");
    assert_eq!(place.look(checks::clean).word(), "not measured");
}
