//! The parts of the page: one demo, one contract, one simulation, and the table of the numbers. Each takes its place in
//! the manifest and gives HTML.

use crate::html::{fill, list, mark, prose, rows, show};
use serde_json::Value;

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
    let steps = rows(&demo["steps"]);
    let count: usize = steps.iter().map(|s| rows(&s["runs"]).len()).sum();
    let steps: String = steps.iter().map(step).collect();
    let word = mark(&demo["result"]);
    let [title, link, at] = ["title", "github_url", "at"].map(|name| show(&demo[name]));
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
    let tests = list(rows(&contract["tests"]).iter().map(test));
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
    let gates = &manifest["quality_gates"];
    let row = |(name, value, gate): (&str, String, &str)| {
        let word = mark(&gates[gate]);
        format!("<tr><th>{name}</th><td>{value}</td><td>{word}</td></tr>")
    };
    let of = |name: &str, pattern: &str| fill(&manifest[name], pattern);
    let table = [
        (
            "Tests",
            of("tests", "{passed} passed, {failed} failed"),
            "tests",
        ),
        (
            "Lines covered by tests",
            of("coverage", "{covered} of {lines}"),
            "coverage_target",
        ),
        (
            "Grade of the code",
            of("grade", "{grade} ({score})"),
            "grade",
        ),
        (
            "Shell scripts",
            of(
                "scripts",
                "{files} files, {errors} errors, {warnings} warnings",
            ),
            "bashrs_lint",
        ),
        (
            "Rules (pmat comply)",
            of(
                "comply",
                "{pass} pass, {warn} warn, {fail} fail, {skip} do not apply",
            ),
            "pmat_comply",
        ),
        ("Everything is in the commit", String::new(), "hygiene"),
    ];
    let table: String = table.into_iter().map(row).collect();
    let named = rows(&manifest["comply"]["failed"]).iter();
    let named = list(named.map(|rule| fill(rule, "{id} is {state}: {reason}")));
    format!("<table>{table}</table><h3>Rules that fail or are switched off, and why</h3>{named}")
}
