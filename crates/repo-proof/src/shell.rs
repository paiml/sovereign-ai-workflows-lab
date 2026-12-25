//! Runs the commands of a demo in a new copy of a repo.

use std::io::{pipe, Error, Read, Result};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

/// One command that ran: what it printed (output and errors in one text), and its exit code.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub command: String,
    pub printed: String,
    pub exit: i32,
    pub ms: f64,
}

/// Run `commands` one after the other in a new copy of `repo`, at the lesson tag `at`, or at `HEAD`.
///
/// The copy holds all tags and one branch, `main`: the commit that is checked out in `repo`. It shares no file with
/// `repo` and does not know where `repo` is. This is not a sandbox: a command has the rights of the caller.
///
/// Each command is one call of `sh -c` in the folder of the copy. Files stay from one command to the next; variables,
/// functions, `cd` and the exit code do not. The shell gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, no input, and a
/// home with one file: the git name `learner`. A command ends when the shell and all its jobs have closed the output.
///
/// Err when there is no repo or no tag, when an output is not text, or when a signal stops a shell.
pub fn run(repo: &Path, at: &str, commands: &[String]) -> Result<Vec<Run>> {
    let place = tempfile::tempdir_in("/tmp")?; // TMPDIR can lie in the home of the caller
    let [copy, home] = ["repo", "home"].map(|name| place.path().join(name));
    std::fs::create_dir(&copy)?;
    std::fs::create_dir(&home)?;
    let name = "[user]\n\tname = learner\n\temail = learner@example.com\n";
    std::fs::write(home.join(".gitconfig"), name)?; // else git takes the names of user and host
    let clean = |program: &str| {
        let mut tool = Command::new(program);
        tool.env_clear().env("HOME", &home).stdin(Stdio::null());
        tool.envs([("PATH", "/usr/bin:/bin"), ("LC_ALL", "C"), ("TZ", "UTC")]);
        tool.env("GIT_CONFIG_NOSYSTEM", "1").current_dir(&copy);
        tool
    };
    let git = |args: &str, more: &[&str]| {
        let mut git = clean("git");
        git.args(["-c", "core.logAllRefUpdates=false"]); // the log would name `repo`
        let out = git.args(args.split(' ')).args(more).output()?;
        let said = String::from_utf8_lossy(&out.stderr);
        out.status.success().then_some(()).ok_or(Error::other(said))
    };
    let from = repo.canonicalize()?.join(".git"); // for the folder alone git would also try `<folder>.git`
    let from = from.to_str().ok_or(Error::other("the path is not text"))?;
    let refs = ["HEAD:refs/heads/main", "refs/tags/*:refs/tags/*"];
    git("init -q -b main", &[])?;
    let fetch = "fetch -q --no-write-fetch-head --update-head-ok --update-shallow";
    git(fetch, &[from, refs[0], refs[1]])?;
    let mut version = "main".to_string();
    if at != "HEAD" {
        version = format!("refs/tags/{at}");
        git("show-ref --verify", &[&version])?; // checkout alone also takes `L01~1`
    }
    git("checkout -q", &[&version])?;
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
