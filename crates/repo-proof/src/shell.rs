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
/// is checked out in `repo`. The clone has no remote, so a push cannot reach `repo`.
///
/// Each command is one call of `sh -c` in the folder of the clone. Files stay from one command to the next; variables,
/// functions, `cd` and the exit code do not. The shell gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, an empty home and no
/// input. A command ends when the shell and all its jobs have closed the output. There is no time limit.
///
/// Err when there is no clone or no tag, when an output is not text, or when a signal stops a shell.
pub fn run(repo: &Path, at: &str, commands: &[String]) -> Result<Vec<Run>> {
    let place = tempfile::tempdir()?;
    let [clone, home] = ["repo", "home"].map(|name| place.path().join(name));
    std::fs::create_dir(&clone)?;
    std::fs::create_dir(&home)?;
    let clean = |program: &str| {
        let mut tool = Command::new(program);
        tool.env_clear().env("HOME", &home).stdin(Stdio::null());
        tool.envs([("PATH", "/usr/bin:/bin"), ("LC_ALL", "C"), ("TZ", "UTC")]);
        tool.current_dir(&clone);
        tool
    };
    let git = |args: &[&str]| {
        let out = clean("git").args(args).output()?;
        let said = String::from_utf8_lossy(&out.stderr);
        out.status.success().then_some(()).ok_or(Error::other(said))
    };
    let from = repo.canonicalize()?;
    let from = from.to_str().ok_or(Error::other("the path is not text"))?;
    git(&["clone", "-qn", from, "."])?;
    let mut version = at.to_string();
    if at != "HEAD" {
        version = format!("refs/tags/{at}");
        git(&["show-ref", "--verify", &version])?; // checkout alone also takes `L01~1`
    }
    git(&["checkout", "-q", &version])?;
    git(&["remote", "remove", "origin"])?;
    let one = |command: &String| {
        let fail = |why: String| Error::other(format!("`{command}`: {why}"));
        let (start, mut bytes) = (Instant::now(), Vec::new());
        let (mut output, input) = pipe()?;
        let mut shell = clean("sh");
        shell.args(["-c", command]);
        shell.stdout(input.try_clone()?).stderr(input);
        let mut child = shell.spawn()?;
        drop(shell); // it holds the other end of the pipe
        output.read_to_end(&mut bytes)?;
        let exit = child.wait()?.code();
        Ok(Run {
            command: command.clone(),
            printed: String::from_utf8(bytes).map_err(|e| fail(e.to_string()))?,
            exit: exit.ok_or(fail("a signal stopped the shell".into()))?,
            ms: start.elapsed().as_secs_f64() * 1000.0,
        })
    };
    commands.iter().map(one).collect()
}
