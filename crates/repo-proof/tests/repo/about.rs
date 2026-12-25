//! The file a repo writes about itself is read whole, or not at all.

use repo_proof::about::About;

const ABOUT: &str = "repo: paiml/x\ntitle: A Course\ndescription: Says it.\ntests: cargo test\ncoverage: cov.json\n\
    cannot_pass:\n  CB-1: It needs a login.\n";

#[test]
fn each_word_is_there_once_and_has_its_shape() {
    let about = About::read(ABOUT).unwrap();
    assert_eq!(about.cannot_pass["CB-1"], "It needs a login.");
    let own = [&about.repo, &about.title, &about.description];
    assert_eq!(own, ["paiml/x", "A Course", "Says it."]);
    assert_eq!([about.tests, about.coverage], ["cargo test", "cov.json"]);
    for (old, new, why) in [
        ("coverage: cov.json\n", "", "missing field `coverage`"),
        ("repo:", "result: PASS\nrepo:", "unknown field `result`"),
        ("repo:", "tests: again\nrepo:", "with key \"tests\""),
        (
            "repo:",
            "~: x\nrepo:",
            "the file has a name that is no text",
        ),
        ("A Course", "", "title is no text"),
        ("cargo test", "[x]", "tests is no text"),
        ("cov.json", "1", "coverage is no text"),
        ("\n  CB-1: It needs a login.", " x", "cannot_pass is no map"),
        ("CB-1:", "~:", "cannot_pass has a name that is no text"),
        ("It needs a login.", "true", "cannot_pass: CB-1 is no text"),
        (
            "cannot_pass:\n",
            "cannot_pass:\n  CB-1: Twice.\n",
            "with key \"CB-1\"",
        ),
        // Serde drops a tag: then this is `CB-1` twice, and one reason is lost.
        (
            "cannot_pass:\n",
            "cannot_pass:\n  !x CB-1: Twice.\n",
            "cannot_pass has a name that is no text",
        ),
        ("cannot_pass:", "cannot_pass: !x", "cannot_pass is no map"),
        ("A Course", "!x A Course", "title is no text"),
    ] {
        let bad = ABOUT.replacen(old, new, 1);
        assert_ne!(bad, ABOUT, "{old}");
        let said = About::read(&bad).unwrap_err();
        assert!(
            said.starts_with("proof.yaml: ") && said.contains(why),
            "{new}: {said}"
        );
    }
    // Also a list of the words in their order is no map.
    for other in ["", "paiml/x", "[paiml/x, t, d, c, f, {}]"] {
        assert_eq!(
            About::read(other).unwrap_err(),
            "proof.yaml: the file is no map"
        );
    }
    assert!(About::read("a: [").unwrap_err().starts_with("proof.yaml: "));
}
