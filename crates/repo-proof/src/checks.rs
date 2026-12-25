//! The checks of a repo besides its demos, contracts and rules: the grade, the scripts, and a clean commit.

use crate::ask::Repo;
use crate::found::Found;
use serde_json::{json, Value};

/// `pmat tdg`: the grade of the code. A grade that does not begin with `A` is red.
pub fn grade(repo: &Repo) -> Found {
    let answer = repo.ask_json(&["pmat", "tdg", "--format", "json"]);
    let read = |answer: Value| {
        let (score, grade) = (&answer["score"]["total"], &answer["score"]["grade"]);
        let (score, grade) = (score.as_f64()?, grade.as_str()?);
        let low = (!grade.starts_with('A')).then(|| format!("the grade is {grade}"));
        let detail = json!({"grade": grade, "score": (score * 10.).round() / 10.});
        Some(Found::from(detail, low.into_iter().collect()))
    };
    let found = answer.and_then(|a| read(a).ok_or("pmat tdg gave no score".into()));
    found.unwrap_or_else(Found::unknown)
}

/// `bashrs lint` for each shell script. Errors are red; warnings are counted and shown.
pub fn scripts(repo: &Repo) -> Found {
    let lint = || -> Result<Found, String> {
        let (mut errors, mut warnings, mut failed) = (0, 0, vec![]);
        let files = repo.files(&["*.sh"])?;
        for file in &files {
            let said = repo.ask_json(&["bashrs", "lint", "--format", "json", file])?;
            let numbers = ["errors", "warnings"].map(|name| said["summary"][name].as_u64());
            let [Some(wrong), Some(warned)] = numbers else {
                return Err(format!("bashrs gave no count for {file}"));
            };
            (errors, warnings) = (errors + wrong, warnings + warned);
            failed.extend((wrong > 0).then(|| format!("{file} has {wrong} errors")));
        }
        let detail = json!({"files": files.len(), "errors": errors, "warnings": warnings});
        Ok(Found::from(detail, failed))
    };
    lint().unwrap_or_else(Found::unknown)
}

/// Is everything that is measured also in the commit? Only a `.gitignore` of the repo can hide a new file here; the
/// settings of the machine cannot.
pub fn clean(repo: &Repo) -> Found {
    let look = |words: &[&str]| match repo.ask(words) {
        Ok(answer) if answer.good => Ok(answer.out),
        Ok(answer) => Err(format!("git: {}", answer.last())),
        Err(why) => Err(why),
    };
    let changed = look(&["git", "status", "--porcelain", "--untracked-files=no"]);
    let new = [
        "git",
        "ls-files",
        "--others",
        "--exclude-per-directory=.gitignore",
    ];
    match changed.and_then(|files| Ok(files + &look(&new)?)) {
        Ok(files) => {
            let named = files.lines().map(|l| format!("not in the commit: {l}"));
            Found::from(Value::Null, named.collect())
        }
        Err(why) => Found::unknown(why),
    }
}
