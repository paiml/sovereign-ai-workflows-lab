//! Each contract of the repo: is it valid, and does each of its tests run, pass, and find the faults that it plants?

use crate::ask::{Answer, Repo};
use crate::found::Found;
use serde_json::{json, Value};

/// A test prints the first words and a name for each fault that it plants, and the second words and the same name when the
/// fault was found. It prints them to the standard output, so for `cargo test` with `--nocapture`.
const WORDS: [&str; 2] = ["fault planted: ", "fault refused: "];

/// Check every file `contracts/*.yaml` that git knows.
pub fn contracts(repo: &Repo) -> Found {
    let files = match repo.files(&["contracts/*.yaml"]) {
        Ok(files) => files,
        Err(why) => return Found::unknown(why),
    };
    let rows = files.iter().map(|path| contract(repo, path));
    let (rows, why): (Vec<Value>, Vec<Vec<String>>) = rows.unzip();
    Found::from(json!(rows), why.concat())
}

/// One contract: its row for the page, and the reasons why it is red. What was not counted is `null` in the row.
fn contract(repo: &Repo, path: &str) -> (Value, Vec<String>) {
    let mut why = vec![];
    let answer = repo.ask(&["pv", "validate", path]);
    let valid = answer.is_ok_and(|a| a.good && a.out.contains("Contract is valid"));
    if !valid {
        why.push("pv validate does not accept it".into());
    }
    let text = std::fs::read_to_string(repo.dir.join(path)).map_err(|e| e.to_string());
    let read = text.and_then(|t| serde_norway::from_str(&t).map_err(|e| e.to_string()));
    let read: Value = read.unwrap_or_else(|e| {
        why.push(e);
        Value::Null
    });
    let (mut tests, mut faults) = (vec![], [0, 0]);
    let list = read["falsification_tests"].as_array();
    for test in list.into_iter().flatten() {
        let [id, command] = ["id", "test"].map(|name| test[name].as_str().unwrap_or(""));
        let answer = repo
            .ask(&["sh", "-c", command])
            .unwrap_or_else(|err| Answer {
                err,
                ..Answer::default()
            });
        let (passed, failed) = answer.tests().unwrap_or((0, 0));
        let ran = answer.tests().and_then(|(p, f)| p.checked_add(f)); // two numbers that are too big: not counted
        let named = |words| {
            let names = answer.out.lines().filter_map(|l| l.split_once(words));
            let mut names: Vec<&str> = names.map(|(_, name)| name).collect();
            names.sort();
            names
        };
        let [put, found] = WORDS.map(named);
        let good = answer.good && passed > 0 && failed == 0 && put == found;
        if !good {
            let last = answer.last();
            why.push(format!("{id}: {passed} passed, {failed} failed, planted {put:?}, refused {found:?}: {last}"));
        }
        faults = [faults[0] + put.len(), faults[1] + found.len()];
        let result = if good { "PASS" } else { "FAIL" };
        tests.push(json!({"id": id, "test": command, "result": result, "ran": ran}));
    }
    let [planted, refused] = faults;
    if planted == 0 {
        why.push("no fault is planted".into());
    }
    let result = if why.is_empty() { "PASS" } else { "FAIL" };
    let faults = json!({"planted": planted, "refused": refused});
    let [tests, faults] = [json!(tests), faults].map(|counted| list.map(|_| counted));
    let row =
        json!({"path": path, "valid": valid, "result": result, "tests": tests, "faults": faults});
    let why = why.iter().map(|w| format!("{path}: {w}"));
    (row, why.collect())
}
