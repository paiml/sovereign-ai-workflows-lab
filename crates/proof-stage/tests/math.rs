//! The mathematics of the stage, without a browser.

use proof_stage::math::*;
use std::f32::consts::FRAC_PI_2 as QUARTER;

fn near(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
}

#[test]
fn a_quarter_turn_puts_one_axis_on_the_next() {
    for (turn, from, to) in [
        (turned_x(QUARTER), [0., 1., 0.], [0., 0., 1., 1.]),
        (turned_y(QUARTER), [0., 0., 1.], [1., 0., 0., 1.]),
        (turned_z(QUARTER), [1., 0., 0.], [0., 1., 0., 1.]),
    ] {
        assert!(near(&apply(&turn, from), &to), "{to:?}");
    }
    let first_turned_then_moved = mul(&moved([1., 2., 3.]), &turned_y(QUARTER));
    let place = apply(&first_turned_then_moved, [0., 0., 1.]);
    assert!(near(&place, &[2., 2., 3., 1.]));
}

/// WebGL shows what lies between -1 and 1, after the division by the last number.
#[test]
fn the_views_end_where_they_should() {
    let eye = perspective(QUARTER, 1.5, 0.5, 100.);
    let light = orthographic(10., 1., 50.);
    for (view, point, place) in [
        (eye, [3., 2., -2.], [1., 1.]),
        (eye, [-1.5, -1., -1.], [-1., -1.]),
        (light, [10., -10., -7.], [1., -1.]),
    ] {
        let [x, y, _, w] = apply(&view, point);
        assert!(near(&[x / w, y / w], &place), "{place:?}");
    }
    for (view, depth, place) in [
        (eye, 0.5, -1.),
        (eye, 100., 1.),
        (light, 1., -1.),
        (light, 50., 1.),
    ] {
        let [_, _, z, w] = apply(&view, [0., 0., -depth]);
        assert!(near(&[z / w], &[place]), "{depth}");
    }
}

#[test]
fn the_target_is_in_the_middle_and_up_is_up() {
    let view = look_at([7., 5., 3.], [1., 2., 3.]);
    let far = 45_f32.sqrt();
    assert!(near(&apply(&view, [1., 2., 3.]), &[0., 0., -far, 1.]));
    let [x, up, ..] = apply(&view, [1., 3., 3.]);
    assert!(near(&[x], &[0.]) && up > 0.8);
    let [right, ..] = apply(&view, [1., 2., 2.]);
    assert!(near(&[right], &[1.]));
}
