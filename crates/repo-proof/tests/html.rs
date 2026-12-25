//! No text of the manifest is read as HTML, and what is missing is never green.

use repo_proof::html::{fill, list, mark, prose, rows, show};
use serde_json::{json, Value};

#[test]
fn a_text_is_not_html() {
    assert_eq!(
        show(&json!("<b a=\"1\" c='1'>&amp;")),
        "&lt;b a=&quot;1&quot; c=&#39;1&#39;&gt;&amp;amp;"
    );
    assert_eq!(show(&json!(["<"])), "[&quot;&lt;&quot;]");
    assert_eq!(
        prose("Say `<b>` & go. (`a`)"),
        "Say <code>&lt;b&gt;</code> &amp; go. (<code>a</code>)"
    );
    assert_eq!(prose("`a` b ` <"), "<code>a</code> b ` &lt;");
    assert_eq!(mark(&json!("<i>")), "<b class=\"red\">&lt;i&gt;</b>");
    assert_eq!(fill(&json!({"a": "<", "b": "{a}"}), "{b} {a}"), "{a} &lt;");
}

#[test]
fn only_a_good_word_is_green() {
    let class = |value: Value| {
        let html = mark(&value);
        html.split('"').nth(1).unwrap().to_string()
    };
    assert_eq!([json!("PASS"), json!("green")].map(class), ["green"; 2]);
    assert_eq!([Value::Null, json!("not measured")].map(class), ["grey"; 2]);
    let bad = [
        json!("FAIL"),
        json!("red"),
        json!("pass"),
        json!(""),
        json!(true),
        json!(0),
    ];
    assert_eq!(bad.map(class), ["red"; 6]);
}

#[test]
fn what_is_missing_is_named() {
    let tests = json!({"passed": 12});
    assert_eq!(
        fill(&tests, "{passed} passed, {failed} failed"),
        "12 passed, not measured failed"
    );
    for wrong in [Value::Null, json!("FAIL"), json!([1])] {
        assert_eq!(fill(&wrong, "{passed} passed"), "not measured");
    }
    assert_eq!(rows(&json!([1, 2])).len(), 2);
    assert!(rows(&Value::Null).is_empty());
    let items = ["a", "b"].map(String::from).into_iter();
    assert_eq!(list(items), "<ul><li>a</li><li>b</li></ul>");
}
