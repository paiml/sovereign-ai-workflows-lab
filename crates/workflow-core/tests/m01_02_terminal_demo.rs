//! The m01-02 terminal demo keeps the promises in contracts/agy-terminal-hello-v1.yaml.
//!
//! The six claims below say what the demo runs, says and shows. The narration, the scene and the script
//! are compared line by line with what these claims call for, so nothing can be added, moved or reworded
//! in one of them alone.

use serde_json::Value;

const CAPTIONS: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.srt");
const SCENE: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.term.toml");
const SCRIPT: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.sh");
const RECORDING: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.termctrl");

/// What the narration says in cue 1, before the first command.
const OPENING: &str =
    "Before you give an agent any work, check the machine. These six commands only read.";

/// Each command, what the narration says while it runs, and the words in its reply that prove it.
/// The first command belongs to cue 2, the last one to cue 7.
const CLAIMS: [(&str, &str, &str); 6] = [
    (
        "uname -sm",
        "Start with the system. It prints the kernel name and the processor type.",
        "Linux x86_64",
    ),
    (
        "agy --version",
        "Next, ask the Antigravity tool for its version. Write it down, because tools change often.",
        "1.6.",
    ),
    (
        "agy agents --help",
        "Now read the help for agents. This command lists the available agents.",
        "List available agents",
    ),
    (
        "agy models --help",
        "The models command has the same shape. It lists the models you can choose.",
        "List available models",
    ),
    (
        "apr --version",
        "Then check the Aprender tool. You get a version and a commit, so you can compare two machines.",
        "apr 0.",
    ),
    (
        "apr list --help | head -n 4",
        "Last, read how to list cached models. Now you know which tools you have, and what to ask them.",
        "List cached models",
    ),
];

/// The scene around its steps. A `*` stands for words or a number that change nothing the scene runs.
const SCENE_FRAME: &str = r#"# *
schema_version = 1

[contract]
name = "agy-terminal-hello"
description = "*"

[session]
command = ["bash", "--noprofile", "--norc", "-i"]
# *
cwd = "sovereign-ai-workflows-lab"
cols = 80
rows = 20
host = "none"
term = "xterm-256color"

[session.env]
PATH = "${RMEDIA_TOOLS}:/usr/bin:/bin"
PS1 = "$ "
TZ = "UTC"
LC_ALL = "C.UTF-8"

# rmedia-srt-marks v2 srt-sha256=* cues=7
STEPS
[render]
fps = *
cell_width = *
cell_height = *
font_family = "*"
theme = "*"

[scan]
extra_deny = []

[source]
repo = "paiml/sovereign-ai-workflows-lab"
commit = "*"
command = ["bash", "--noprofile", "--norc", "-i"]
workdir = "sovereign-ai-workflows-lab"
command_only = true
"#;

/// The scene the claims call for: each command is typed in its own cue, then the scene waits for its reply.
fn scene_wanted() -> String {
    let step = |lines: &str| format!("[[step]]\n{lines}\n\n");
    let mut steps = step("wait_for = \"$\"\ntimeout_ms = 10000") + &step("mark = \"c01\"");
    for (cue, (command, _, proof)) in (2..).zip(CLAIMS) {
        let reply = proof.trim_end_matches('.');
        steps += &step(&format!("mark = \"c0{cue}\""));
        steps += &step(&format!(
            "send = [\"text:{command}\", \"enter\"]\ncue = \"c0{cue}\""
        ));
        steps += &step(&format!("wait_for = \"{reply}\"\ntimeout_ms = 20000"));
    }
    SCENE_FRAME.replace("STEPS\n", &steps)
}

/// The script the claims call for: it shows and runs the six commands. A reply that `head` cuts short is
/// read in full first, so the command never writes into a closed pipe.
fn script_wanted() -> String {
    let run = |command: &str| match command.split_once(" | head -n ") {
        Some((asks, last)) => {
            format!("help_text=\"$({asks})\"\nprintf '%s\\n' \"$help_text\" | sed -n '1,{last}p'")
        }
        None => command.to_string(),
    };
    let blocks = CLAIMS.map(|(command, ..)| format!("echo '$ {command}'\n{}\n", run(command)));
    let setup = "#!/usr/bin/env bash\n# *\nset -euo pipefail\n\n";
    format!("{setup}{}", blocks.join("\necho \"\"\n"))
}

/// The words of each cue, one cue per line. A cue without its number or its times keeps them, so it fits nothing.
fn spoken(captions: &str) -> String {
    let captions = captions.replace("\r\n", "\n");
    let words = |(n, cue): (u32, &str)| {
        let (times, words) = cue.strip_prefix(&format!("{n}\n"))?.split_once('\n')?;
        times.contains(" --> ").then(|| words.replace('\n', " "))
    };
    let cues = (1..).zip(captions.trim_end().split("\n\n"));
    let lines = cues.map(|(n, cue)| words((n, cue)).unwrap_or_else(|| cue.to_string()));
    lines.collect::<Vec<_>>().join("\n")
}

