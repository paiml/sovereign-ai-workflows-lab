//! Asks the tools of a repo. There is no value that a tool did not give: no answer is an error, never a zero.

use serde_json::Value;
use std::path::Path;
use std::process::Command;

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

    /// Add up the numbers that stand before `words`, as in `3 passed`. None when no number stands there.
    pub fn sum(&self, words: &str) -> Option<u64> {
        let mut sum = None;
        for text in [&self.out, &self.err] {
            for (i, _) in text.match_indices(words) {
                let digits = text[..i].rsplit(|c: char| !c.is_ascii_digit()).next()?;
                sum = Some(sum.unwrap_or(0) + digits.parse::<u64>().ok()?);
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
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            tool.env_remove(name); // a hook of git sets them, and then git looks at another repo
        }
        let ended = tool.output().map_err(|e| format!("{}: {e}", words[0]))?;
        let [out, err] = [ended.stdout, ended.stderr].map(|s| String::from_utf8_lossy(&s).into());
        let good = ended.status.success();
        Ok(Answer { good, out, err })
    }

    /// Run a tool that prints JSON, and maybe a few words before it. It may end badly: some tools do that for a red rule.
    pub fn ask_json(&self, words: &[&str]) -> Result<Value, String> {
        let out = self.ask(words)?.out;
        let none = || format!("{} gave no JSON", words[0]);
        let start = out.find("{\n").ok_or_else(none)?;
        let mut values = serde_json::Deserializer::from_str(&out[start..]).into_iter();
        let first = values.next().ok_or_else(none)?;
        first.map_err(|e| format!("{}: {e}", words[0]))
    }

    /// The files that git knows and that fit one of `patterns`. Err when there is none.
    pub fn files(&self, patterns: &[&str]) -> Result<Vec<String>, String> {
        let answer = self.ask(&[&["git", "ls-files", "-z", "--"], patterns].concat())?;
        let files = answer.out.split_terminator('\0').map(String::from);
        match files.collect::<Vec<_>>() {
            _ if !answer.good => Err(format!("git: {}", answer.last())),
            none if none.is_empty() => Err(format!("no file fits {}", patterns.join(" "))),
            files => Ok(files),
        }
    }
}
