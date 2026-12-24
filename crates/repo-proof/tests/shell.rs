//! The commands run for real, in a fresh clone of this repo.
#![cfg(unix)]

use repo_proof::shell::{run, Run};
use std::io::{Result, Write};
use std::path::Path;
use std::process::{Command, Stdio};

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn runs(repo: &Path, at: &str, commands: &[&str]) -> Result<Vec<Run>> {
    let commands: Vec<String> = commands.iter().map(|c| c.to_string()).collect();
    run(repo, at, &commands)
}

/// Run each command (what it is, what it prints, its exit code) in a clone of this repo.
fn check(steps: &[(&str, &str, i32)]) {
    let commands: Vec<&str> = steps.iter().map(|s| s.0).collect();
    let runs = runs(REPO.as_ref(), "HEAD", &commands).unwrap();
    let seen = runs.iter().map(|r| (&*r.command, &*r.printed, r.exit));
    assert_eq!(seen.collect::<Vec<_>>(), steps);
}

#[test]
fn each_command_has_its_own_output_and_exit_code() {
    check(&[
        ("head -n 1 LICENSE", "MIT License\n", 0),
        (
            "echo 'it is' > note; printf '\\n\\nno end'",
            "\n\nno end",
            0,
        ),
        (
            "cat note; echo no > /dev/stderr; echo yes; exit 3",
            "it is\nno\nyes\n",
            3,
        ),
        (
            "ls -A ..; ls -A ~; (sleep 0.1; echo late) &",
            "home\nrepo\nlate\n",
            0,
        ),
    ]);
}

#[test]
fn only_files_stay_from_one_command_to_the_next() {
    check(&[
        ("x=5; cd crates; echo $x > ../note; false", "", 1),
        ("echo \"$?$x\"; cat note", "0\n5\n", 0),
        ("echo $PATH $LC_ALL $TZ $#", "/usr/bin:/bin C UTC 0\n", 0),
        ("echo ${CARGO_MANIFEST_DIR-none}; git remote", "none\n", 0),
    ]);
}

/// This test starts itself again, with an input that a command must not see.
#[test]
fn the_input_of_the_caller_stays_out() {
    if std::env::var_os("WITH_INPUT").is_some() {
        return check(&[("cat", "", 0)]);
    }
    let mut again = Command::new(std::env::current_exe().unwrap());
    again
        .arg("the_input_of_the_caller")
        .env("WITH_INPUT", "yes");
    again.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = again.spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"secret\n").unwrap();
    let said = child.wait_with_output().unwrap().stdout;
    assert!(String::from_utf8_lossy(&said).contains("ok. 1 passed"));
}

#[test]
fn time_is_taken_for_each_command() {
    let runs = runs(REPO.as_ref(), "HEAD", &["true", "sleep 0.5", "true"]).unwrap();
    let [before, pause, after] = [0, 1, 2].map(|n| runs[n].ms);
    assert!(before > 0.0 && pause >= 500.0 && before < pause && after < pause);
}

/// The copy has the tag `L01`, the branch `side`, and no commit at `HEAD`: only the tag can give the files.
#[test]
fn a_tag_gives_the_files_of_that_tag() {
    let copy = tempfile::tempdir().unwrap();
    let make = "git clone -qn \"$1\" . && git tag -f L01 && git branch side &&
        git symbolic-ref HEAD refs/heads/none";
    let mut shell = Command::new("sh");
    shell.args(["-c", make, "sh", REPO]).current_dir(&copy);
    shell.env_clear().env("PATH", "/usr/bin:/bin");
    assert!(shell.status().unwrap().success());
    let runs = |at| runs(copy.path(), at, &["head -n 1 LICENSE"]);
    assert_eq!(runs("L01").unwrap()[0].printed, "MIT License\n");
    for no_tag in ["side", "L01^0", "HEAD"] {
        let why = runs(no_tag).unwrap_err().to_string();
        assert!(why.contains(no_tag), "{why}");
    }
}

#[test]
fn what_does_not_work_is_an_error() {
    let why = |repo: &str, command| {
        let runs = runs(repo.as_ref(), "HEAD", &["true", command]);
        runs.unwrap_err().to_string()
    };
    assert!(why(REPO, "printf '\\376'").contains("376'`: invalid utf-8"));
    assert!(why(REPO, "kill -KILL $$").contains("$$`: a signal"));
    let no_repo = why("/", "true");
    assert!(no_repo.contains("not a git repository") || no_repo.contains("does not exist"));
}
