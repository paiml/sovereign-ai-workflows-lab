//! The parts of the page: one demo, one contract, one simulation, and the table of the numbers. Each takes its place in
//! the manifest and gives HTML.

use crate::html::{fill, list, mark, prose, rows, show};
use serde_json::{json, Value};

/// Each entry of a list as a point, or `not measured` when there is no list.
fn points(value: &Value, point: impl Fn(&Value) -> String) -> String {
    match value.as_array() {
        Some(entries) => list(entries.iter().map(point)),
        None => format!("<p>{}</p>", show(&Value::Null)),
    }
}

/// One lesson: what it says, what was typed, and what was printed.
pub fn demo(demo: &Value) -> String {
    let run = |r: &Value| {
        let (typed, printed) = (show(&r["run"]), show(&r["printed"]));
        format!("<span class=\"typed\">$ {typed}</span>\n{printed}")
    };
    let step = |s: &Value| {
        let says = prose(s["says"].as_str().unwrap_or("not measured"));
        let runs: String = rows(&s["runs"]).iter().map(run).collect();
        format!("<p>{says}</p><pre>{runs}</pre>")
    };
    let runs = |steps: &Vec<Value>| -> usize { steps.iter().map(|s| rows(&s["runs"]).len()).sum() };
    let count = json!(demo["steps"].as_array().map(runs));
    let steps: String = rows(&demo["steps"]).iter().map(step).collect();
    let word = mark(&demo["result"]);
    let [title, link, at] = ["title", "github_url", "at"].map(|name| show(&demo[name]));
    let count = show(&count);
    format!(
        "<details><summary>{word} {title} <small>commands: {count}, at {at}</small></summary>{steps}\
         <p><a href=\"{link}\">The file of this demo</a></p></details>"
    )
}

/// One contract: its tests, how many of them ran, and the faults that were planted and found.
pub fn contract(contract: &Value) -> String {
    let test = |t: &Value| {
        let word = mark(&t["result"]);
        let [id, ran, command] = ["id", "ran", "test"].map(|name| show(&t[name]));
        format!("{word} {id}: tests that ran: {ran}, <code>{command}</code>")
    };
    let tests = points(&contract["tests"], test);
    let faults = &contract["faults"];
    let [planted, found] = ["planted", "refused"].map(|name| show(&faults[name]));
    let (word, path) = (mark(&contract["result"]), show(&contract["path"]));
    format!(
        "<details><summary>{word} {path} <small>faults planted: {planted}, found: {found}</small></summary>\
         {tests}</details>"
    )
}

/// The place of a simulation. The WASM file fills it, and it reads its numbers from the manifest beside the page.
pub fn simulation(simulation: &Value) -> String {
    let [id, title, says, wasm] =
        ["id", "title", "says", "wasm"].map(|name| show(&simulation[name]));
    format!(
        "<section><p class=\"over\">Simulation</p><h2>{title}</h2><p class=\"sub\">{says}</p>\
         <div id=\"{id}\" class=\"simulation\"></div>\
         <script type=\"module\">import start from \"./sim/{wasm}.js\"; start();</script></section>"
    )
}

/// The table of the numbers, and the rules that do not hold with their reasons.
pub fn numbers(manifest: &Value) -> String {
    let row = |(name, place, pattern, gate): (&str, &str, &str, &str)| {
        let from = if place.is_empty() {
            manifest
        } else {
            &manifest[place]
        };
        let (value, word) = (fill(from, pattern), mark(&manifest["quality_gates"][gate]));
        format!("<tr><th>{name}</th><td>{value}</td><td>{word}</td></tr>")
    };
    let tests = "{passed} passed, {failed} failed";
    let lines = "{covered} of {lines}";
    let scripts = "{files} files, {errors} errors, {warnings} warnings";
    let rules = "{pass} pass, {warn} warn, {fail} fail, {skip} do not apply";
    let table = [
        ("Tests", "tests", tests, "tests"),
        (
            "Lines covered by tests",
            "coverage",
            lines,
            "coverage_target",
        ),
        ("Grade of the code", "grade", "{grade} ({score})", "grade"),
        ("Shell scripts", "scripts", scripts, "bashrs_lint"),
        ("Rules (pmat comply)", "comply", rules, "pmat_comply"),
        ("Everything is in the commit", "", "{commit}", "hygiene"),
    ];
    let table: String = table.into_iter().map(row).collect();
    let rule = |rule: &Value| fill(rule, "{id} is {state}: {reason}");
    let named = points(&manifest["comply"]["failed"], rule);
    format!("<table>{table}</table><h3>Rules that fail or are switched off, and why</h3>{named}")
}
