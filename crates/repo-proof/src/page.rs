//! The page. It is made from the manifest alone: a value that is not there reads `not measured`.

use crate::html::{mark, show};
use crate::parts::{contract, demo, each, numbers, simulation};
use serde_json::{json, Value};

const STYLE: &str = include_str!("page.css");

/// The whole page for a manifest.
pub fn page(manifest: &Value) -> String {
    let text = |name: &str| show(&manifest[name]);
    let [title, says, repo, link, home] =
        ["title", "description", "repo", "github_url", "pages_url"].map(text);
    let [short, full, at, by] = ["commit", "commit_full", "measured_at", "measured_by"].map(text);
    let by = match by.starts_with("https://") {
        true => format!("<a href=\"{by}\">this CI run</a>"),
        false => by,
    };
    let proof = mark(&manifest["proof"]);
    let reasons = ["failed", "not_measured"].map(|name| each(&manifest[name], "li", show));
    let reasons = reasons.concat();
    let bad = match manifest["proof"] == "green" {
        true => String::new(),
        false => format!(
            "<section class=\"bad\"><h2>What is not proven</h2><ul>{reasons}</ul></section>"
        ),
    };
    let simulations = each(&manifest["simulations"], "div", simulation);
    let demos = each(&manifest["demos"], "div", demo);
    let contracts = each(&manifest["contract_results"], "div", contract);
    let numbers = numbers(manifest);
    let about = json!({"@context": "https://schema.org", "@type": ["SoftwareSourceCode", "LearningResource"],
        "name": manifest["title"], "description": manifest["description"], "codeRepository": manifest["github_url"],
        "url": manifest["pages_url"]});
    let about = about.to_string().replace('<', "\\u003c");
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}: proof</title>
<meta name="description" content="{says}">
<link rel="canonical" href="{home}">
<meta property="og:title" content="{title}: proof">
<meta property="og:url" content="{home}">
<meta name="twitter:card" content="summary">
<link rel="icon" href="data:,">
<script type="application/ld+json">{about}</script>
<style>{STYLE}</style>
</head>
<body><main>
<header><p class="over">Proof</p><h1>{title}</h1><p class="sub">{says}</p>
<p>{proof} at commit <a href="{link}/commit/{full}">{short}</a>, measured {at} by {by}.</p></header>
{bad}{simulations}
<section><p class="over">Demos</p><h2>Every command of the lessons, run again</h2>
<p class="sub">The tool runs each demo in a new copy of this repo. A demo is green when it printed the same as its recorded text, letter by letter. Only times may differ.</p>{demos}</section>
<section><p class="over">Contracts</p><h2>Promises that a test can break</h2>
<p class="sub">Each contract has tests. A test plants faults on purpose, and each fault must be found.</p>{contracts}</section>
<section><p class="over">Checks</p><h2>The numbers of this commit</h2>{numbers}</section>
<footer><p><a href="{link}">Source: {repo}</a> · <a href="repo-proof-manifest.json">All values as JSON</a> · <a href="https://paiml.com">Pragmatic AI Labs</a></p></footer>
</main></body>
</html>
"##
    )
}
