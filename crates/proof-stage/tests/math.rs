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
fn the_camera_looks_at_its_target_and_stays_above_the_floor() {
    let target = [1., 2., 3.];
    let mut camera = Camera {
        target,
        yaw: 0.4,
        pitch: 0.5,
        distance: 10.,
    };
    let view = look_at(camera.eye(), target);
    assert!(near(&apply(&view, target), &[0., 0., -10., 1.]));
    let [x, up, ..] = apply(&view, [1., 3., 3.]);
    assert!(near(&[x], &[0.]) && up > 0.8, "up is up");
    camera.turn(100., 0.);
    assert!(near(&[camera.yaw], &[-0.2]));
    camera.turn(0., -1000.);
    assert!(camera.eye()[1] > 2., "not under the floor");
    camera.turn(0., 9000.);
    let [right, ..] = look_at(camera.eye(), target);
    assert!(right.abs() > 0.9, "not over the top");
    camera.zoom(100.);
    assert_eq!(camera.distance, 60.);
    camera.zoom(0.);
    assert_eq!(camera.distance, 5.);
}
