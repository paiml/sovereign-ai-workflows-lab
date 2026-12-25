//! What a demo printed, read from the proof manifest. It is the only place where a scene gets its numbers.

use serde::Deserialize;

/// A demo that ran: its steps, and where the record comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub steps: Vec<Step>,
    /// The commit that was measured, and when.
    pub from: String,
}

/// What the lesson says, and the commands that ran for it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Step {
    pub says: String,
    pub runs: Vec<Run>,
}

/// A command, what it printed, and how many milliseconds it took.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Run {
    pub run: String,
    pub printed: String,
    pub ms: f64,
}

#[derive(Deserialize)]
struct Manifest {
    commit: String,
    measured_at: String,
    demos: Vec<Demo>,
}

#[derive(Deserialize)]
struct Demo {
    id: String,
    result: String,
    #[serde(default)]
    steps: Vec<Step>,
}

/// Read the demo `id`. Err says what is not measured; a scene then shows that sentence and nothing else.
pub fn record(manifest: &str, id: &str) -> Result<Record, String> {
    let read: Manifest = serde_json::from_str(manifest).map_err(|e| format!("manifest: {e}"))?;
    let demo = read.demos.into_iter().find(|d| d.id == id);
    let demo = demo.ok_or(format!("the demo {id} is not in the manifest"))?;
    if demo.result != "PASS" || demo.steps.is_empty() {
        let count = demo.steps.len();
        return Err(format!(
            "the demo {id} is {} with {count} steps",
            demo.result
        ));
    }
    let from = format!("commit {}, {}", read.commit, read.measured_at);
    let steps = demo.steps;
    Ok(Record { steps, from })
}
