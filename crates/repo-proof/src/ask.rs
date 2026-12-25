//! Asks the tools of a repo. There is no value that a tool did not give: no answer is an error, never a zero.

use serde_json::Value;
use std::path::Path;
use std::process::Command;

/// A tool must not see these. A hook of git sets the first five, and with them git looks at the repo of the caller.
/// The last four change which files a pattern like `*.sh` names.
pub const NOT_FOR_TOOLS: [&str; 9] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_LITERAL_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// The repo that is measured, and the folders where its tools are, written like `PATH`.
#[derive(Debug, Clone, Copy)]
pub struct Repo<'a> {
    pub dir: &'a Path,
    pub path: &'a str,
}

/// What a tool printed, and whether it ended well.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    pub good: bool,
    pub out: String,
    pub err: String,
}

fn add(numbers: Vec<u64>) -> Option<u64> {
    numbers.into_iter().try_fold(0, u64::checked_add)
}

impl Answer {
    /// The last line that is not empty, from the errors when there are some: most tools give the reason there.
    pub fn last(&self) -> &str {
        let lines = self.err.lines().rev().chain(self.out.lines().rev());
        let mut lines = lines.map(str::trim).filter(|l| !l.is_empty());
        lines.next().unwrap_or("it said nothing")
    }

    /// The whole numbers that stand before `words`, as in `3 passed`. `all passed` has no number and is left out. None when
    /// one is not a whole number by itself: `0/3 passed`, `1.5 passed`.
    fn numbers(&self, words: &str) -> Option<Vec<u64>> {
        let mut numbers = vec![];
        for text in [&self.out, &self.err] {
            for (i, _) in text.match_indices(words) {
                let before = text[..i].trim_end_matches(|c: char| c.is_ascii_digit());
                if before.len() == i {
                    continue;
                }
                let alone = before.is_empty() || before.ends_with([' ', '\t', '\n', '(']);
                numbers.push(text[before.len()..i].parse().ok().filter(|_| alone)?);
            }
        }
        Some(numbers)
    }

    /// The sum of these numbers. None when there is no number, or when one cannot be read.
    pub fn sum(&self, words: &str) -> Option<u64> {
        let numbers = self.numbers(words)?;
        numbers.first()?;
        add(numbers)
    }

    /// How many tests passed, and how many failed. A tool may leave out a word when its number is 0. None when nothing
    /// counted the tests, or when a number cannot be read.
    pub fn tests(&self) -> Option<(u64, u64)> {
        let [passed, failed] = [self.numbers(" passed")?, self.numbers(" failed")?];
        passed.first().or(failed.first())?;
        Some((add(passed)?, add(failed)?))
    }
}

impl Repo<'_> {
    /// Run a tool in the repo and wait for its end. Err when it does not start.
    pub fn ask(&self, words: &[&str]) -> Result<Answer, String> {
        let mut tool = Command::new(words[0]);
        tool.args(&words[1..]).current_dir(self.dir);
        tool.env("PATH", self.path);
        for name in NOT_FOR_TOOLS {
            tool.env_remove(name);
        }
        let ended = tool.output().map_err(|e| format!("{}: {e}", words[0]))?;
        let [out, err] = [ended.stdout, ended.stderr].map(|s| String::from_utf8_lossy(&s).into());
        let good = ended.status.success();
        Ok(Answer { good, out, err })
    }

    /// Run a tool that prints a JSON object, and maybe other lines around it. The object begins with the first line that
    /// starts with `{`. The tool may end badly: some do that for a red rule.
    pub fn ask_json(&self, words: &[&str]) -> Result<Value, String> {
        let answer = self.ask(words)?;
        let out = &answer.out;
        let none = || format!("{} gave no JSON: {}", words[0], answer.last());
        let lines = out.match_indices('{').map(|(i, _)| i);
        let mut starts = lines.filter(|i| *i == 0 || out[..*i].ends_with('\n'));
        let object = &out[starts.next().ok_or_else(none)?..];
        let mut values = serde_json::Deserializer::from_str(object).into_iter();
        let first = values.next().ok_or_else(none)?;
        first.map_err(|e| format!("{}: {e}", words[0]))
    }

    /// The files that git knows and that fit one of `patterns`. Err when there is none, or when a name is not text.
    pub fn files(&self, patterns: &[&str]) -> Result<Vec<String>, String> {
        let answer = self.ask(&[&["git", "ls-files", "-z", "--"], patterns].concat())?;
        let files = answer.out.split_terminator('\0').map(String::from);
        match files.collect::<Vec<_>>() {
            _ if !answer.good => Err(format!("git: {}", answer.last())),
            _ if answer.out.contains(char::REPLACEMENT_CHARACTER) => {
                Err("git: a name is not text".into())
            }
            none if none.is_empty() => Err(format!("no file fits {}", patterns.join(" "))),
            files => Ok(files),
        }
    }
}
