//! Runs the commands of a demo as a learner would: one after the other, in one shell, in a fresh clone.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{BufRead, BufReader, Error, Result, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// One command that ran: what it printed (output and errors), and its exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub command: String,
    pub printed: String,
    pub exit: i32,
}

/// Run `commands` in a fresh clone of `repo`, at the commit that is checked out there.
///
/// The shell gets a fixed `PATH`, `LC_ALL=C`, `TZ=UTC`, an empty home and no input. Err when there is no clone, or when
/// an output is not text. There is no time limit.
///
/// All commands write into one pipe. After each command the shell prints a mark and the exit code, and at the end this
/// tool writes a last mark itself, so it never waits for a job in the background. The mark is new for each run, and the
/// shell knows it only as octal numbers, so `ps` or `set -x` do not show it. Jobs of the shell are stopped at the end,
/// but not a job that left its process group (`setsid`). If the shell stops early, there are fewer runs than commands.
/// After `set -e` it stops at each exit code that is not 0, also after `false && true`.
pub fn run(repo: &Path, commands: &[String]) -> Result<Vec<Run>> {
    let place = tempfile::tempdir()?;
    let [clone, home] = ["repo", "home"].map(|name| place.path().join(name));
    std::fs::create_dir(&home)?;
    let clean = |program: &str| {
        let mut tool = Command::new(program);
        tool.env_clear().env("HOME", &home).stdin(Stdio::null());
        tool.envs([("PATH", "/usr/bin:/bin"), ("LC_ALL", "C"), ("TZ", "UTC")]);
        tool
    };
    let from = repo.canonicalize()?;
    let got = clean("git")
        .args(["clone", "-q"])
        .args([&from, &clone])
        .output()?;
    if !got.status.success() {
        return Err(Error::other(String::from_utf8_lossy(&got.stderr)));
    }
    let random = || RandomState::new().build_hasher().finish();
    let mark = format!("{:016x}{:016x}", random(), random());
    let octal: String = mark.bytes().map(|b| format!("\\{b:03o}")).collect();
    let tick = format!("{{ demo_exit=$?; printf '{octal}%s\\n' \"$demo_exit\"; }} 2> /dev/null\n");
    let mut script = "demo_exit=0\n".to_string();
    for command in commands {
        let line = command.replace('\'', r"'\''");
        script += &format!("(exit \"$demo_exit\") 2> /dev/null\neval '{line}'\n{tick}");
    }
    let (pipe, mut own) = std::io::pipe()?;
    let mut shell = clean("sh");
    shell.args(["-c", &script]).current_dir(&clone);
    shell.stdout(own.try_clone()?).stderr(own.try_clone()?);
    let mut child = shell.process_group(0).spawn()?;
    let end = format!("{mark}end\n");
    std::thread::spawn(move || {
        let _ = child.wait();
        let mut kill = Command::new("kill");
        kill.args(["-KILL", "--", &format!("-{}", child.id())]);
        let _ = kill.stderr(Stdio::null()).status();
        own.write_all(end.as_bytes())
    });
    let (mut pipe, mut line) = (BufReader::new(pipe), vec![]);
    let (mut runs, mut printed) = (vec![], String::new());
    while pipe.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8(std::mem::take(&mut line)).map_err(Error::other)?;
        let Some((last, exit)) = text.split_once(&mark) else {
            printed += &text;
            continue;
        };
        if exit == "end\n" {
            return Ok(runs);
        }
        runs.push(Run {
            command: commands[runs.len()].clone(),
            printed: std::mem::take(&mut printed) + last,
            exit: exit.trim().parse().map_err(Error::other)?,
        });
    }
    Err(Error::other("the pipe ended before the shell"))
}
