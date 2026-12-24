//! A tool answers, answers badly, or does not answer.
#![cfg(unix)]

mod place;
use place::Place;
use repo_proof::ask::Answer;

#[test]
fn a_tool_answers_or_it_does_not() {
    let place = Place::new();
    let ask = || place.look(|repo| repo.ask(&["tool", "a b"]));
    assert!(ask().unwrap_err().starts_with("tool: "), "it is not there");
    place.tool("tool", "echo \"[$1] 3 passed\"; echo why >&2; echo >&2");
    let (good, out, err) = (true, "[a b] 3 passed\n".into(), "why\n\n".into());
    let answer = Answer { good, out, err };
    assert_eq!((ask().unwrap().last(), ask().unwrap()), ("why", answer));
    place.tool("tool", "echo end; exit 3");
    let answer = ask().unwrap();
    assert_eq!((answer.good, answer.last()), (false, "end"));
}

#[test]
fn numbers_are_added_and_no_number_is_none() {
    let sum = |out: &str, err: &str| {
        let (out, err) = (out.into(), err.into());
        Answer {
            good: true,
            out,
            err,
        }
        .sum(" passed")
    };
    assert_eq!(sum("3 passed; 0 failed\n12 passed", "1 passed"), Some(16));
    assert_eq!(sum("0 passed", ""), Some(0));
    for none in [
        "",
        "nothing",
        "3 failed",
        "all passed",
        "3 passed, all passed",
    ] {
        assert_eq!(sum(none, ""), None, "{none}");
    }
}

#[test]
fn json_may_come_after_a_few_words() {
    let place = Place::new();
    let read = |script: &str| place.tool("tool", script).look(|r| r.ask_json(&["tool"]));
    let good = "printf 'words {}\\n{\\n\"a\": 1}\\nmore'; echo '{' >&2; exit 1";
    assert_eq!(read(good).unwrap()["a"], 1);
    for bad in ["echo hello", "printf '{\\n\"a\":'", "true"] {
        assert!(read(bad).unwrap_err().starts_with("tool"), "{bad}");
    }
}

#[test]
fn only_files_that_git_knows_are_listed() {
    let place = Place::new();
    let files = |patterns: &[&str]| place.look(|repo| repo.files(patterns));
    assert!(files(&["*.sh"]).unwrap_err().contains("no file fits *.sh"));
    place.file("a/é b.sh", "").file("c.md", "").tool("d.sh", "");
    assert_eq!(files(&["*.sh"]).unwrap(), ["a/é b.sh"]);
    assert_eq!(files(&["*.sh", "*.md"]).unwrap().len(), 2);
    place.tool("git", "echo a.sh; echo no repo >&2; exit 128");
    assert_eq!(files(&["*.sh"]).unwrap_err(), "git: no repo");
}
