//! The commands run for real, in a fresh clone of this repo.

use repo_proof::shell::run;
use std::path::Path;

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
        "x='it is 5'; printf '\\036\\n\\n'",
        "echo \"$x\"; echo no >&2",
        "cat nothing; echo $?",
        "nosuchtool",
    ];
    let shown = [
        "MIT License\n",
        "\u{1e}\n\n",
        "it is 5\nno\n",
        "cat: nothing: No such file or directory\n1\n",
    ];
    let out = printed(&commands);
    assert_eq!(out[..4], shown);
    assert!(out[4].contains("nosuchtool") && out[4].contains("not found"));
}

#[test]
fn the_shell_is_clean() {
    let show = "echo $PATH $LC_ALL $TZ $# ${CARGO_MANIFEST_DIR-none} ${HOME##*/}";
    let input = "readlink /proc/self/fd/0 || echo /dev/null";
    let shown = ["/usr/bin:/bin C UTC 0 none repo\n", "/dev/null\n"];
    assert_eq!(printed(&[show, input]), shown);
}

#[test]
fn time_is_taken_for_each_command() {
    let commands = ["true", "sleep 0.2", "true"].map(String::from);
    let runs = run(Path::new(REPO), "HEAD", &commands).unwrap();
    let [before, pause, after] = [0, 1, 2].map(|n| runs[n].ms);
    assert!(pause >= 200.0 && before < pause && after < pause);
}

#[test]
fn a_shell_that_stops_early_gives_fewer_runs() {
    assert_eq!(printed(&["echo a", "echo b; exit", "echo c"]), ["a\n"]);
    assert_eq!(printed(&["echo a", "}; echo b; {", "echo c"]), ["a\n"]);
}

#[test]
fn without_a_clone_there_is_a_reason() {
    let why = |repo: &str, at| run(Path::new(repo), at, &[]).unwrap_err().to_string();
    assert!(why(REPO, "no-such-tag").contains("no-such-tag"));
    assert!(
        why("/", "HEAD").contains("not a git repository")
            || why("/", "HEAD").contains("does not exist")
    );
}
