//! The parts of the page: one demo, one contract, one simulation, and the table of the numbers. Each takes its place in
//! the manifest and gives HTML.

use crate::html::{fill, mark, prose, safe, show};
use serde_json::{json, Value};

/// Each entry of a list as HTML, between `tag` and its end. No list is not an empty list: it reads `not measured`.
pub(crate) fn each(value: &Value, tag: &str, part: impl Fn(&Value) -> String) -> String {
    let one = |html: String| format!("<{tag}>{html}</{tag}>");
    match value.as_array() {
        Some(entries) => entries.iter().map(|entry| one(part(entry))).collect(),
        None => one(show(&Value::Null)),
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
        let runs = each(&s["runs"], "span", run);
        format!("<p>{says}</p><pre>{runs}</pre>")
    };
    let runs = |step: &Value| step["runs"].as_array().map(Vec::len);
    let count = |steps: &Vec<Value>| steps.iter().map(runs).sum::<Option<usize>>();
    let count = show(&json!(demo["steps"].as_array().and_then(count)));
    let steps = each(&demo["steps"], "div", step);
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
    let tests = each(&contract["tests"], "li", test);
    let faults = &contract["faults"];
    let [planted, found] = ["planted", "refused"].map(|name| show(&faults[name]));
    let (word, path) = (mark(&contract["result"]), show(&contract["path"]));
    format!(
        "<details><summary>{word} {path} <small>faults planted: {planted}, found: {found}</small></summary>\
         <ul>{tests}</ul></details>"
    )
}

/// The place of a simulation. The WASM file fills it, and it reads its numbers from the manifest beside the page.
pub fn simulation(simulation: &Value) -> String {
    let [id, title, says] = ["id", "title", "says"].map(|name| show(&simulation[name]));
    let start = |wasm: &str| {
        let file = format!("./sim/{}.js", safe(wasm));
        format!("<script type=\"module\">import start from \"{file}\"; start();</script>")
    };
    let wasm = simulation["wasm"].as_str();
    let script = wasm.map_or(show(&Value::Null), start);
    format!(
        "<section><p class=\"over\">Simulation</p><h2>{title}</h2><p class=\"sub\">{says}</p>\
         <div id=\"{id}\" class=\"simulation\"></div>{script}</section>"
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
    let named = each(&manifest["comply"]["failed"], "li", rule);
    format!("<table>{table}</table><h3>Rules that fail or are switched off, and why</h3><ul>{named}</ul>")
}
