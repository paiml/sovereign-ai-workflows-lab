//! The shapes and the camera of the stage, without a browser.

use proof_stage::camera::Camera;
use proof_stage::math::{apply, cross, dot, look_at, sub, Vec3};
use proof_stage::mesh::{ball, cuboid, plate, post, Mesh};

fn near(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
}

/// Each triangle turns the same way as its three directions: the front is outside.
fn front_is_outside(mesh: &Mesh) {
    let corner = |i: u16, from: usize| -> Vec3 {
        let start = i as usize * 8 + from;
        mesh.corners[start..start + 3].try_into().unwrap()
    };
    assert!(!mesh.triangles.is_empty());
    for t in mesh.triangles.chunks(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| corner(i, 0));
        let front = cross(sub(b, a), sub(c, a));
        for i in t {
            let direction = corner(*i, 3);
            assert!(near(&[dot(direction, direction)], &[1.]));
            assert!(
                dot(front, front) < 1e-9 || dot(front, direction) > 0.,
                "inside out"
            );
        }
    }
}

#[test]
fn the_shapes_have_their_size_and_their_front_outside() {
    for (mesh, size) in [
        (cuboid([2., 1., 3.], 0.1), [1., 0.5, 1.5]),
        (post(0.5, 2.), [0.5, 1., 0.5]),
        (ball(0.7), [0.7; 3]),
        (plate(4., 2.), [2., 1., 0.]),
    ] {
        front_is_outside(&mesh);
        for (axis, most) in size.into_iter().enumerate() {
            let places = mesh.corners.chunks(8).map(|c| c[axis].abs());
            assert!(near(&[places.fold(0., f32::max)], &[most]));
        }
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
    assert!(near(&[camera.pitch], &[0.06]) && camera.eye()[1] > 2.);
    camera.turn(0., 9000.);
    assert!(near(&[camera.pitch], &[1.35]));
    camera.zoom(2.);
    assert_eq!(camera.distance, 20.);
    camera.zoom(100.);
    assert_eq!(camera.distance, 60.);
    camera.zoom(0.);
    assert_eq!(camera.distance, 5.);
}
