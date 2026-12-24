//! The commands run for real, in a fresh clone of this repo.

use repo_proof::shell::run;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Run `commands` in a clone of this repo. Returns what each one prints.
fn printed(commands: &[&str]) -> Vec<String> {
    let commands: Vec<String> = commands.iter().map(|c| c.to_string()).collect();
    let runs = run(Path::new(REPO), "HEAD", &commands).unwrap();
    for (run, command) in runs.iter().zip(&commands) {
        assert_eq!(run.command, *command);
        assert!(run.ms > 0.0);
    }
    runs.into_iter().map(|r| r.printed).collect()
}

#[test]
fn each_command_has_its_own_output() {
    let commands = [
        "head -n 1 LICENSE",
        "x='it is 5'; printf '\\036\\n\\n'; ls -A ..",
        "echo \"$x\"; echo no > /dev/stderr; echo yes",
        "cat nothing",
        "echo $?",
        "nosuchtool",
    ];
    let shown = [
        "MIT License\n",
        "\u{1e}\n\nrepo\n",
        "it is 5\nno\nyes\n",
        "cat: nothing: No such file or directory\n",
        "1\n",
    ];
    let out = printed(&commands);
    assert_eq!(out[..5], shown);
    assert!(out[5].contains("nosuchtool") && out[5].contains("not found"));
}

#[test]
fn the_shell_is_clean() {
    let show = "echo $PATH $LC_ALL $TZ $# ${CARGO_MANIFEST_DIR-none} ${HOME##*/}";
    assert_eq!(printed(&[show]), ["/usr/bin:/bin C UTC 0 none repo\n"]);
}

/// This test starts itself again, with an input that a command must not see.
#[test]
fn the_input_of_the_caller_stays_out() {
    if std::env::var_os("WITH_INPUT").is_some() {
        return assert_eq!(printed(&["cat"]), [""]);
    }
    let mut again = Command::new(std::env::current_exe().unwrap());
    again
        .arg("the_input_of_the_caller")
        .env("WITH_INPUT", "yes");
    let mut child = again.stdin(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"secret\n").unwrap();
    assert!(child.wait().unwrap().success());
}

#[test]
fn time_and_exit_code_are_taken_for_each_command() {
    let commands = ["true", "sleep 0.5; (exit 3)", "false"].map(String::from);
    let runs = run(Path::new(REPO), "HEAD", &commands).unwrap();
    let [before, pause, after] = [0, 1, 2].map(|n| runs[n].ms);
    assert!(pause >= 300.0 && before < pause && after < pause);
    assert_eq!([0, 1, 2].map(|n| runs[n].exit), [0, 3, 1]);
}

#[test]
fn a_shell_that_stops_early_gives_fewer_runs() {
    assert_eq!(printed(&["echo a", "echo b; exit", "echo c"]), ["a\n"]);
    assert_eq!(printed(&["echo a", "}; echo b; {", "echo c"]), ["a\n"]);
}

/// The copy has the tag `L01` and no commit at `HEAD`, so only the tag can give the files.
#[test]
fn a_tag_gives_the_files_of_that_tag() {
    let copy = tempfile::tempdir().unwrap();
    let make = "git clone -qn \"$1\" . && git tag L01 && git symbolic-ref HEAD refs/heads/none";
    let mut shell = Command::new("sh");
    shell.args(["-c", make, "sh", REPO]).current_dir(&copy);
    assert!(shell.status().unwrap().success());
    let runs = run(copy.path(), "L01", &["head -n 1 LICENSE".into()]).unwrap();
    assert_eq!(runs[0].printed, "MIT License\n");
    assert!(run(copy.path(), "HEAD", &[]).is_err());
}

#[test]
fn without_a_clone_there_is_a_reason() {
    let why = |repo: &str, at| run(Path::new(repo), at, &[]).unwrap_err().to_string();
    assert!(why(REPO, "no-such-tag").contains("no-such-tag"));
    let no_repo = why("/", "HEAD");
    assert!(no_repo.contains("not a git repository") || no_repo.contains("does not exist"));
}
