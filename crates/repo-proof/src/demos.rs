//! Plays a demo file: runs its commands and writes the file again with what they print today.

use crate::form::{claims, form, intro, is_mark};
use crate::shell::{run, Run};
use std::path::Path;

/// What the lesson says, and the commands that ran for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub says: String,
    pub runs: Vec<Run>,
}

/// A demo that ran. `at` is a tag or `HEAD`.
#[derive(Debug, Clone, PartialEq)]
pub struct Demo {
    pub title: String,
    pub at: String,
    pub steps: Vec<Shown>,
    /// The file, written again with what the commands print today.
    pub file: String,
}

impl Demo {
    /// Is the recorded file, letter by letter, what the run printed? Err names the first line that differs.
    pub fn compare(&self, recorded: &str) -> Result<(), String> {
        let mut new = self.file.split_inclusive('\n');
        let mut old = recorded.split_inclusive('\n');
        loop {
            match (new.next(), old.next()) {
                (None, None) => return Ok(()),
                (n, o) if n != o => return Err(format!("it prints {n:?}, recorded is {o:?}")),
                _ => {}
            }
        }
    }
}

/// Run a demo of `repo`. Err when the file does not keep the form, or when the demo does not show what it says.
/// The exit code of a command is kept in its `Run` and is not compared. A demo that needs it prints it: `cmd; echo "exit=$?"`.
pub fn play(repo: &Path, text: &str) -> Result<Demo, String> {
    let form = form(text)?;
    let all: Vec<String> = form.steps.iter().flat_map(|s| s.commands.clone()).collect();
    let runs = run(repo, form.at, &all).map_err(|e| e.to_string())?;
    let mut runs = runs.into_iter();
    let mut file = intro(form.title, form.at);
    let mut steps = vec![];
    for step in form.steps {
        let runs: Vec<Run> = runs.by_ref().take(step.commands.len()).collect();
        file += &record(step.says, &runs)?;
        let says = step.says.into();
        steps.push(Shown { says, runs });
    }
    file.push('\n');
    let (title, at) = (form.title.into(), form.at.into());
    Ok(Demo {
        title,
        at,
        steps,
        file,
    })
}

/// Write one step again with what its commands printed. Err when an output does not fit, or a claim is not shown.
fn record(says: &str, runs: &[Run]) -> Result<String, String> {
    let mut block = String::new();
    for run in runs {
        let (command, printed) = (&run.command, &run.printed);
        let whole_lines = printed.is_empty() || printed.ends_with('\n');
        if printed.lines().any(is_mark) || printed.contains("<time>") || !whole_lines {
            return Err(format!("this output does not fit in the file: {printed}"));
        }
        block += &format!("$ {command}\n{}", hide_times(printed));
    }
    match claims(says).find(|c| !shows(runs, c)) {
        Some(c) => Err(format!("the lesson says `{c}`, the demo does not show it")),
        None => Ok(format!("\n\n> {says}\n\n```console\n{block}```")),
    }
}

/// `2026-01-31T12:00:00Z` becomes `<time>`: a time is the only thing that may differ from run to run.
fn hide_times(text: &str) -> String {
    let fits = |(c, p): (u8, &u8)| c == *p || (*p == b'0' && c.is_ascii_digit());
    let is_time = |t: &str| t.bytes().zip(b"0000-00-00T00:00:00Z").all(fits);
    let (mut hidden, mut rest) = (String::new(), text);
    while let Some(c) = rest.chars().next() {
        let time = rest.get(..20).is_some_and(is_time);
        match time {
            true => hidden += "<time>",
            false => hidden.push(c),
        }
        rest = &rest[if time { 20 } else { c.len_utf8() }..];
    }
    hidden
}

/// `commits=1` goes on in `commits=12`, in `commits=1.5` and in `commits=1-2`, but not in `commits=1.`
fn goes_on(mut text: impl Iterator<Item = char>) -> bool {
    match text.next() {
        Some('.' | ',') => text.next().is_some_and(|c| c.is_ascii_digit()),
        next => next.is_some_and(|c| c.is_alphanumeric() || "_-".contains(c)),
    }
}

/// Does an output line of this step, with the times hidden, hold `claim` as whole words?
fn shows(runs: &[Run], claim: &str) -> bool {
    let whole = |line: &str, i: usize| {
        let after = line[i..].strip_prefix(claim);
        after.is_some_and(|a| !goes_on(a.chars()) && !goes_on(line[..i].chars().rev()))
    };
    let line = |l: &str| l.char_indices().any(|(i, _)| whole(l, i));
    let mut texts = runs.iter().map(|r| hide_times(&r.printed));
    texts.any(|t| t.lines().any(line))
}
