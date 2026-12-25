//! What a repo says about itself, and the check of its simulations.

use crate::ask::Repo;
use crate::found::Found;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// What a repo says about itself, in `proof/proof.yaml`. It holds no result.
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

impl About {
    /// Read the text of `proof/proof.yaml`. Err names what is wrong.
    pub fn read(text: &str) -> Result<About, String> {
        let wrong = |e: serde_norway::Error| format!("proof.yaml: {e}");
        // Plain YAML first: it refuses a name that stands twice in one map, also in `cannot_pass`.
        let plain: serde_norway::Value = serde_norway::from_str(text).map_err(wrong)?;
        let about: About = serde_norway::from_value(plain).map_err(wrong)?;
        match about
            .cannot_pass
            .iter()
            .find(|(_, why)| why.trim().is_empty())
        {
            Some((check, _)) => Err(format!("proof.yaml: {check} has no reason")),
            None => Ok(about),
        }
    }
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

/// Each simulation needs a demo of this manifest that holds, its source in the repo, and its two built files in the
/// folder `sim` of the site. A repo without a simulation is red.
pub fn simulations(about: &About, demos: &Value, repo: &Repo, site: &Path, pages: &str) -> Found {
    let (mut rows, mut failed) = (vec![], vec![]);
    if about.simulations.is_empty() {
        failed.push("the repo names no simulation".to_string());
    }
    for s in &about.simulations {
        let holds = |row: &Value| row["id"] == s.demo && row["result"] == "PASS";
        let demo = demos.as_array().is_some_and(|rows| rows.iter().any(holds));
        let missing = |what: String| format!("the simulation {} {what}", s.id);
        if !demo {
            failed.push(missing(format!("has no demo {} that holds", s.demo)));
        }
        // The name as git lists it: not a pattern, a folder, a path from outside or a link to another file.
        let listed = repo.files(&[&format!(":(literal){}", s.source)]);
        let file = repo.dir.join(&s.source).symlink_metadata();
        if !(file.is_ok_and(|m| m.is_file()) && listed.is_ok_and(|l| l == [s.source.as_str()])) {
            let what = format!("names a source that is no file of the repo: {}", s.source);
            failed.push(missing(what));
        }
        for end in [".js", "_bg.wasm"] {
            let file = format!("sim/{}{end}", s.wasm);
            let built = std::fs::metadata(site.join(&file));
            if !built.is_ok_and(|m| m.is_file() && m.len() > 0) {
                failed.push(missing(format!("is not built: {file} is missing or empty")));
            }
        }
        rows.push(
            json!({"id": s.id, "title": s.title, "says": s.says, "demo": s.demo, "source": s.source,
            "wasm": s.wasm, "url": pages, "engine": "Rust to WASM, WebGL2"}),
        );
    }
    Found::from(json!(rows), failed)
}
