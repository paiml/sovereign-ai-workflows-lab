//! A file that keeps the form, and what happens when one thing in it is wrong.

use repo_proof::form::{claims, form, intro, is_mark};

const GOOD: &str = r#"# Lesson 1: A Demo

Runs at tag `L01`. To type it yourself: `git checkout L01` in a fresh clone, then the lines after each `$`.

> The licence is short to name. (`MIT`, `License`)

```console
$ head -n 1 LICENSE
MIT License
```

> A file stays. (`count=12`)

```console
$ echo count=12 > note
$ cat note
count=12
```
"#;

#[test]
fn a_good_file_is_read() {
    let demo = form(GOOD).unwrap();
    assert_eq!((demo.title, demo.at), ("Lesson 1: A Demo", "L01"));
    let says: Vec<_> = demo.steps.iter().map(|s| s.says).collect();
    assert_eq!(says[1], "A file stays. (`count=12`)");
    assert_eq!(says.len(), 2);
    assert_eq!(claims(says[0]).collect::<Vec<_>>(), ["MIT", "License"]);
    assert_eq!(demo.steps[0].commands, ["head -n 1 LICENSE"]);
    assert_eq!(demo.steps[1].commands, ["echo count=12 > note", "cat note"]);
    let here = GOOD.replacen(&intro(demo.title, "L01"), &intro(demo.title, "HEAD"), 1);
    assert!(here.contains("\n\nRuns at this commit. To type it yourself: make a fresh clone, then"));
    assert_eq!(form(&here).unwrap().at, "HEAD");
}

#[test]
fn a_file_with_one_fault_is_refused() {
    let (head, step) = ("a title, a place and steps", "one quote and one block");
    for (from, to, why) in [
        ("# Lesson", "Lesson", head),
        ("Lesson 1: A Demo", "", head),
        (
            "# Lesson 1: A Demo\n",
            "# Lesson 1: A Demo\n\nA word more.\n",
            head,
        ),
        ("tag `L01`", "tag `L02`", head),
        ("Runs at tag `L01`", "Run it at `L01`", head),
        ("`$`.", "`$`.\n\nA word more.", head),
        ("(`MIT`, `License`)", "", step),
        ("`License`", "`License", step),
        ("`License`", "` `", step),
        ("> The", "> A line more.\n> The", step),
        ("```console\n$ head", "```console\nMIT\n$ head", step),
        ("$ head -n 1 LICENSE", "$ ", step),
        ("$ cat note", "$  ", step),
        ("$ cat note", "$ # cat note", step),
        ("```console\n$ head", "```sh\n$ head", step),
        ("```\n\n> A", "```\n> A", step),
        ("```\n\n> A", "```\n\nA word more.\n\n> A", step),
        ("$ echo count=12", "~~~\n$ echo count=12", step),
        ("\ncount=12\n", "\n> count=12\n", step),
        ("\ncount=12\n```\n", "\ncount=12\n", step),
    ] {
        let bad = GOOD.replacen(from, to, 1);
        assert_ne!(bad, GOOD, "the fault {to:?} was not planted");
        let said = form(&bad).expect_err(to);
        assert!(said.contains(why), "{to:?} was refused, but for: {said}");
    }
    assert!(form(&format!("{GOOD}\n")).unwrap_err().contains(step));
    let no_steps = intro("No steps", "HEAD") + "\n";
    assert!(form(&no_steps).unwrap_err().contains(head));
    let (no_tag, two_words) = (GOOD.replace("L01", ""), GOOD.replace("L01", "L01 x"));
    for bad in [&no_tag, &two_words, GOOD.trim_end()] {
        assert!(form(bad).unwrap_err().contains(head));
    }
    assert!(form("").unwrap_err().contains(head));
}

#[test]
fn an_output_line_that_looks_like_the_form_is_a_mark() {
    for mark in ["```", "~~~", "> x", ">", "$ ls", "  $ ls", "\t```sh"] {
        assert!(is_mark(mark), "{mark:?}");
    }
    for plain in ["", "x > y", "$5", "a ``` b", "$"] {
        assert!(!is_mark(plain), "{plain:?}");
    }
}
