//! Runs the commands of a demo in a fresh clone, and records what each one prints.

use std::fs::{read, File};
use std::io::{BufRead, BufReader, Error, Result};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

/// One command, what it printed, and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub command: String,
    pub printed: String,
    pub ms: f64,
}

/// Run `commands` in one plain shell, in a fresh clone of `repo` at `at` (a tag, or `HEAD`).
/// The list is shorter than `commands` when the shell stops early. Err when there is no clone.
///
/// Each command writes into a file of its own, so no output can pass for another one. The shell itself
/// prints one empty line after each command; those lines only serve to take the time.
pub fn run(repo: &Path, at: &str, commands: &[String]) -> Result<Vec<Run>> {
    let dir = tempfile::tempdir()?;
    let quote = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let path = |p: &Path| quote(&p.display().to_string());
    let output = |n: usize| dir.path().join(format!("{n}.out"));
    let place = quote(&if at == "HEAD" {
        at.into()
    } else {
        format!("refs/tags/{at}")
    });
    let source = path(&repo.canonicalize()?);
    let get = format!("git clone -qn {source} repo && cd repo && git checkout -q {place}");
    let mut script = format!("{get} || exit\nexport HOME=\"$PWD\"\necho\n");
    for (n, command) in commands.iter().enumerate() {
        script += &format!(
            "eval {} > {} 2>&1\necho\n",
            quote(command),
            path(&output(n))
        );
    }
    let problem = dir.path().join("problem");
    let mut shell = Command::new("env");
    shell.args(["-i", "PATH=/usr/bin:/bin", "LC_ALL=C", "TZ=UTC"]);
    shell.args(["sh", "-c", &script]).current_dir(&dir);
    shell.stdin(Stdio::null()).stderr(File::create(&problem)?);
    let mut child = shell.stdout(Stdio::piped()).spawn()?;
    let lines = BufReader::new(child.stdout.take().expect("the pipe is there")).lines();
    let ticks: Vec<Instant> = lines.map(|_| Instant::now()).collect();
    child.wait()?;
    if ticks.is_empty() {
        return Err(Error::other(String::from_utf8_lossy(&read(problem)?)));
    }
    let mut runs = vec![];
    for (n, (command, time)) in commands.iter().zip(ticks.windows(2)).enumerate() {
        let printed = String::from_utf8_lossy(&read(output(n))?).into_owned();
        let ms = (time[1] - time[0]).as_secs_f64() * 1000.0;
        runs.push(Run {
            command: command.clone(),
            printed,
            ms,
        });
    }
    Ok(runs)
}
