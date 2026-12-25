//! A demo of this repo, and what happens when one thing in its file is wrong.
#![cfg(unix)]

use repo_proof::demos::play;
use std::path::Path;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const GOOD: &str = r#"# A demo of this repo

Runs at this commit. To type it yourself: make a fresh clone, then the lines after each `$`.

> The licence is short to name. (`MIT`)

```console
$ head -n 1 LICENSE
MIT License
```

> A file stays, and the clock is hidden. (`count=12`, `12`, `a a`)

```console
$ echo count=12 > note
$ cat note
count=12
$ echo "at=2026-01-31T12:00:00Z xa a a. b"
at=<time> xa a a. b
```
"#;

/// Run the demo and compare it with its own text.
fn check(text: &str) -> Result<(), String> {
    play(Path::new(REPO), text)?.compare(text)
}

#[test]
fn a_demo_keeps_what_it_says_and_what_it_prints() {
    assert_eq!(check(GOOD), Ok(()));
    let demo = play(Path::new(REPO), GOOD).unwrap();
    for other in ["", &GOOD[..GOOD.len() - 1], &format!("{GOOD}x")] {
        assert!(demo.compare(other).is_err());
    }
    assert_eq!(
        (&demo.title[..], &demo.at[..]),
        ("A demo of this repo", "HEAD")
    );
    assert!(demo.steps.iter().map(|s| s.runs.len()).eq([1, 3]));
    assert_eq!(demo.steps[0].says, "The licence is short to name. (`MIT`)");
    let runs = &demo.steps[1].runs;
    assert_eq!(runs[1].command, "cat note");
    assert_eq!(runs[2].printed, "at=2026-01-31T12:00:00Z xa a a. b\n");
}

#[test]
fn a_changed_demo_is_refused() {
    let fit = "does not fit";
    for (from, to, why) in [
        ("\nMIT License\n", "\nGPL License\n", "GPL License"),
        ("\nMIT License\n", "\n", "MIT License"),
        (
            "\nMIT License\n",
            "\nMIT License\r\n",
            r#"recorded is Some("MIT License\r\n")"#,
        ),
        ("at=<time>", "at=2026-01-31T12:00:00Z", "<time>"),
        ("T12:00:00Z xa", "T12:00 xa", "T12:00 xa"),
        ("`MIT`", "`MI`", "says `MI`"),
        ("`MIT`", "`IT`", "says `IT`"),
        ("`MIT`", "`LICENSE`", "says `LICENSE`"),
        ("`a a`", "`later`", "says `later`"),
        ("`a a`", "`00`", "says `00`"),
        ("`a a`", "`License`", "says `License`"),
        ("count=12 >", "count=12.5 >", "says `count=12`"),
        ("count=12 >", "count=12-5 >", "says `count=12`"),
        ("(`MIT`)", "", "one quote and one block"),
        ("$ head", "$ printf x; true", fit),
        ("$ head", "$ echo '> x'; true", fit),
        ("$ head", "$ echo '```'; true", fit),
        ("$ head", "$ echo '<time>'; true", fit),
    ] {
        let bad = GOOD.replacen(from, to, 1);
        assert_ne!(bad, GOOD, "the fault {to:?} was not planted");
        let said = check(&bad).expect_err(to);
        assert!(said.contains(why), "{to:?} was refused, but for: {said}");
    }
    let tag = GOOD.replacen("this commit", "tag `no-tag`", 1);
    let tag = tag.replacen("make a", "`git checkout no-tag` in a", 1);
    assert!(check(&tag).unwrap_err().contains("no-tag"));
}
