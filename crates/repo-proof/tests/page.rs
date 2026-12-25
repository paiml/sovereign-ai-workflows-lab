//! The page says what the manifest says: nothing more, and what is red or missing stands at the top.

use repo_proof::page::page;
use serde_json::{json, Value};

fn manifest() -> Value {
    json!({
        "title": "A <Course>", "description": "Says \"hello\".", "repo": "paiml/x", "github_url": "https://github.com/paiml/x",
        "pages_url": "https://paiml.github.io/x/", "commit": "abc", "commit_full": "abcdef", "measured_at": "2026-01-31T12:00:00Z",
        "measured_by": "https://github.com/paiml/x/actions/runs/7", "proof": "green", "failed": [], "not_measured": [],
        "simulations": [{"id": "gate", "title": "The Gate"}], "demos": [{"title": "Lesson 1", "result": "PASS"}],
        "contract_results": [{"path": "contracts/a.yaml", "result": "PASS"}], "tests": {"passed": 12, "failed": 0},
    })
}

#[test]
fn a_green_page_has_every_part() {
    let page = page(&manifest());
    for part in [
        "<html lang=\"en\">",
        "<title>A &lt;Course&gt;: proof</title>",
        "content=\"Says &quot;hello&quot;.\"",
        "<link rel=\"canonical\" href=\"https://paiml.github.io/x/\">",
        "\"name\":\"A \\u003cCourse>\"",
        "<b class=\"green\">green</b> at commit",
        "href=\"https://github.com/paiml/x/commit/abcdef\">abc</a>",
        "measured 2026-01-31T12:00:00Z by <a href=\"https://github.com/paiml/x/actions/runs/7\">this CI run</a>",
        "<h2>The Gate</h2>",
        "Lesson 1",
        "contracts/a.yaml",
        "12 passed, 0 failed",
    ] {
        assert!(page.contains(part), "not on the page: {part}");
    }
    assert!(!page.contains("What is not proven") && !page.contains("<Course>"));
}

#[test]
fn what_is_missing_or_red_stands_at_the_top() {
    let mut red = manifest();
    red["proof"] = json!("red");
    red["measured_by"] = json!("local run");
    red["failed"] = json!(["the demo l01 <changed>"]);
    red["not_measured"] = json!(["coverage: no file"]);
    let html = page(&red);
    let (top, _) = html.split_once("<p class=\"over\">Simulation").unwrap();
    for part in [
        "<b class=\"red\">red</b> at commit",
        "by local run.",
        "What is not proven",
        "<li>the demo l01 &lt;changed&gt;</li><li>coverage: no file</li>",
    ] {
        assert!(top.contains(part), "not at the top: {part}");
    }
}

#[test]
fn an_empty_manifest_is_not_green() {
    let empty = page(&json!({}));
    assert!(empty.contains("<b class=\"grey\">not measured</b> at commit"));
    assert!(empty.contains("What is not proven") && !empty.contains("class=\"green\""));
    assert_eq!(
        empty.matches("<div>not measured</div>").count(),
        3,
        "three lists are missing"
    );
    assert_eq!(
        empty.matches("<li>not measured</li>").count(),
        3,
        "and the reasons, and the rules"
    );
}
