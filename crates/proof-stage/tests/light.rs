//! The Rust side and the two programs of the graphics card name the same things.

use proof_stage::light::{CORNER, NAMES, PIXEL, SHADOW};

#[test]
fn the_list_holds_every_name_that_the_programs_take() {
    let lines = CORNER.lines().chain(PIXEL.lines());
    let lists = lines.filter_map(|l| l.strip_prefix("uniform ")?.split_once(' '));
    let names = lists.flat_map(|(_, l)| l.split(';').next().unwrap().split(", "));
    let names: Vec<&str> = names.map(|n| n.trim_end_matches("[4]")).collect();
    assert_eq!(names.join(" "), NAMES);
    assert!(
        PIXEL.contains(&format!("/ {SHADOW}.0")),
        "one step in the shadows"
    );
}