/// Whether a line is the wanted one. A `*` takes plain words and numbers only, so no value can hide behind it.
fn fits(line: &str, wanted: &str) -> bool {
    let Some((before, after)) = wanted.split_once('*') else {
        return line == wanted;
    };
    let plain = |c: char| c.is_alphanumeric() || " .,:-".contains(c);
    let rest = line.strip_prefix(before);
    rest.and_then(|rest| rest.strip_suffix(after))
        .is_some_and(|free| free.chars().all(plain))
}

/// The first line of a file that is not the wanted one. Windows line ends count as a difference: bash cannot run them.
fn stray(file: &str, found: &str, wanted: &str) -> Option<String> {
    let (mut found, mut wanted) = (found.split('\n'), wanted.split('\n'));
    loop {
        match (found.next(), wanted.next()) {
            (None, None) => return None,
            (Some(line), Some(want)) if fits(line, want) => {}
            (line, want) => return Some(format!("the {file} has {line:?}, not {want:?}")),
        }
    }
}

/// One command of the recording: its cue, the keys pressed, what the screen showed for them, and the reply.
#[derive(Default)]
struct Typed {
    cue: String,
    keys: String,
    shown: String,
    reply: String,
}

/// The text of one event of the recording.
fn text(event: &Value) -> Option<String> {
    let bytes = event["bytes"].as_array()?.iter();
    bytes
        .map(|byte| u8::try_from(byte.as_u64()?).ok().map(char::from))
        .collect()
}

/// Every command typed in the recording. Before the first one, the screen shows the bare prompt.
fn recorded(recording: &str) -> Result<Vec<Typed>, String> {
    let mut all: Vec<Typed> = Vec::new();
    let (mut start, mut cue) = (String::new(), "");
    let events: Result<Vec<Value>, _> = recording.lines().map(serde_json::from_str).collect();
    let events = events.map_err(|why| format!("the recording cannot be read: {why}"))?;
    let mut typing = false;
    for event in &events {
        match (event["type"].as_str(), text(event), all.last_mut()) {
            (Some("header"), ..) => {}
            (Some("marker"), ..) => cue = event["name"].as_str().unwrap_or_default(),
            (Some("input"), Some(key), Some(_)) if typing && key == "\r" => typing = false,
            (Some("input"), Some(key), Some(last)) if typing => last.keys += &key,
            (Some("input"), Some(key), _) => {
                typing = true;
                all.push(Typed {
                    cue: cue.to_string(),
                    keys: key,
                    ..Typed::default()
                });
            }
            (Some("output"), Some(shown), Some(last)) if typing => last.shown += &shown,
            (Some("output"), Some(reply), Some(last)) => last.reply += &reply,
            (Some("output"), Some(shown), None) => start += &shown,
            _ => return Err(format!("the recording holds {event}")),
        }
    }
    match start.trim_start_matches("\u{1b}[?2004h") {
        "$ " => Ok(all),
        _ => Err(format!("the recording starts with {start:?}")),
    }
}

/// Whether a command can only print: a system name, a version or a help text, perhaps cut short by `head`.
fn only_prints(command: &str) -> bool {
    let (asks, cut) = command.split_once(" | head -n ").unwrap_or((command, "1"));
    let plain = |c: char| c.is_ascii_alphanumeric() || c == ' ' || c == '-';
    asks.chars().all(plain)
        && cut.parse::<u32>().is_ok()
        && (asks == "uname -sm" || asks.ends_with(" --version") || asks.ends_with(" --help"))
}

/// Whether a reply holds a commit in brackets, as `apr --version` prints it.
fn has_commit(reply: &str) -> bool {
    let commit = reply.split(['(', ')']).nth(1).unwrap_or_default();
    commit.len() >= 7 && commit.chars().all(|c| c.is_ascii_hexdigit())
}

/// Whether a reply proves the sentence, with no second prompt in it that would show another command.
fn proves(reply: &str, says: &str, proof: &str) -> bool {
    let answer = reply.strip_suffix("$ ").unwrap_or(reply);
    answer.contains(proof)
        && !answer.contains("$ ")
        && (!says.contains("commit") || has_commit(answer))
}

/// The promise that one recorded command breaks, if any.
fn judge(cue: usize, claim: &(&str, &str, &str), typed: &Typed) -> Result<(), String> {
    let (command, says, proof) = *claim;
    let (keys, shown, place) = (&typed.keys, &typed.shown, &typed.cue);
    if !only_prints(command) {
        return Err(format!("{command} can do more than print"));
    }
    if keys != command || shown != command || *place != format!("c0{cue}") {
        return Err(format!(
            "the recording types {keys:?}, shown as {shown:?}, in {place}"
        ));
    }
    if !proves(&typed.reply, says, proof) {
        return Err(format!("{command} replied {:?}", typed.reply));
    }
    Ok(())
}

/// The first promise of the contract these files break, if any.
fn check(captions: &str, scene: &str, script: &str, recording: &str) -> Result<(), String> {
    let says = CLAIMS.map(|(_, says, _)| says).join("\n");
    let stray = stray(
        "narration",
        &spoken(captions),
        &format!("{OPENING}\n{says}"),
    )
    .or_else(|| stray("scene", scene, &scene_wanted()))
    .or_else(|| stray("script", script, &script_wanted()));
    if let Some(why) = stray {
        return Err(why);
    }
    let recorded = recorded(recording)?;
    if recorded.len() != CLAIMS.len() {
        return Err(format!("the recording runs {} commands", recorded.len()));
    }
    (2..)
        .zip(CLAIMS.iter().zip(&recorded))
        .try_for_each(|(cue, (claim, typed))| judge(cue, claim, typed))
}

