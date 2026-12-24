//! The shapes on the stage: a box with soft edges, a round post, a ball, and a flat plate for pictures.

use crate::math::{sub, unit, Vec3};
use std::f32::consts::TAU;

/// Eight numbers for each corner (place, direction, place in the picture), and three corners for each triangle.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
}

impl Mesh {
    /// Add a grid of `across` times `up` cells; `at` gives each corner from two numbers between 0 and 1.
    fn grid(&mut self, across: &[f32], up: &[f32], at: impl Fn(f32, f32) -> (Vec3, Vec3)) {
        let start = (self.corners.len() / 8) as u16;
        for &v in up {
            for &u in across {
                let (place, direction) = at(u, v);
                let numbers = place.into_iter().chain(direction).chain([u, 1. - v]);
                self.corners.extend(numbers);
            }
        }
        let wide = across.len() as u16;
        for row in 0..up.len() as u16 - 1 {
            for column in 0..wide - 1 {
                let a = start + row * wide + column;
                self.triangles
                    .extend([a, a + 1, a + wide + 1, a, a + wide + 1, a + wide]);
            }
        }
    }
}

/// A box of `size`. Its edges are rounded by `edge`: at least 0.001, and at most half of the shortest side.
pub fn cuboid(size: Vec3, edge: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let half = size.map(|s| s / 2.);
    for face in 0..6 {
        let (axis, side) = (face / 2, if face % 2 == 0 { 1. } else { -1. });
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let lines = |i: usize| [0., edge / size[i], 1. - edge / size[i], 1.];
        mesh.grid(&lines(a), &lines(b), |u, v| {
            let mut p = [0.; 3];
            p[axis] = side * half[axis];
            p[a] = side * (2. * u - 1.) * half[a];
            p[b] = (2. * v - 1.) * half[b];
            let inner: Vec3 = std::array::from_fn(|i| p[i].clamp(edge - half[i], half[i] - edge));
            let direction = unit(sub(p, inner));
            (
                std::array::from_fn(|i| inner[i] + edge * direction[i]),
                direction,
            )
        });
    }
    mesh
}

/// A flat plate in the x-y plane that looks at the reader.
pub fn plate(width: f32, height: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let at = |u: f32, v: f32| ([(u - 0.5) * width, (v - 0.5) * height, 0.], [0., 0., 1.]);
    mesh.grid(&[0., 1.], &[0., 1.], at);
    mesh
}

/// A round post that stands up, with flat ends.
pub fn post(radius: f32, height: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let around: Vec<f32> = (0..=32).map(|i| i as f32 / 32.).collect();
    let round = |u: f32| (u * TAU).sin_cos();
    mesh.grid(&around, &[0., 1.], |u, v| {
        let (x, z) = round(u);
        ([x * radius, (v - 0.5) * height, z * radius], [x, 0., z])
    });
    for side in [1., -1.] {
        mesh.grid(&around, &[0., 1.], |u, v| {
            let (x, z) = round(u * side);
            let r = radius * (1. - v);
            ([x * r, side * height / 2., z * r], [0., side, 0.])
        });
    }
    mesh
}

/// A ball.
pub fn ball(radius: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let around: Vec<f32> = (0..=32).map(|i| i as f32 / 32.).collect();
    let up: Vec<f32> = (0..=16).map(|i| i as f32 / 16.).collect();
    mesh.grid(&around, &up, |u, v| {
        let ((x, z), (y, r)) = ((u * TAU).sin_cos(), ((v - 0.5) * TAU / 2.).sin_cos());
        let direction = [x * r, y, z * r];
        (direction.map(|c| c * radius), direction)
    });
    mesh
}
