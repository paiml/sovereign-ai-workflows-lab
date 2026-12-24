//! Runs the commands of a demo in a fresh clone.

use std::io::{pipe, Error, Read, Result};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

/// One command that ran: what it printed (output and errors in one text), its exit code, and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub command: String,
    pub printed: String,
    pub exit: i32,
    pub ms: f64,
}

/// Run `commands` one after the other in a fresh clone of `repo`, at the lesson tag `at`, or at `HEAD`, the commit that
/// is checked out in `repo`.
///
/// Each command is one call of `sh -c` in the folder of the clone. Files stay from one command to the next; variables,
/// functions, `cd` and the exit code do not. The shell gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, an empty home and no
/// input. A command ends when the shell and all its jobs have closed the output. There is no time limit.
///
/// Err when there is no clone or no tag, when an output is not text, or when a signal stops a shell.
pub fn run(repo: &Path, at: &str, commands: &[String]) -> Result<Vec<Run>> {
    let place = tempfile::tempdir()?;
    let [clone, home] = ["repo", "home"].map(|name| place.path().join(name));
    std::fs::create_dir(&home)?;
    let clean = |program: &str| {
        let mut tool = Command::new(program);
        tool.env_clear().env("HOME", &home).stdin(Stdio::null());
        tool.envs([("PATH", "/usr/bin:/bin"), ("LC_ALL", "C"), ("TZ", "UTC")]);
        tool
    };
    let git = |command: &mut Command| {
        let out = command.output()?;
        let said = String::from_utf8_lossy(&out.stderr);
        out.status.success().then_some(()).ok_or(Error::other(said))
    };
    let version = match at {
        "HEAD" => at.into(),
        tag => format!("refs/tags/{tag}"),
    };
    let from = repo.canonicalize()?;
    git(clean("git").args(["clone", "-qn"]).args([&from, &clone]))?;
    git(clean("git")
        .args(["checkout", "-q", &version])
        .current_dir(&clone))?;
    let one = |command: &String| {
        let (start, mut printed) = (Instant::now(), String::new());
        let (mut output, input) = pipe()?;
        let mut shell = clean("sh");
        shell.args(["-c", command]).current_dir(&clone);
        shell.stdout(input.try_clone()?).stderr(input);
        let mut child = shell.spawn()?;
        drop(shell); // it holds the other end of the pipe
        output.read_to_string(&mut printed)?;
        let exit = child.wait()?.code();
        Ok(Run {
            command: command.clone(),
            printed,
            exit: exit.ok_or(Error::other("a signal stopped the shell"))?,
            ms: start.elapsed().as_secs_f64() * 1000.0,
        })
    };
    commands.iter().map(one).collect()
}
