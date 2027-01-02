//! The command line of the tool. Each course repo starts it from its own small crate.

use crate::demos::play;
use std::path::Path;
use std::process::ExitCode;

/// Do what the words after the program name say, for the repo in this folder. An error is the exit code 1.
#[must_use = "without it a failed demo is green"]
pub fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match run(&words, Path::new(".")) {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Do what `words` say, for the repo in the folder `repo`.
pub fn run(words: &[&str], repo: &Path) -> Result<String, String> {
    match words {
        ["demos"] => demos(repo, false),
        ["demos", "--update"] => demos(repo, true),
        _ => Err("usage: demos [--update]".into()),
    }
}

/// Run each `.md` file of the folder `demos`, but not its `README.md`, and compare it with what its commands print.
/// With `update` each demo that holds its claim is written again. Err names each demo that does not hold.
///
/// A demo runs at the last commit or at a tag, so a change of the code that is not in a commit yet is not seen.
pub fn demos(repo: &Path, update: bool) -> Result<String, String> {
    let fail = |e: std::io::Error| format!("demos: {e}");
    let mut files = vec![];
    for entry in std::fs::read_dir(repo.join("demos")).map_err(fail)? {
        files.push(entry.map_err(fail)?.path());
    }
    files.retain(|f| f.extension().is_some_and(|e| e == "md") && !f.ends_with("README.md"));
    files.sort();
    if files.is_empty() {
        return Err("demos: there is no file, so nothing ran".into());
    }
    let mut bad = vec![];
    for file in &files {
        if let Err(why) = one(repo, file, update) {
            let name = file.file_name().unwrap_or_default();
            bad.push(format!("demos/{}: {why}", name.to_string_lossy()));
        }
    }
    let count = files.len();
    match bad.is_empty() {
        true if update => Ok(format!("{count} demos are written again")),
        true => Ok(format!("{count} demos print what is recorded")),
        false => Err(format!(
            "{} of {count} demos do not hold\n{}",
            bad.len(),
            bad.join("\n")
        )),
    }
}

fn one(repo: &Path, file: &Path, update: bool) -> Result<(), String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let demo = play(repo, &text)?;
    match update {
        true => std::fs::write(file, &demo.file).map_err(|e| e.to_string()),
        false => demo.compare(&text),
    }
}
