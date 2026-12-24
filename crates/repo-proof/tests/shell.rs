//! The commands run for real, in a new copy of this repo.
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

/// Run each command (what it is, what it prints, its exit code) in a copy of this repo.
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
        ("echo it > note; printf '\\n\\nno end'", "\n\nno end", 0),
        ("cat note; echo no >&2; echo a; exit 3", "it\nno\na\n", 3),
        ("ls ..; ls -A ~", "home\nrepo\n.gitconfig\n", 0),
        ("(sleep .1; echo z) &", "z\n", 0),
        ("pwd | sed -n 's,^/private,,;s,^/tmp/.*,tmp,p'", "tmp\n", 0),
    ]);
}

#[test]
fn only_files_stay_from_one_command_to_the_next() {
    check(&[
        ("x=5; cd crates; echo $x > ../note; false", "", 1),
        ("echo \"$?$x\"; cat note", "0\n5\n", 0),
        ("echo $PATH $LC_ALL $TZ $#", "/usr/bin:/bin C UTC 0\n", 0),
        ("echo $GIT_CONFIG_NOSYSTEM$CARGO_PKG_NAME", "1\n", 0),
        ("git var -l | grep -c 'IDENT=learner <learner@'", "2\n", 0),
        ("git -c user.name=me var -l | grep -c IDENT=me", "2\n", 0),
    ]);
}

#[test]
fn the_copy_has_no_tie_to_the_repo() {
    let repo = Path::new(REPO).canonicalize().unwrap();
    let names_the_repo = format!("grep -rlF '{}' ..", repo.display());
    check(&[
        (&names_the_repo, "", 1),
        ("find .git -type f -links +1", "", 0),
        ("git status --short; git remote; git branch", "* main\n", 0),
    ]);
}

/// This test starts itself again, with an input that a command must not see.
#[test]
fn the_input_of_the_caller_stays_out() {
    if std::env::var_os("WITH_INPUT").is_some() {
        return check(&[("cat", "", 0)]);
    }
    let mut again = Command::new(std::env::current_exe().unwrap());
    again.arg("the_input_of").env("WITH_INPUT", "yes");
    again.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = again.spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"secret\n").unwrap();
    let said = child.wait_with_output().unwrap().stdout;
    assert!(String::from_utf8_lossy(&said).contains("ok. 1 passed"));
}

/// The repo of this test has the tag `L01` on a commit with one file, `lesson`.
#[test]
fn a_tag_gives_the_files_of_that_tag() {
    let repo = tempfile::tempdir().unwrap();
    let make = "git clone -qn \"$1\" . && file=$(echo one | git hash-object -w --stdin) &&
        none=$(printf '100644 blob %s\tlesson' $file | git mktree) &&
        none=$(git -c user.name=a -c user.email=a commit-tree -m none $none) && git tag -f L01 $none";
    let mut shell = Command::new("sh");
    shell.args(["-c", make, "sh", REPO]).current_dir(&repo);
    shell.env_clear().env("PATH", "/usr/bin:/bin"); // a `GIT_DIR` of the caller would move a real tag
    assert!(shell.status().unwrap().success());
    let runs = |at| runs(repo.path(), at, &["ls -A"]);
    assert_eq!(runs("L01").unwrap()[0].printed, ".git\nlesson\n");
    assert!(runs("HEAD").unwrap()[0].printed.contains("LICENSE\n"));
    for no_tag in ["main", "L01^0"] {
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
    assert!(why("/", "true").contains("'/.git' does not appear"));
}
