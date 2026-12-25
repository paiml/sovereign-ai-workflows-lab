//! The rules of `pmat comply`: how many hold, and which do not, each with the reason that the repo gives.

use crate::ask::Repo;
use crate::found::Found;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// `CB-1700: Branch Protection` has the id `CB-1700`. One of several with a number has its own name in the id too:
/// `CB-1100: Custom Score [size]` has the id `CB-1100 [SIZE]`.
fn id(check: &Value) -> Option<String> {
    let name = check["name"].as_str()?;
    let (id, rest) = name.split_once(':').unwrap_or((name, ""));
    let own = rest.find('[').map_or("", |at| &rest[at..]);
    let id = format!("{} {own}", id.trim()).trim().to_uppercase();
    (!id.is_empty()).then_some(id)
}

/// What the settings of `pmat` in this repo change. A check can be switched off, get another limit or severity, or be
/// silenced for some files, and there are limits for all checks. `pmat` reads the first of the two files that is there.
fn changed(repo: &Repo) -> Result<BTreeMap<String, String>, String> {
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
    let limits = comply["thresholds"].as_object().into_iter().flatten();
    let limits = limits.map(|(name, _)| (name.to_uppercase(), "changed"));
    let all = silenced.chain(checks).chain(limits);
    Ok(all.map(|(id, state)| (id, state.to_string())).collect())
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
    for id in fails {
        let more = red
            .get(&id)
            .map_or(String::new(), |state| format!(" and {state}"));
        if more.starts_with(" and failed") {
            return Err(format!(
                "pmat comply has two failed checks with the name {id}"
            ));
        }
        red.insert(id, format!("failed{more}"));
    }
    let named = named.iter().map(|(id, why)| (id.to_uppercase(), why));
    let named: BTreeMap<String, &String> = named.collect();

    let reason = |id: &str| named.get(id).filter(|why| !why.trim().is_empty());
    let row =
        |(id, state): (&String, &String)| json!({"id": id, "state": state, "reason": reason(id)});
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
