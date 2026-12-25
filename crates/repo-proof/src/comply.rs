//! The rules of `pmat comply`: how many hold, and which do not, each with the reason that the repo gives.

use crate::ask::Repo;
use crate::found::Found;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// `CB-1700: Branch Protection` has the id `CB-1700`.
fn id(check: &Value) -> Option<String> {
    let name = check["name"].as_str()?.split(':').next()?.trim();
    (!name.is_empty()).then(|| name.to_uppercase())
}

/// The checks that `.pmat.yaml` switches off. No such file switches nothing off.
fn switched_off(repo: &Repo) -> Result<Vec<String>, String> {
    let file = repo.dir.join(".pmat.yaml");
    if !file.exists() {
        return Ok(vec![]);
    }
    let text = std::fs::read_to_string(file).map_err(|e| format!(".pmat.yaml: {e}"))?;
    let read: Value = serde_norway::from_str(&text).map_err(|e| format!(".pmat.yaml: {e}"))?;
    let checks = read["comply"]["checks"].as_object().into_iter().flatten();
    let off = checks.filter(|(_, check)| check["enabled"] == false);
    Ok(off.map(|(id, _)| id.to_uppercase()).collect())
}

/// Ask `pmat comply check`. A check that fails or is switched off is red, but not when `named` holds a reason for it.
/// A reason for a check that is in order is red too.
pub fn comply(repo: &Repo, named: &BTreeMap<String, String>) -> Found {
    rules(repo, named).unwrap_or_else(Found::unknown)
}

fn rules(repo: &Repo, named: &BTreeMap<String, String>) -> Result<Found, String> {
    let answer = repo.ask_json(&["pmat", "comply", "check", "--format", "json"])?;
    let strange = || "pmat comply gave an answer that this tool does not know".to_string();
    let checks = answer["checks"].as_array().ok_or_else(strange)?;
    let count = |status: &str| checks.iter().filter(|c| c["status"] == status).count();
    let [pass, warn, fail, skip] = ["Pass", "Warn", "Fail", "Skip"].map(count);
    if pass == 0 || pass + warn + fail + skip != checks.len() {
        return Err(strange());
    }
    let fails = checks.iter().filter(|c| c["status"] == "Fail").map(id);
    let fails: Vec<String> = fails.collect::<Option<_>>().ok_or_else(strange)?;
    let off = switched_off(repo)?
        .into_iter()
        .map(|id| (id, "switched off"));
    let red: BTreeMap<String, &str> = off
        .chain(fails.into_iter().map(|id| (id, "failed")))
        .collect();

    let reason = |id: &str| named.get(id).filter(|why| !why.trim().is_empty());
    let row =
        |(id, state): (&String, &&str)| json!({"id": id, "state": state, "reason": reason(id)});
    let rows: Vec<Value> = red.iter().map(row).collect();
    let new = red.iter().filter(|(id, _)| reason(id).is_none());
    let new = new.map(|(id, state)| format!("the check {id} is {state}, and no reason is given"));
    let old = named.keys().filter(|id| !red.contains_key(*id));
    let old = old.map(|id| format!("a reason is given for {id}, but this check is in order"));
    let detail = json!({"version": answer["current_version"], "pass": pass, "warn": warn, "fail": fail,
        "skip": skip, "failed": rows});
    Ok(Found::from(detail, new.chain(old).collect()))
}
