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
    for (old, new, why) in [
        ("coverage: cov.json\n", "", "missing field"),
        ("paiml/x", "x", "not owner/name"),
        ("paiml/x", "a b/c", "not owner/name"),
        ("paiml/x", "a/..", "not owner/name"),
        ("A Course", "' '", "is empty"),
        ("cargo test", "''", "is empty"),
        (
            "cannot_pass:\n",
            "cannot_pass:\n  CB-1: Twice.\n",
            "duplicate",
        ),
        ("It needs a login.", "' '", "CB-1 has no reason"),
        ("says: It opens.", "says: ''", "an empty word"),
        ("simulations:\n", twice, "used id: gate"),
        ("gate_sim}", "../../x}", "not the name of a file"),
        ("gate_sim}", "gate_sim, result: PASS}", "unknown field"),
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
