//! The commands run for real, in a fresh clone of this repo.

use repo_proof::shell::run;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Run `commands` in a clone of this repo. Returns what each one prints.
fn printed(commands: &[&str]) -> Vec<String> {
    let commands: Vec<String> = commands.iter().map(|c| c.to_string()).collect();
    let runs = run(Path::new(REPO), &commands).unwrap();
    for (run, command) in runs.iter().zip(&commands) {
        assert_eq!(run.command, *command);
        assert!(run.ms > 0.0);
    }
    runs.into_iter().map(|r| r.printed).collect()
}

#[test]
fn each_command_has_its_own_output() {
    let steps = [
        ("head -n 1 LICENSE", "MIT License\n"),
        ("x='it is 5'; printf '\\n\\nno line end'", "\n\nno line end"),
        (
            "echo \"$x\"; echo no > /dev/stderr; ls -A ..",
            "it is 5\nno\nrepo\n",
        ),
        ("cat nothing", "cat: nothing: No such file or directory\n"),
        ("echo $?", "1\n"),
    ];
    assert_eq!(printed(&steps.map(|s| s.0)), steps.map(|s| s.1));
    let out = printed(&["nosuchtool"]).concat();
    assert!(out.contains("nosuchtool") && out.contains("not found"));
}

#[test]
fn jobs_in_the_background_work_as_in_a_terminal() {
    let start = Instant::now();
    let commands = [
        "sleep 0.1 & wait; echo waited",
        "sleep 60 & echo started",
        "kill $! && echo stopped",
        "sleep 60 &",
    ];
    assert_eq!(
        printed(&commands),
        ["waited\n", "started\n", "stopped\n", ""]
    );
    assert_eq!(printed(&["sleep 60 & exit"]), [""; 0]);
    assert!(start.elapsed().as_secs() < 50, "a job was not stopped");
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
    let mut child = again
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"secret\n").unwrap();
    let said = child.wait_with_output().unwrap().stdout;
    let said = String::from_utf8_lossy(&said);
    assert!(said.contains("ok. 1 passed"), "{said}");
}

#[test]
fn time_and_exit_code_are_taken_for_each_command() {
    let commands = ["true", "sleep 0.5; (exit 3)", "false"].map(String::from);
    let runs = run(Path::new(REPO), &commands).unwrap();
    let [before, pause, after] = [0, 1, 2].map(|n| runs[n].ms);
    assert!(pause >= 300.0 && before < pause && after < pause);
    assert_eq!([0, 1, 2].map(|n| runs[n].exit), [0, 3, 1]);
}

#[test]
fn a_shell_that_stops_early_gives_fewer_runs() {
    assert_eq!(printed(&["echo a", "echo b; exit", "echo c"]), ["a\n"]);
    assert_eq!(printed(&["echo a", "}; echo b; {", "echo c"]), ["a\n"]);
}

#[test]
fn without_a_clone_there_is_a_reason() {
    let no_repo = run(Path::new("/"), &[]).unwrap_err().to_string();
    assert!(no_repo.contains("not a git repository") || no_repo.contains("does not exist"));
}
