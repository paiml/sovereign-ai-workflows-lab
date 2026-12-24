//! Runs the commands of a demo as a learner would: one after the other, in one shell, in a fresh clone.

use std::fs::{read, File};
use std::io::{BufRead, BufReader, Error, Result};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

/// One command that ran: what it printed (output and errors), its exit code, and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub command: String,
    pub printed: String,
    pub exit: i32,
    pub ms: f64,
}

/// Run `commands` in a fresh clone of `repo` at the tag `at`, or at `HEAD`, the commit that is checked out in `repo`.
///
/// The shell knows nothing of the caller: it gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, a home folder and no input.
/// If the shell stops early, there are fewer runs than commands. Err when there is no clone. There is no time limit.
///
/// Each command writes into a pipe, as in a terminal, and `cat` brings it to a file of its own in another folder.
/// The shell itself prints one line after each command: the exit code. So no output can look like another one.
pub fn run(repo: &Path, at: &str, commands: &[String]) -> Result<Vec<Run>> {
    let (place, notes) = (tempfile::tempdir()?, tempfile::tempdir()?);
    let quote = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let note = |name: &str| quote(&notes.path().join(name).display().to_string());
    let source = quote(&repo.canonicalize()?.display().to_string());
    let version = match at {
        "HEAD" => at.into(),
        tag => quote(&format!("refs/tags/{tag}")),
    };
    let pipe = note("pipe");
    let get = format!("git clone -qn {source} repo && cd repo && git checkout -q {version}");
    let mut script = format!("{get} && mkfifo {pipe} || exit\nexport HOME=\"$PWD\"\necho 0\n");
    for (n, command) in commands.iter().enumerate() {
        let (output, command) = (note(&n.to_string()), quote(command));
        script += &format!(
            "/bin/cat < {pipe} > {output} & demo_cat=$!; (exit $demo_exit)\n\
             eval {command} > {pipe} 2>&1\n\
             demo_exit=$?; wait $demo_cat; echo $demo_exit\n"
        );
    }
    let problem = notes.path().join("problem");
    let mut shell = Command::new("env");
    shell.args(["-i", "PATH=/usr/bin:/bin", "LC_ALL=C", "TZ=UTC"]);
    shell.args(["sh", "-c", &script]).current_dir(&place);
    shell.stdin(Stdio::null()).stderr(File::create(&problem)?);
    let mut child = shell.stdout(Stdio::piped()).spawn()?;
    let lines = BufReader::new(child.stdout.take().expect("the pipe is there")).lines();
    let ticks: Vec<_> = lines.map(|line| (Instant::now(), line)).collect();
    child.wait()?;
    if ticks.is_empty() {
        return Err(Error::other(String::from_utf8_lossy(&read(problem)?)));
    }
    let mut runs = vec![];
    for (n, (command, tick)) in commands.iter().zip(ticks.windows(2)).enumerate() {
        let [(start, _), (end, exit)] = tick else {
            break;
        };
        let exit = exit.as_ref().ok().and_then(|line| line.parse().ok());
        let printed = read(notes.path().join(n.to_string()))?;
        runs.push(Run {
            command: command.clone(),
            printed: String::from_utf8_lossy(&printed).into_owned(),
            exit: exit.ok_or(Error::other("the shell gave no exit code"))?,
            ms: (*end - *start).as_secs_f64() * 1000.0,
        });
    }
    Ok(runs)
}
