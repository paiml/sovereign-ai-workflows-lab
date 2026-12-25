//! A check of a repo besides its demos, contracts and rules: the grade of its code.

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
