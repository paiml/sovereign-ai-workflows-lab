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

/// What the settings of `pmat` in this repo change: a check can be switched off, get another limit or weight, or be
/// silenced for some files. `pmat` reads the first of the two files that is there. No file changes nothing.
fn changed(repo: &Repo) -> Result<BTreeMap<String, &'static str>, String> {
    let files = [".pmat.yaml", ".pmat.yml"].map(|name| repo.dir.join(name));
    let Some(file) = files.iter().find(|file| file.exists()) else {
        return Ok(BTreeMap::new());
    };
    let text = std::fs::read_to_string(file).map_err(|e| format!("settings of pmat: {e}"))?;
    let read: Value =
        serde_norway::from_str(&text).map_err(|e| format!("settings of pmat: {e}"))?;
    let comply = &read["comply"];
    let silenced = comply["suppressions"].as_array().into_iter().flatten();
    let silenced = silenced.flat_map(|rule| rule["rules"].as_array().into_iter().flatten());
    let silenced = silenced.filter_map(|id| Some((id.as_str()?.to_uppercase(), "silenced")));
    let checks = comply["checks"].as_object().into_iter().flatten();
    let checks = checks.filter(|(_, check)| **check != json!({"enabled": true}));
    let checks = checks.map(|(id, check)| match check["enabled"] == false {
        true => (id.to_uppercase(), "switched off"),
        false => (id.to_uppercase(), "changed"),
    });
    Ok(silenced.chain(checks).collect())
}

/// Ask `pmat comply check`. A check that fails, or that the settings change, is red, but not when `named` holds a reason
/// for it. Small and capital letters in the name of a check mean the same.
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
    let mut red = changed(repo)?;
    red.extend(fails.into_iter().map(|id| (id, "failed")));
    let named = named.iter().map(|(id, why)| (id.to_uppercase(), why));
    let named: BTreeMap<String, &String> = named.collect();

    let reason = |id: &str| named.get(id).filter(|why| !why.trim().is_empty());
    let row =
        |(id, state): (&String, &&str)| json!({"id": id, "state": state, "reason": reason(id)});
    let rows: Vec<Value> = red.iter().map(row).collect();
    let new = red.iter().filter(|(id, _)| reason(id).is_none());
    let new = new.map(|(id, state)| format!("the check {id} is {state}, and no reason is given"));
    let old = named.keys().filter(|id| !red.contains_key(*id));
    let old = old.map(|id| {
        format!("a reason is given for {id}, but this check neither fails nor is changed")
    });
    let detail = json!({"version": answer["current_version"], "pass": pass, "warn": warn, "fail": fail,
        "skip": skip, "failed": rows});
    Ok(Found::from(detail, new.chain(old).collect()))
}
