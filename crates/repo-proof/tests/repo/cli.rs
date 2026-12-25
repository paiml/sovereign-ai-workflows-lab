//! A repo with a folder of demos that holds, and then changes.

use super::place::Place;
use repo_proof::{cli::run, form::intro};

/// A demo that says that the first line of the licence is `printed`.
fn demo(printed: &str) -> String {
    let head = intro("A demo", "HEAD");
    format!("{head}\n\n> A licence. (`MIT`)\n\n```console\n$ head -n 1 LICENSE\n{printed}\n```\n")
}

#[test]
fn each_file_of_the_folder_is_run_and_compared() {
    let place = Place::new();
    place.file("LICENSE", "MIT License\n").commit();
    let run = |words: &[&str]| place.look(|repo| run(words, repo.dir));
    let demos = || run(&["demos"]);
    let update = || run(&["demos", "--update"]);
    assert!(demos().unwrap_err().contains("No such file"));
    place.file("demos/README.md", "not a demo");
    place.file("demos/a.txt", "not a demo");
    assert!(demos().unwrap_err().contains("nothing ran"));
    let wrong: [&[&str]; 3] = [&[], &["demo"], &["demos", "--updat"]];
    for wrong in wrong {
        assert!(run(wrong).unwrap_err().starts_with("usage: "));
    }

    place.file("demos/a.md", &demo("MIT License"));
    place.file("demos/b.md", &demo("MIT License"));
    assert_eq!(demos().unwrap(), "2 demos print what is recorded");
    place.file("demos/b.md", &demo("GPL License"));
    place.file("demos/c.md", &demo("MIT"));
    for _ in 0..2 {
        let why = demos().unwrap_err(); // the same twice: without `--update` nothing is written
        assert!(why.starts_with("2 of 3 demos do not hold\ndemos/b.md: "));
        assert!(why.contains("\ndemos/c.md: "), "{why}");
    }
    assert_eq!(update().unwrap(), "3 demos are written again");
    assert_eq!(demos().unwrap(), "3 demos print what is recorded");

    let not_shown = demo("MIT License").replace("(`MIT`)", "(`GPL`)");
    let refused = [("demos/d.md", "# no steps\n"), ("demos/e.md", &not_shown)];
    for (name, text) in refused {
        place.file(name, text);
    }
    for why in [update(), demos()].map(Result::unwrap_err) {
        assert!(why.starts_with("2 of 5 demos do not hold\ndemos/d.md: "));
        assert!(why.contains("\ndemos/e.md: "), "{why}");
    }
    let now = |name: &str| place.look(|repo| std::fs::read_to_string(repo.dir.join(name)).unwrap());
    assert_eq!(refused.map(|(name, _)| now(name)), refused.map(|r| r.1));
}
