//! A repo with a folder of demos that holds, and then changes.

use super::place::Place;
use repo_proof::{cli::demos, form::intro};

/// A demo that says that the first line of the licence is `printed`.
fn demo(printed: &str) -> String {
    let head = intro("A demo", "HEAD");
    format!("{head}\n\n> A licence. (`MIT`)\n\n```console\n$ head -n 1 LICENSE\n{printed}\n```\n")
}

#[test]
fn each_file_of_the_folder_is_run_and_compared() {
    let place = Place::new();
    place.file("LICENSE", "MIT License\n").commit();
    let run = |update| place.look(|repo| demos(repo.dir, update));
    let says = |word: &str| run(false).unwrap().starts_with(word);
    assert!(run(false).unwrap_err().contains("No such file"));
    place.file("demos/README.md", "not a demo");
    place.file("demos/a.txt", "not a demo");
    assert!(run(false).unwrap_err().contains("nothing ran"));

    place.file("demos/a.md", &demo("MIT License"));
    place.file("demos/b.md", &demo("MIT License"));
    assert!(says("2 demos print what is recorded"));
    place.file("demos/b.md", &demo("GPL License"));
    place.file("demos/c.md", &demo("MIT"));
    let why = run(false).unwrap_err();
    assert!(
        why.starts_with("2 of 3 demos do not hold\ndemos/b.md: "),
        "{why}"
    );
    assert!(why.contains("\ndemos/c.md: "), "{why}");

    assert!(run(true).unwrap().starts_with("3 demos are written"));
    assert!(says("3 demos print"));
    place.file("demos/d.md", "# no steps\n");
    for update in [true, false] {
        let why = run(update).unwrap_err();
        assert!(
            why.starts_with("1 of 4 demos do not hold\ndemos/d.md: "),
            "{why}"
        );
    }
}
