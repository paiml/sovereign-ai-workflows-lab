//! A tool answers, answers badly, or does not answer.
#![cfg(unix)]

mod place;
use place::Place;
use repo_proof::ask::{Answer, NOT_FOR_TOOLS};
use std::process::Command;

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

/// The test starts itself again with the variables that git gives to a hook.
#[test]
fn a_tool_works_in_its_repo_and_not_in_the_one_of_the_caller() {
    let place = Place::new();
    let names = NOT_FOR_TOOLS.map(|name| format!("${name}"));
    place.tool("tool", &format!("ls bin; echo {}", names.concat()));
    let answer = place.look(|repo| repo.ask(&["tool"])).unwrap();
    assert_eq!((&answer.out[..], &answer.err[..]), ("tool\n\n", ""));
    if std::env::var_os("GIT_DIR").is_none() {
        let mut again = Command::new(std::env::current_exe().unwrap());
        again.arg("a_tool_works_in_its_repo");
        again.envs(NOT_FOR_TOOLS.map(|name| (name, "/nowhere")));
        let said = again.output().unwrap();
        let out = String::from_utf8_lossy(&said.stdout);
        assert!(said.status.success() && out.contains("1 passed"), "{out}");
    }
}

#[test]
fn json_may_come_after_a_few_words() {
    let place = Place::new();
    let read = |script: &str| place.tool("tool", script).look(|r| r.ask_json(&["tool"]));
    let good = "printf 'words {}\\n{\\n\"a\": 1}\\nmore'; echo '{' >&2; exit 1";
    assert_eq!(read(good).unwrap()["a"], 1);
    let one_line = "echo '{\"a\":2} {'; echo '{\"a\":3}'";
    assert_eq!(read(one_line).unwrap()["a"], 2);
    assert_eq!(read("echo why >&2").unwrap_err(), "tool gave no JSON: why");
    for bad in ["echo hello", "echo ' {}'", "printf '{\\n\"a\":'", "true"] {
        let why = read(bad).unwrap_err();
        assert!(
            why.starts_with("tool gave no JSON: ") || why.contains("EOF"),
            "{bad}: {why}"
        );
    }
}
