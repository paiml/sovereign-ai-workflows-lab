//! Two checks of a repo besides its demos, contracts and rules: the grade and the scripts.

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

/// `bashrs lint` for each `.sh` file that git knows. Errors are red; warnings are counted and shown. A `.bashrsignore`
/// of the repo does not take a file out.
pub fn scripts(repo: &Repo) -> Found {
    let lint = || -> Result<Found, String> {
        let (mut errors, mut warnings, mut failed) = (0, 0, vec![]);
        let files = repo.files(&["*.sh"])?;
        for file in &files {
            let words = ["bashrs", "lint", "--format", "json", "--no-ignore", file];
            let said = repo.ask_json(&words)?;
            let numbers = ["errors", "warnings"].map(|name| said["summary"][name].as_u64());
            let [Some(wrong), Some(warned)] = numbers else {
                return Err(format!("bashrs gave no count for {file}"));
            };
            (errors, warnings) = (errors + wrong, warnings + warned);
            failed.extend((wrong > 0).then(|| format!("{file} has errors: {wrong}")));
        }
        let detail = json!({"files": files.len(), "errors": errors, "warnings": warnings});
        Ok(Found::from(detail, failed))
    };
    lint().unwrap_or_else(Found::unknown)
}
