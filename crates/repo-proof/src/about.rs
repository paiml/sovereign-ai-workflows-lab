//! What a repo says about itself, in `proof/proof.yaml`. It holds no result.

use serde::Deserialize;
use serde_norway::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    /// `owner/name` on GitHub.
    pub repo: String,
    pub title: String,
    pub description: String,
    /// The command that runs all tests.
    pub tests: String,
    /// The file that the coverage gate of the repo writes.
    pub coverage: String,
    /// Checks of `pmat comply` that cannot pass here, each with its reason.
    pub cannot_pass: BTreeMap<String, String>,
}

impl About {
    /// Read the text of `proof/proof.yaml`: whole, or not at all. Err names the word or the place that is wrong. What
    /// a text says is not looked at here.
    pub fn read(text: &str) -> Result<About, String> {
        let wrong = |why: String| format!("proof.yaml: {why}");
        // Plain YAML first: it refuses a name that stands twice in one map, also in `cannot_pass`.
        let plain: Value = serde_norway::from_str(text).map_err(|e| wrong(e.to_string()))?;
        shape(&plain).map_err(wrong)?;
        serde_norway::from_value(plain).map_err(|e| wrong(e.to_string()))
    }
}

/// The file is a map of texts, but `cannot_pass` is a map of its own. A serde error has no place: so the shape is
/// looked at first. A YAML tag is no part of that shape. Serde drops it, and then `!x a` and `a` are one name, and
/// the second value takes the place of the first without a word.
fn shape(file: &Value) -> Result<(), String> {
    for (word, value) in map(file, "the file")? {
        if word != "cannot_pass" {
            text(value, word)?;
            continue;
        }
        for (check, reason) in map(value, word)? {
            text(reason, &format!("{word}: {check}"))?;
        }
    }
    Ok(())
}

/// The names and values of a map.
fn map<'a>(value: &'a Value, place: &str) -> Result<Vec<(&'a str, &'a Value)>, String> {
    // `as_mapping` and `as_str` look through a tag, so the kind of the value itself is asked for.
    let Value::Mapping(map) = value else {
        return Err(format!("{place} is no map"));
    };
    let named = map.iter().map(|(name, v)| match name {
        Value::String(name) => Ok((name.as_str(), v)),
        _ => Err(format!("{place} has a name that is no text")),
    });
    named.collect()
}

fn text(value: &Value, place: &str) -> Result<(), String> {
    match value {
        Value::String(_) => Ok(()),
        _ => Err(format!("{place} is no text")),
    }
}
