//! What a repo says about itself, in `proof/proof.yaml`. It holds no result.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    /// `owner/name` on GitHub.
    pub repo: String,
    pub title: String,
    pub description: String,
    /// The command that runs all tests, and the file that the coverage gate of the repo writes.
    pub tests: String,
    pub coverage: String,
    /// Checks of `pmat comply` that cannot pass here, each with its reason.
    pub cannot_pass: BTreeMap<String, String>,
    pub simulations: Vec<Simulation>,
}

/// A simulation: the demo that feeds it, its source file, and the name of its WASM file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Simulation {
    pub id: String,
    pub title: String,
    pub says: String,
    pub demo: String,
    pub source: String,
    pub wasm: String,
}

impl About {
    /// Read the text of `proof/proof.yaml`. Err names what is wrong.
    pub fn read(text: &str) -> Result<About, String> {
        let wrong = |e: serde_norway::Error| format!("proof.yaml: {e}");
        // Plain YAML first: it refuses a name that stands twice in one map, also in `cannot_pass`.
        let plain: serde_norway::Value = serde_norway::from_str(text).map_err(wrong)?;
        let about: About = serde_norway::from_value(plain).map_err(wrong)?;
        match about.fault() {
            Some(fault) => Err(format!("proof.yaml: {fault}")),
            None => Ok(about),
        }
    }

    /// The first word of the file that says nothing, or that cannot be what it names.
    fn fault(&self) -> Option<String> {
        let (owner, name) = self.repo.split_once('/').unwrap_or_default();
        if !(is_name(owner) && is_name(name)) {
            return Some(format!("repo is not owner/name: {}", self.repo));
        }
        let silent = |words: &[&String]| words.iter().any(|w| w.trim().is_empty());
        if silent(&[&self.title, &self.description, &self.tests, &self.coverage]) {
            return Some("the title, the description or a command of the repo is empty".into());
        }
        if let Some((check, _)) = self.cannot_pass.iter().find(|c| silent(&[c.1])) {
            return Some(format!("{check} has no reason"));
        }
        let mut ids = BTreeSet::new();
        for s in &self.simulations {
            if silent(&[&s.id, &s.title, &s.says, &s.demo, &s.source]) || !ids.insert(&s.id) {
                return Some(format!(
                    "a simulation has an empty word or a used id: {}",
                    s.id
                ));
            }
            if !is_name(&s.wasm) {
                return Some(format!("wasm is not the name of a file: {}", s.wasm));
            }
        }
        None
    }
}

/// Letters, digits, `-`, `_` and `.`, and not a step up: such a name stays in the folder where it is put.
fn is_name(word: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-_.".contains(&b);
    !["", ".", ".."].contains(&word) && word.bytes().all(plain)
}
