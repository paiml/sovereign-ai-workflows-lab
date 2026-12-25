//! Every demo of the repo, run and compared, as rows for the manifest.

use crate::ask::Repo;
use crate::demos::{play, Demo, Shown};
use crate::found::Found;
use crate::shell::Run;
use serde_json::{json, Value};

/// Run each `.md` file of the folder `demos` that git knows, but not its `README.md`. The text of a demo is read as the
/// commit `HEAD` has it, and `link` is the address of the files of that commit: the reader sees the demo that ran.
/// A demo that does not print what is recorded is red, with the reason, and its row holds no steps.
pub fn lessons(repo: &Repo, link: &str) -> Found {
    let files = match repo.files(&[":(glob)demos/*.md", ":!demos/README.md"]) {
        Ok(files) => files,
        Err(why) => return Found::unknown(why),
    };
    let (mut rows, mut failed) = (vec![], vec![]);
    for path in &files {
        let id = path.strip_prefix("demos/").unwrap_or(path);
        let id = id.strip_suffix(".md").unwrap_or(id);
        let link = format!("{link}/{}", in_address(path));
        let mut row =
            json!({"id": id, "kind": "terminal", "path": path, "github_url": link, "title": id});
        match run(repo, path) {
            Ok(demo) => {
                row["title"] = json!(demo.title);
                row["at"] = json!(demo.at);
                row["steps"] = demo.steps.iter().map(step).collect();
                row["result"] = json!("PASS");
            }
            Err(why) => {
                row["result"] = json!("FAIL");
                failed.push(format!("{path}: {why}"));
            }
        }
        rows.push(row);
    }
    Found::from(json!(rows), failed)
}

/// A path in an address: there `#`, `?`, `%` and a space are not parts of a name unless they are written as numbers.
fn in_address(path: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~/".contains(&b);
    let one = |b| match plain(b) {
        true => char::from(b).to_string(),
        false => format!("%{b:02X}"),
    };
    path.bytes().map(one).collect()
}

fn run(repo: &Repo, path: &str) -> Result<Demo, String> {
    let kept = repo.ask(&["git", "show", &format!("HEAD:./{path}")])?;
    if !kept.good {
        return Err(format!("git: {}", kept.last()));
    }
    let demo = play(repo.dir, &kept.out)?;
    demo.compare(&kept.out)?;
    Ok(demo)
}

fn step(step: &Shown) -> Value {
    let run = |r: &Run| json!({"run": r.command, "printed": r.printed, "exit": r.exit, "ms": r.ms});
    let runs: Vec<Value> = step.runs.iter().map(run).collect();
    json!({"says": step.says, "runs": runs})
}
