//! The Rust side and the two programs of the graphics card name the same things.

use proof_stage::light::{CORNER, NAMES, PIXEL, SHADOW};

/// Every name that comes from outside, in the order of the text. Words after `//` do not count.
fn taken(text: &str) -> Vec<String> {
    let code = text.lines().map(|l| l.split("//").next().unwrap());
    let code = code.collect::<Vec<_>>().join(" ");
    let lists = code.split("uniform ").skip(1);
    let lists = lists.map(|l| l.split_once(';').unwrap().0.split_once(' ').unwrap().1);
    let names = lists.flat_map(|l| l.split(','));
    let names = names.map(|n| n.split('[').next().unwrap().trim());
    names.map(String::from).collect()
}

#[test]
fn the_list_holds_every_name_that_the_programs_take() {
    let more = "uniform mat4 a; uniform float b[4],\n c;\n  uniform int d; // uniform int e;";
    assert_eq!(taken(more), ["a", "b", "c", "d"]);
    assert_eq!([taken(CORNER), taken(PIXEL)].concat().join(" "), NAMES);
    let step = format!("/ {SHADOW}.0");
    assert!(
        PIXEL.contains(&step),
        "one step in the picture of the shadows"
    );
}
