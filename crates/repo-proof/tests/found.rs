//! One word for the page: what is not measured is never green, and never only red.

use repo_proof::found::Found;
use serde_json::{json, Value};

#[test]
fn a_check_without_an_answer_is_not_green() {
    let green = Found::from(json!(3), vec![]);
    let red = Found::from(json!(3), vec!["a".into()]);
    let grey = Found::unknown("b".into());
    let words = [&green, &red, &grey].map(Found::word);
    assert_eq!(words, ["PASS", "FAIL", "not measured"]);
    let both = Found {
        unknown: vec!["b".into()],
        ..red.clone()
    };
    assert_eq!(both.word(), "not measured");
    assert_eq!((grey.detail, grey.unknown), (Value::Null, vec!["b".into()]));
}
