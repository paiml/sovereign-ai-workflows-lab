//! The m01-02 terminal demo keeps the promises in contracts/agy-terminal-hello-v1.yaml.

use serde_json::Value;

const CAPTIONS: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.srt");
const SCENE: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.term.toml");
const SCRIPT: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.sh");
const RECORDING: &str = include_str!("../../../demos/m01-02-agy-terminal-hello.termctrl");

/// Each command, what the narration says about it, and the words in its recorded reply that prove it.
const CLAIMS: [(&str, &str, &str); 6] = [
    (
        "uname -sm",
        "It prints the kernel name and the processor type.",
        "Linux x86_64",
    ),
    (
        "agy --version",
        "ask the Antigravity tool for its version",
        "1.6.",
    ),
    (
        "agy agents --help",
        "This command lists the available agents.",
        "List available agents",
    ),
    (
        "agy models --help",
        "It lists the models you can choose.",
        "List available models",
    ),
    ("apr --version", "You get a version and a commit", "apr 0."),
    (
        "apr list --help | head -n 4",
        "read how to list cached models",
        "List cached models",
    ),
];

/// The commands the scene types. A line of another shape stays as it is, so no check can match it.
fn typed(scene: &str) -> Vec<String> {
    let text = |line: &str| {
        let rest = line.strip_prefix("send = [\"text:")?;
        Some(rest.strip_suffix("\", \"enter\"]")?.to_string())
    };
    let sends = scene.lines().filter(|line| line.starts_with("send"));
    sends
        .map(|line| text(line).unwrap_or_else(|| line.to_string()))
        .collect()
}

/// The commands the script shows, each only if the next line really runs it.
fn run(script: &str) -> Vec<String> {
    let lines: Vec<&str> = script.lines().collect();
    let shown = |pair: &[&str]| {
        let command = pair[0].strip_prefix("echo '$ ")?.strip_suffix('\'')?;
        let runs = command.split(" | ").next()?;
        pair[1].contains(runs).then(|| command.to_string())
    };
    lines.windows(2).filter_map(shown).collect()
}

/// Every command typed in the recording, with the reply that came back.
fn recorded(recording: &str) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = Vec::new();
    let mut entered = true;
    for line in recording.lines() {
        let event: Value = serde_json::from_str(line).expect("one JSON event per line");
        let bytes = event["bytes"].as_array().into_iter().flatten();
        for byte in bytes.filter_map(Value::as_u64) {
            let c = char::from(u8::try_from(byte).expect("a byte"));
            match (event["type"].as_str(), entered) {
                (Some("input"), true) => {
                    all.push((c.to_string(), String::new()));
                    entered = false;
                }
                (Some("input"), false) if c == '\r' => entered = true,
                (Some("input"), false) => all.last_mut().expect("a command").0.push(c),
                (Some("output"), true) => {
                    if let Some(last) = all.last_mut() {
                        last.1.push(c);
                    }
                }
                _ => {}
            }
        }
    }
    all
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

/// Why one claim does not hold, if it does not.
fn fault(
    (command, says, proof): &(&str, &str, &str),
    reply: &str,
    captions: &str,
) -> Option<String> {
    if !only_prints(command) {
        return Some(format!("{command} can do more than print"));
    }
    if !captions.contains(says) {
        return Some(format!("the narration does not say {says:?}"));
    }
    let proven = reply.contains(proof) && (!says.contains("commit") || has_commit(reply));
    (!proven).then(|| format!("{command} replied {reply:?}"))
}

/// The first promise of the contract these files break, if any.
fn check(captions: &str, scene: &str, script: &str, recording: &str) -> Result<(), String> {
    let commands: Vec<String> = CLAIMS.iter().map(|(c, ..)| c.to_string()).collect();
    let recorded = recorded(recording);
    let typed_live: Vec<String> = recorded.iter().map(|(c, _)| c.clone()).collect();
    for (file, found) in [
        ("scene", typed(scene)),
        ("script", run(script)),
        ("recording", typed_live),
    ] {
        if found != commands {
            return Err(format!("the {file} runs {found:?}"));
        }
    }
    let mut claims = CLAIMS.iter().zip(&recorded);
    let broken = claims.find_map(|(claim, (_, reply))| fault(claim, reply, captions));
    broken.map_or(Ok(()), Err)
}

#[test]
fn the_terminal_demo_keeps_its_contract() {
    assert_eq!(check(CAPTIONS, SCENE, SCRIPT, RECORDING), Ok(()));
}

#[test]
fn a_changed_terminal_demo_is_refused() {
    let captions = CAPTIONS.replace("the processor type", "the disk size");
    let scene = SCENE.replace("text:agy --version", "text:agy --update");
    let script = SCRIPT.replace("\nagy --version", "\nagy --update");
    // The reply "Linux" without the "x86_64" that follows it.
    let recording = RECORDING.replace("32,120,56,54,95,54,52,", "");
    for (planted, says) in [
        (check(&captions, SCENE, SCRIPT, RECORDING), "narration"),
        (check(CAPTIONS, &scene, SCRIPT, RECORDING), "the scene runs"),
        (
            check(CAPTIONS, SCENE, &script, RECORDING),
            "the script runs",
        ),
        (
            check(CAPTIONS, SCENE, SCRIPT, &recording),
            "uname -sm replied",
        ),
        (check(CAPTIONS, SCENE, SCRIPT, ""), "the recording runs []"),
    ] {
        let why = planted.expect_err("a planted fault passed");
        assert!(why.contains(says), "{why}");
    }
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
