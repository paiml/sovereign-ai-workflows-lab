//! Runs the commands of a demo as a learner would: one after the other, in one shell, in a fresh clone.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{BufRead, BufReader, Error, Result};
use std::os::unix::process::CommandExt;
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

/// Run `commands` in a fresh clone of `repo`, at the commit that is checked out there.
///
/// The shell knows nothing of the caller: it gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, a home folder and no input.
/// If the shell stops early, there are fewer runs than commands. Err when there is no clone. There is no time limit.
///
/// All commands write into one pipe. After each command the shell prints a mark with the exit code. The mark is a new
/// random number for each run, so no recorded output can hold it. Jobs that still run at the end are stopped.
pub fn run(repo: &Path, commands: &[String]) -> Result<Vec<Run>> {
    let place = tempfile::tempdir()?;
    let quote = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let random = || RandomState::new().build_hasher().finish();
    let mark = format!("{:016x}{:016x}", random(), random());
    let tick = format!("demo_exit=$?; printf '{mark}%s\\n' $demo_exit\n");
    let source = quote(&repo.canonicalize()?.display().to_string());
    let get = format!("git clone -qn {source} repo && cd repo && git checkout -q HEAD");
    let mut script = format!("exec 2>&1\n{get} || exit\nexport HOME=\"$PWD\"\n{tick}");
    for command in commands {
        script += &format!("(exit $demo_exit)\neval {}\n{tick}", quote(command));
    }
    let mut shell = Command::new("env");
    shell.args(["-i", "PATH=/usr/bin:/bin", "LC_ALL=C", "TZ=UTC"]);
    shell.args(["sh", "-c", &script]).current_dir(&place);
    shell.stdin(Stdio::null()).stdout(Stdio::piped());
    let mut child = shell.process_group(0).spawn()?;
    let mut pipe = BufReader::new(child.stdout.take().expect("the pipe is there"));
    let end = std::thread::spawn(move || {
        let group = format!("-{}", child.id());
        let ended = child.wait();
        let mut kill = Command::new("kill");
        kill.args(["-KILL", "--", &group]).stderr(Stdio::null());
        let _ = kill.status();
        ended
    });
    let (mut runs, mut printed, mut line, mut before) = (vec![], String::new(), vec![], None);
    while pipe.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line).into_owned();
        line.clear();
        let Some((last, exit)) = text.split_once(&mark) else {
            printed += &text;
            continue;
        };
        let (now, exit) = (Instant::now(), exit.trim().parse().map_err(Error::other)?);
        let printed = std::mem::take(&mut printed) + last;
        if let Some(start) = before.replace(now) {
            runs.push(Run {
                command: commands[runs.len()].clone(),
                printed,
                exit,
                ms: (now - start).as_secs_f64() * 1000.0,
            });
        }
    }
    end.join().expect("the waiting thread does not panic")?;
    before.map(|_| runs).ok_or(Error::other(printed))
}
