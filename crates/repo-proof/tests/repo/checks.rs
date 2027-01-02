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
