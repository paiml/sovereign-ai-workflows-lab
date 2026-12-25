//! A tool answers, answers badly, or does not answer.

use super::place::Place;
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

/// The test of the file list runs again with each variable that changes what `*.sh` means to git.
#[test]
fn the_caller_does_not_change_which_files_are_listed() {
    for kind in ["GLOB", "NOGLOB", "LITERAL", "ICASE"] {
        let mut again = Command::new(std::env::current_exe().unwrap());
        again.arg("only_files_that_git_knows");
        again.env(format!("GIT_{kind}_PATHSPECS"), "1");
        let said = again.output().unwrap();
        let out = String::from_utf8_lossy(&said.stdout);
        assert!(
            said.status.success() && out.contains("1 passed"),
            "{kind}: {out}"
        );
    }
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
    assert_eq!(sum("ok: 1 passed, all passed", "(2 passed"), Some(3));
    assert_eq!(sum("0 passed", ""), Some(0));
    for none in [
        "",
        "nothing",
        "3 failed",
        "all passed",
        "sha256 passed",
        "0/3 passed",
        "-3 passed",
        "1.5 passed",
        "1,000 passed",
        "99999999999999999999 passed",
        "18446744073709551615 passed, 1 passed",
    ] {
        assert_eq!(sum(none, ""), None, "{none}");
    }
}

#[test]
fn passed_and_failed_tests_are_counted() {
    for (out, tests) in [
        ("3 passed; 0 failed\n1 passed; 2 failed", Some((4, 2))),
        ("== 3 passed in 0.12s ==", Some((3, 0))),
        ("0 passed; 1 failed\nerror: test failed", Some((0, 1))),
        ("3 passed; 1/2 failed", None),
        ("1 passed, 18446744073709551615 failed, 1 failed", None),
        ("== 1 failed in 0.03s ==", Some((0, 1))),
        ("all passed", None),
        ("", None),
    ] {
        let out = out.into();
        let answer = Answer {
            out,
            ..Answer::default()
        };
        assert_eq!(answer.tests(), tests, "{}", answer.out);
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

#[test]
fn only_files_that_git_knows_are_listed() {
    let place = Place::new();
    let files = |patterns: &[&str]| place.look(|repo| repo.files(patterns));
    assert!(files(&["*.sh"]).unwrap_err().contains("no file fits *.sh"));
    place.file("a/é b.sh", "").file("c.md", "").tool("d.sh", "");
    place.file("e.SH", ""); // not a `*.sh` file, unless case is ignored
    assert_eq!(files(&["*.sh"]).unwrap(), ["a/é b.sh"]);
    assert_eq!(files(&["*.sh", "*.md"]).unwrap().len(), 2);
    place.tool("git", r"printf '\351.sh\0'");
    assert_eq!(files(&["*.sh"]).unwrap_err(), "git: a name is not text");
    place.tool("git", "echo a.sh; echo no repo >&2; exit 128");
    assert_eq!(files(&["*.sh"]).unwrap_err(), "git: no repo");
}
