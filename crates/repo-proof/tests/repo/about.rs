//! A simulation without its demo, its source or its built files is red.

use super::place::Place;
use repo_proof::about::{simulations, About};
use serde_json::{json, Value};

const ABOUT: &str = "repo: paiml/x\ntitle: A Course\ndescription: Says it.\ntests: cargo test\ncoverage: cov.json\n\
    cannot_pass:\n  CB-1: It needs a login.\nsimulations:\n- {id: gate, title: The Gate, says: It opens., demo: l01, source: a.rs, wasm: gate_sim}\n";

#[test]
fn a_simulation_needs_its_demo_its_source_and_its_files() {
    let mut about = About::read(ABOUT).unwrap();
    let (place, site) = (Place::new(), tempfile::tempdir().unwrap());
    let look = |about: &About, demos: &Value| {
        place.look(|repo| simulations(about, demos, repo, site.path(), "https://p/"))
    };
    let demos = json!([{"id": "l00", "result": "FAIL"}, {"id": "l01", "result": "PASS"}]);
    std::fs::create_dir(site.path().join("sim")).unwrap();
    let built = ["sim/gate_sim.js", "sim/gate_sim_bg.wasm"];
    for file in built {
        std::fs::write(site.path().join(file), "").unwrap(); // empty is not built
    }
    place.look(|repo| std::fs::write(repo.dir.join("a.rs"), "x").unwrap()); // git does not know it
    let why = look(&about, &demos).failed.join("; ");
    for word in ["no file of the repo: a.rs", built[0], built[1]] {
        assert!(why.contains(word), "{word}: {why}");
    }
    place.file("a.rs", "x");
    for file in built {
        std::fs::write(site.path().join(file), "x").unwrap();
    }
    let good = look(&about, &demos);
    assert_eq!(good.failed, Vec::<String>::new());
    let row = json!({"id": "gate", "title": "The Gate", "says": "It opens.", "demo": "l01", "source": "a.rs",
        "wasm": "gate_sim", "url": "https://p/", "engine": "Rust to WASM, WebGL2"});
    assert_eq!(good.detail, json!([row]));
    for demos in [
        json!([{"id": "l00", "result": "PASS"}, {"id": "l01", "result": "FAIL"}]),
        Value::Null,
    ] {
        let why = look(&about, &demos).failed;
        assert_eq!(why, ["the simulation gate has no demo l01 that holds"]);
    }
    place.file("sub/b.rs", "x").file("gone.rs", "x"); // a folder, and a file that is taken away
    let absolute = place.look(|repo| {
        std::fs::remove_file(repo.dir.join("gone.rs")).unwrap();
        std::fs::write(repo.dir.join("[a].rs"), "x").unwrap(); // git does not know it, `a.rs` fits it as a pattern
        std::os::unix::fs::symlink("a.rs", repo.dir.join("link.rs")).unwrap();
        repo.ask(&["git", "add", "link.rs"]).unwrap();
        repo.dir.join("a.rs").display().to_string()
    });
    for source in ["sub", "gone.rs", "[a].rs", "link.rs", &absolute] {
        about.simulations[0].source = source.into();
        let why = look(&about, &demos).failed;
        assert!(why.len() == 1 && why[0].ends_with(source), "{why:?}");
    }
    about.simulations.clear();
    let none = look(&about, &demos);
    assert_eq!(none.failed, ["the repo names no simulation"]);
}

#[test]
fn a_word_that_is_not_known_is_an_error() {
    for more in ["result: PASS\n", "tests: again\n"] {
        assert!(About::read(&format!("{ABOUT}{more}")).is_err());
    }
    for (old, new) in [
        ("cannot_pass:\n", "cannot_pass:\n  CB-1: Twice.\n"),
        ("It needs a login.", "''"), // a check without a reason
        ("gate_sim}", "gate_sim, result: PASS}"),
    ] {
        let bad = ABOUT.replacen(old, new, 1);
        assert!(About::read(&bad).is_err(), "{new}");
    }
    let less = ABOUT.replacen("coverage: cov.json\n", "", 1);
    let why = About::read(&less).unwrap_err();
    assert!(why.starts_with("proof.yaml: "), "{why}");
}
