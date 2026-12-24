//! The commands run for real, in a fresh clone of this repo.
#![cfg(unix)]

use repo_proof::shell::{run, Run};
use std::io::{Result, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn runs(repo: &str, commands: &[&str]) -> Result<Vec<Run>> {
    let commands: Vec<String> = commands.iter().map(|c| c.to_string()).collect();
    run(Path::new(repo), &commands)
}

/// Run each command (what it is, what it prints, its exit code) in a clone of this repo.
fn check(steps: &[(&str, &str, i32)]) {
    let commands: Vec<&str> = steps.iter().map(|s| s.0).collect();
    let runs = runs(REPO, &commands).unwrap();
    let seen = runs.iter().map(|r| (&*r.command, &*r.printed, r.exit));
    assert_eq!(seen.collect::<Vec<_>>(), steps);
}

#[test]
fn each_command_has_its_own_output_and_exit_code() {
    check(&[
        ("head -n 1 LICENSE", "MIT License\n", 0),
        ("x='it is 5'; printf '\\n\\nno end'", "\n\nno end", 0),
        (
            "echo \"$x\"; echo no > /dev/stderr; echo yes",
            "it is 5\nno\nyes\n",
            0,
        ),
        ("ls -A ..; ls -A ~; (exit 3)", "home\nrepo\n", 3),
        ("echo $?; IFS=0; false", "3\n", 1),
        (
            "unset IFS; echo $PATH $LC_ALL $TZ $#",
            "/usr/bin:/bin C UTC 0\n",
            0,
        ),
        ("echo ${CARGO_MANIFEST_DIR-none}", "none\n", 0),
    ]);
}

#[test]
fn jobs_in_the_background_work_as_in_a_terminal() {
    let start = Instant::now();
    check(&[
        ("sleep 0.1 & wait; echo waited", "waited\n", 0),
        ("sleep 60 & echo started", "started\n", 0),
        ("kill $! && echo stopped", "stopped\n", 0),
        ("sleep 60 &", "", 0),
        ("command -v setsid > /dev/null && setsid sleep 60 &", "", 0),
    ]);
    assert!(start.elapsed().as_secs() < 50, "it waited for a job");
}

#[test]
fn the_mark_is_new_for_each_run_and_hidden() {
    let show = || runs(REPO, &["set -x", "ps -o args= -p $$", "true"]).unwrap();
    let (one, two) = (show(), show());
    assert_eq!((one.len(), two.len()), (3, 3));
    assert!(one[1].printed.contains("demo_exit"));
    assert_ne!(one[1].printed, two[1].printed);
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
fn what_does_not_work_is_not_filled_in() {
    let stops = |command| runs(REPO, &["echo a", command, "echo c"]).unwrap().len();
    assert_eq!((stops("sleep 60 & exit"), stops("}; echo b; {")), (1, 1));
    assert!(runs(REPO, &["printf '\\376'"]).is_err(), "this is not text");
    let no_repo = runs("/", &[]).unwrap_err().to_string();
    assert!(no_repo.contains("not a git repository") || no_repo.contains("does not exist"));
}
