//! Asks the tools of a repo. There is no value that a tool did not give: no answer is an error, never a zero.

use serde_json::Value;
use std::path::Path;
use std::process::Command;

/// A hook of git sets these. A tool must not see them, or git looks at the repo of the caller.
pub const NOT_FOR_TOOLS: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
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

impl Answer {
    /// The last line that is not empty, from the errors when there are some: most tools give the reason there.
    pub fn last(&self) -> &str {
        let lines = self.err.lines().rev().chain(self.out.lines().rev());
        let mut lines = lines.map(str::trim).filter(|l| !l.is_empty());
        lines.next().unwrap_or("it said nothing")
    }

    /// Add up the whole numbers that stand before `words`, as in `3 passed`. None when there is none, or when something
    /// else stands there once: `all passed`, `1.5 passed`.
    pub fn sum(&self, words: &str) -> Option<u64> {
        let mut sum = None;
        for text in [&self.out, &self.err] {
            for (i, _) in text.match_indices(words) {
                let digits = |c: char| c.is_ascii_digit();
                let before = text[..i].trim_end_matches(digits);
                let glued = |c: char| c.is_alphanumeric() || "_-.,".contains(c);
                let number = text[before.len()..i].parse::<u64>().ok();
                let number = number.filter(|_| !before.ends_with(glued))?;
                sum = Some(sum.unwrap_or(0u64).checked_add(number)?);
            }
        }
        sum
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
        let out = self.ask(words)?.out;
        let none = || format!("{} gave no JSON", words[0]);
        let lines = out.match_indices('{').map(|(i, _)| i);
        let mut starts = lines.filter(|i| *i == 0 || out[..*i].ends_with('\n'));
        let object = &out[starts.next().ok_or_else(none)?..];
        let mut values = serde_json::Deserializer::from_str(object).into_iter();
        let first = values.next().ok_or_else(none)?;
        first.map_err(|e| format!("{}: {e}", words[0]))
    }
}
