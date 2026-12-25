//! The Rust side and the two programs of the graphics card name the same things.

use proof_stage::light::{CORNER, NAMES, PIXEL, SHADOW};

/// The text without its comments, and with one space between the words. A comment with `/*` is not allowed.
fn code(text: &str) -> String {
    assert!(!text.contains("/*"));
    let lines = text.lines().map(|l| l.split("//").next().unwrap());
    let words: Vec<&str> = lines.flat_map(str::split_whitespace).collect();
    words.join(" ")
}

/// The name of every uniform, in the order of the text.
fn uniforms(text: &str) -> Vec<String> {
    let code = code(text);
    let lists = code.split("uniform ").skip(1);
    let lists = lists.map(|l| l.split_once(';').unwrap().0.split_once(' ').unwrap().1);
    let names = lists.flat_map(|l| l.split(','));
    let names = names.map(|n| n.trim().trim_end_matches("[4]"));
    names.map(String::from).collect()
}

#[test]
fn the_list_holds_every_name_that_the_programs_take() {
    let more = "uniform mat4 a; uniform\tfloat b[4],\n c;\n  uniform int d; // uniform int e;";
    assert_eq!(uniforms(more), ["a", "b", "c", "d"]);
    assert_eq!(uniforms("uniform float b[3];"), ["b[3]"], "another size");
    assert_eq!(
        [uniforms(CORNER), uniforms(PIXEL)].concat().join(" "),
        NAMES
    );
    assert!(code(PIXEL).contains(&format!("/ {SHADOW}.0")));
    let corner = "layout(location = 0) in vec3 place; layout(location = 1) in vec3 direction; layout(location = 2) in vec2 spot;";
    assert!(
        code(CORNER).contains(corner),
        "the order of the eight numbers of a corner"
    );
}