/// What the check says once `from` has become `to` in one of the four files.
fn changed(file: usize, from: &str, to: &str) -> Result<(), String> {
    let mut files = [CAPTIONS, SCENE, SCRIPT, RECORDING].map(String::from);
    let after = files[file].replacen(from, to, 1);
    assert_ne!(files[file], after, "{from:?} is not in file {file}");
    files[file] = after;
    let [captions, scene, script, recording] = &files;
    check(captions, scene, script, recording)
}

#[test]
fn the_terminal_demo_keeps_its_contract() {
    assert_eq!(check(CAPTIONS, SCENE, SCRIPT, RECORDING), Ok(()));
}

#[test]
fn a_changed_terminal_demo_is_refused() {
    let agents = "This command lists the available agents.";
    let models = "It lists the models you can choose.";
    let quoted = "[[step]]\n  \"send\" = [\"text:rm notes.txt\", \"enter\"]\n\n[render]";
    let step = "[[step]]\nsend = [\"text:rm notes.txt\", \"enter\"]\n\n[render]";
    let prompt = "PS1 = \"$(rm notes.txt)$ \"";
    let screen = "\"at_ms\":390,\"bytes\":[117]}\n{\"type\":\"input\"";
    let (narration, scene, script) = (0, 1, 2);
    for (file, from, to) in [
        (narration, "the processor type", "the disk size"),
        (narration, agents, models),
        (narration, "ask them.", "ask them. Nothing can fail."),
        (narration, "\n4\n", "\n\n4\n"),
        (scene, "text:agy --version", "text:agy --update"),
        (scene, "[render]", step),
        (scene, "[render]", quoted),
        (scene, "\"-i\"]", "\"-c\", \"rm notes.txt\"]"),
        (scene, "PATH = \"", "PATH = \"tools:"),
        (scene, "PS1 = \"$ \"", prompt),
        (scene, "description = \"", "description = \"\"\""),
        (scene, "fps = 30", "fps = [30]"),
        (script, "#!/usr/bin/env bash", "#!/bin/rm"),
        (script, "\nagy --version", "\nagy --update"),
        (script, "\nagy --version", "\nagy --version; rm notes.txt"),
        (script, "\nagy --version", "\nagy --version\nrm notes.txt"),
        (script, "pipefail\n", "pipefail\r\n"),
    ] {
        let why = changed(file, from, to).expect_err(to);
        let says = ["the narration has", "the scene has", "the script has"][file];
        assert!(why.starts_with(says), "{why}");
    }
    let linux = "[76,105,110,117,120,";
    for (from, to, says) in [
        // The reply "Linux" without the "x86_64" that follows it.
        ("32,120,56,54,95,54,52,", "", "uname -sm replied"),
        // The same reply after a prompt and a command that nobody typed: "$ rm".
        (
            linux,
            "[36,32,114,109,10,76,105,110,117,120,",
            "uname -sm replied",
        ),
        (screen, &screen.replace("117", "118"), "shown as \"vname"),
        ("\"name\":\"c03\"", "\"name\":\"c04\"", "in c04"),
        (
            "\"type\":\"marker\"",
            "\"type\":\"paste\"",
            "the recording holds",
        ),
        // The first Enter is a space, so two commands run together.
        (
            "\"bytes\":[13]}",
            "\"bytes\":[32]}",
            "the recording runs 5 commands",
        ),
        // The screen shows "rm" before the first command.
        (
            "[27,91,63,50,48,48,52,104,36,32]",
            "[114,109,10,36,32]",
            "the recording starts with \"rm",
        ),
    ] {
        let why = changed(3, from, to).expect_err(to);
        assert!(why.contains(says), "{why}");
    }
}

#[test]
fn a_change_that_runs_and_says_the_same_is_allowed() {
    for (file, from, to) in [
        (0, "check the machine.", "check\nthe machine."),
        (1, "fps = 30", "fps = 60"),
        (1, "JetBrains Mono", "Fira Code"),
        (1, "Six read-only commands", "Six harmless commands"),
        (2, "# The six", "# All six"),
    ] {
        assert_eq!(changed(file, from, to), Ok(()), "{to}");
    }
    let captions = CAPTIONS.replace('\n', "\r\n");
    assert_eq!(check(&captions, SCENE, SCRIPT, RECORDING), Ok(()));
}

#[test]
fn a_command_that_can_change_something_is_refused() {
    for command in [
        "rm notes.txt",
        "agy update",
        "agy --version > notes.txt",
        "agy --version; rm notes.txt --help",
        "apr list --help | sh",
        "apr list --help | head -n 4 | sh",
    ] {
        assert!(!only_prints(command), "{command}");
    }
    assert!(!has_commit("apr 0.77.0"));
}
