//! What a repo says about itself, in `proof/proof.yaml`. It holds no result.

use serde::Deserialize;
use serde_norway::Value;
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
        let wrong = |why: String| format!("proof.yaml: {why}");
        // Plain YAML first: it refuses a name that stands twice in one map, also in `cannot_pass`.
        let plain: Value = serde_norway::from_str(text).map_err(|e| wrong(e.to_string()))?;
        if let Some(place) = not_text(&plain, String::new()) {
            return Err(wrong(format!("no text, list or map at {place:?}")));
        }
        let about: About = serde_norway::from_value(plain).map_err(|e| wrong(e.to_string()))?;
        match about.fault() {
            Some(fault) => Err(wrong(fault)),
            None => Ok(about),
        }
    }

    /// The first word of the file that says nothing, or that cannot be what it names.
    fn fault(&self) -> Option<String> {
        let (owner, name) = self.repo.split_once('/').unwrap_or_default();
        if !(is_name(owner) && is_name(name)) {
            return Some(format!("repo is not owner/name: {}", self.repo));
        }
        let own = [
            ("title", &self.title),
            ("description", &self.description),
            ("tests", &self.tests),
            ("coverage", &self.coverage),
        ];
        if let Some(field) = first_empty(&own) {
            return Some(format!("{field} is empty"));
        }
        let silent = |c: &(&String, &String)| first_empty(&[("", c.0), ("", c.1)]).is_some();
        if let Some((check, _)) = self.cannot_pass.iter().find(silent) {
            return Some(format!("no name or no reason in cannot_pass: {check:?}"));
        }
        let mut ids = BTreeSet::new();
        let mut all = (1..).zip(&self.simulations);
        all.find_map(|(number, s)| s.fault(number, &mut ids))
    }
}

impl Simulation {
    /// As `About::fault`, for one simulation. `ids` holds the ids of those before it.
    fn fault<'a>(&'a self, number: u32, ids: &mut BTreeSet<&'a str>) -> Option<String> {
        let its = [
            ("id", &self.id),
            ("title", &self.title),
            ("says", &self.says),
            ("demo", &self.demo),
            ("source", &self.source),
        ];
        if let Some(field) = first_empty(&its) {
            return Some(format!("simulation {number}: {field} is empty"));
        }
        if !ids.insert(&self.id) {
            return Some(format!("two simulations have the id {}", self.id));
        }
        (!is_name(&self.wasm)).then(|| format!("wasm is not the name of a file: {:?}", self.wasm))
    }
}

/// The name of the first of these words that says nothing.
fn first_empty<'a>(words: &[(&'a str, &String)]) -> Option<&'a str> {
    let empty = words.iter().find(|w| w.1.trim().is_empty());
    empty.map(|w| w.0)
}

/// The place of the first value that is not a text, a list or a map: nothing after a colon, a number, `true`.
fn not_text(value: &Value, place: String) -> Option<String> {
    let below = |name: &str| format!("{place}/{name}");
    match value {
        Value::String(_) => None,
        Value::Mapping(map) => map
            .iter()
            .find_map(|(key, v)| not_text(v, below(key.as_str().unwrap_or("?")))),
        Value::Sequence(list) => (1..)
            .zip(list)
            .find_map(|(n, v): (u32, _)| not_text(v, below(&n.to_string()))),
        _ => Some(place),
    }
}

/// Letters, digits, `-`, `_` and `.`, and not a step up: such a name stays in the folder where it is put.
fn is_name(word: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-_.".contains(&b);
    !["", ".", ".."].contains(&word) && word.bytes().all(plain)
}
