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
    let none = place.look(checks::grade);
    assert!(none.unknown[0].starts_with("pmat: "), "{none:?}");
    let grade = |text: &str| {
        let asked = "[ \"$*\" = 'tdg --format json' ] || exit 2";
        place.tool("pmat", &format!("{asked}\n{}", says(text)));
        word_and_detail(place.look(checks::grade))
    };
    let good = grade(r#"{"score": {"total": 91.26, "grade": "A-"}}"#);
    assert_eq!(good, ("PASS", json!({"grade": "A-", "score": 91.3})));
    assert_eq!(
        grade(r#"{"score": {"total": 80, "grade": "B+"}}"#).0,
        "FAIL"
    );
    for none in [
        "",
        "{}",
        r#"{"score": {"total": null, "grade": null}}"#,
        r#"{"score": {"grade": "A"}}"#,
        r#"{"score": {"total": 91}}"#,
    ] {
        assert_eq!(grade(none), ("not measured", Value::Null), "{none}");
    }
}

#[test]
fn every_script_is_checked() {
    let bare = Place::new();
    let none = bare.file("a.sh", "true\n").look(checks::scripts);
    assert!(none.unknown[0].starts_with("bashrs: "), "{none:?}");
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
    for none in [
        "0 error(s), 0 warning(s)",
        "{\"summary\": {\"errors\": 0}}",
        "",
    ] {
        assert_eq!(lint(none).0, "not measured", "{none}");
    }
    // One error, in the second script only. The tool answers only to its full command, with the ignore file off.
    place.tool(
        "bashrs",
        r#"[ "$1 $2 $3 $4" = "lint --format json --no-ignore" ] || exit 2
n=0; [ "$5" = b/c.sh ] && n=1
echo "{\"summary\": {\"errors\": $n, \"warnings\": 0}}""#,
    );
    let found = place.look(checks::scripts);
    assert_eq!((found.word(), &found.detail["errors"]), ("FAIL", &json!(1)));
    assert_eq!(found.failed, ["b/c.sh has errors: 1"]);
}
