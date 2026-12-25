//! A folder with one demo that holds and one that does not.

use super::place::Place;
use repo_proof::form::intro;
use repo_proof::lessons::lessons;
use serde_json::{json, Value};

fn demo(printed: &str) -> String {
    let head = intro("Lesson 1", "HEAD");
    format!("{head}\n\n> It says a word. (`word`)\n\n```console\n$ echo a word\n{printed}\n```\n")
}

#[test]
fn a_demo_that_prints_something_else_is_red() {
    let place = Place::new();
    let look = || place.look(|repo| lessons(repo, "https://x/blob/abc"));
    assert_eq!(look().word(), "not measured", "there is no demo");
    place.file("demos/README.md", "not a demo");
    place.file("demos/old/l01.md", "not a demo");
    place.file("demos/l01.md", &demo("a word"));
    place.commit();
    let green = look();
    assert_eq!(
        (green.word(), green.failed.len()),
        ("PASS", 0),
        "{:?}",
        green.failed
    );
    let mut row = green.detail[0].clone();
    let ms = row["steps"][0]["runs"][0]["ms"].take();
    assert!(
        ms.as_f64().is_some_and(|ms| ms > 0.),
        "it took no time: {ms}"
    );
    let run = json!({"run": "echo a word", "printed": "a word\n", "exit": 0, "ms": null});
    let steps = json!([{"says": "It says a word. (`word`)", "runs": [run]}]);
    let expected = json!({"id": "l01", "kind": "terminal", "path": "demos/l01.md", "result": "PASS", "at": "HEAD",
        "github_url": "https://x/blob/abc/demos/l01.md", "title": "Lesson 1", "steps": steps});
    assert_eq!(row, expected);

    // What is not in the commit is not the demo of the link.
    place.file("demos/l01.md", &demo("a word").replace("Lesson 1", "Later"));
    assert_eq!(look().detail[0]["title"], "Lesson 1");
    place.file("demos/l02.md", &demo("another word"));
    let why = look().failed;
    assert!(why[0].starts_with("demos/l02.md: git: "), "{why:?}");

    place.file("demos/m #?%.md", &demo("a word")).commit();
    let red = look();
    assert_eq!((red.word(), red.failed.len()), ("FAIL", 1));
    assert!(
        red.failed[0].starts_with("demos/l02.md: ") && red.failed[0].contains("another word"),
        "{:?}",
        red.failed
    );
    let link = "https://x/blob/abc/demos/m%20%23%3F%25.md";
    assert_eq!(red.detail[2]["github_url"], link);
    let row = &red.detail[1];
    assert_eq!(
        (&row["id"], &row["result"]),
        (&json!("l02"), &json!("FAIL"))
    );
    assert_eq!(
        (&row["steps"], &red.detail[0]["result"]),
        (&Value::Null, &json!("PASS"))
    );
}
