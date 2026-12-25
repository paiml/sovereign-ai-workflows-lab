//! The file a repo writes about itself is read whole, or not at all.

use repo_proof::about::About;

const ABOUT: &str = "repo: paiml/x\ntitle: A Course\ndescription: Says it.\ntests: cargo test\ncoverage: cov.json\n\
    cannot_pass:\n  CB-1: It needs a login.\nsimulations:\n- {id: gate, title: The Gate, says: It opens., demo: l01, source: a.rs, wasm: gate_sim}\n";

#[test]
fn each_word_is_there_and_says_what_it_can() {
    let about = About::read(ABOUT).unwrap();
    assert_eq!(about.cannot_pass["CB-1"], "It needs a login.");
    assert_eq!(about.simulations[0].wasm, "gate_sim");
    for more in ["result: PASS\n", "tests: again\n"] {
        assert!(About::read(&format!("{ABOUT}{more}")).is_err(), "{more}");
    }
    let twice = "simulations:\n- {id: gate, title: t, says: s, demo: d, source: s, wasm: w}\n";
    let check_twice = "cannot_pass:\n  CB-1: Twice.\n";
    for (old, new, why) in [
        ("coverage: cov.json\n", "", "missing field `coverage`"),
        ("paiml/x", "x", "not owner/name"),
        ("paiml/x", "../x", "not owner/name"),
        ("paiml/x", "a b/c", "not owner/name"),
        ("paiml/x", "a/..", "not owner/name"),
        ("A Course", "' '", "title is empty"),
        ("Says it.", "''", "description is empty"),
        ("cargo test", "''", "tests is empty"),
        ("cov.json", "''", "coverage is empty"),
        ("A Course", "", "at \"/title\""),
        ("says: It opens.", "says: 1", "at \"/simulations/1/says\""),
        ("cannot_pass:\n", check_twice, "with key \"CB-1\""),
        ("CB-1:", "'':", "in cannot_pass: \"\""),
        ("It needs a login.", "' '", "in cannot_pass: \"CB-1\""),
        ("id: gate", "id: ''", "id is empty"),
        ("The Gate", "''", "title is empty"),
        ("It opens.", "''", "says is empty"),
        ("demo: l01", "demo: ''", "demo is empty"),
        ("a.rs", "''", "source is empty"),
        ("simulations:\n", twice, "the id gate"),
        ("gate_sim}", "../../x}", "not the name of a file"),
        ("gate_sim}", ".}", "not the name of a file"),
        ("gate_sim}", "''}", "not the name of a file"),
        ("gate_sim}", "w, result: PASS}", "unknown field `result`"),
    ] {
        let bad = ABOUT.replacen(old, new, 1);
        assert_ne!(bad, ABOUT, "{old}");
        let said = About::read(&bad).unwrap_err();
        assert!(
            said.starts_with("proof.yaml: ") && said.contains(why),
            "{new}: {said}"
        );
    }
}
