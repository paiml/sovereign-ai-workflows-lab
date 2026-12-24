//! The part of 3D mathematics that the stage needs. A matrix has 16 numbers, column after column, as WebGL reads it.

pub type Vec3 = [f32; 3];
pub type Mat4 = [f32; 16];

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    let part = |i: usize, j: usize| a[i] * b[j] - a[j] * b[i];
    [part(1, 2), part(2, 0), part(0, 1)]
}

pub fn unit(a: Vec3) -> Vec3 {
    let length = dot(a, a).sqrt().max(1e-9);
    a.map(|x| x / length)
}

/// A matrix from its four columns.
fn columns(c: [[f32; 4]; 4]) -> Mat4 {
    std::array::from_fn(|i| c[i / 4][i % 4])
}

/// First `b`, then `a`.
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let cell = |i: usize| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum();
    std::array::from_fn(cell)
}

/// Where a matrix puts a point, before the division by the last number.
pub fn apply(m: &Mat4, p: Vec3) -> [f32; 4] {
    std::array::from_fn(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i])
}

pub fn moved([x, y, z]: Vec3) -> Mat4 {
    let [right, up, back] = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
    columns([right, up, back, [x, y, z, 1.]])
}

/// Turned around the upright axis.
pub fn turned_y(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let (right, back) = ([c, 0., -s, 0.], [s, 0., c, 0.]);
    columns([right, [0., 1., 0., 0.], back, [0., 0., 0., 1.]])
}

/// Turned around the axis from left to right.
pub fn turned_x(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let (up, back) = ([0., c, s, 0.], [0., -s, c, 0.]);
    columns([[1., 0., 0., 0.], up, back, [0., 0., 0., 1.]])
}

/// Turned around the axis from the back to the front.
pub fn turned_z(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let (right, up) = ([c, s, 0., 0.], [-s, c, 0., 0.]);
    columns([right, up, [0., 0., 1., 0.], [0., 0., 0., 1.]])
}

/// The view of a camera with an opening of `angle` from bottom to top. `aspect` is width by height, never 0.
pub fn perspective(angle: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1. / (angle / 2.).tan();
    let d = near - far;
    let back = [0., 0., (far + near) / d, -1.];
    let place = [0., 0., 2. * far * near / d, 0.];
    columns([[f / aspect, 0., 0., 0.], [0., f, 0., 0.], back, place])
}

/// The view of a far light: a box of `half` to each side.
pub fn orthographic(half: f32, near: f32, far: f32) -> Mat4 {
    let (s, d) = (1. / half, near - far);
    let place = [0., 0., (far + near) / d, 1.];
    columns([
        [s, 0., 0., 0.],
        [0., s, 0., 0.],
        [0., 0., 2. / d, 0.],
        place,
    ])
}

/// Look from `eye` at `target`, with the head up. The camera below never looks straight up or down.
pub fn look_at(eye: Vec3, target: Vec3) -> Mat4 {
    let back = unit(sub(eye, target));
    let right = unit(cross([0., 1., 0.], back));
    let up = cross(back, right);
    let [x, y, z] = [right, up, back].map(|axis| -dot(axis, eye));
    let axis = |i: usize| [right[i], up[i], back[i], 0.];
    columns([axis(0), axis(1), axis(2), [x, y, z, 1.]])
}

/// A camera that turns around a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let [x, y, z] = self.target;
        let d = self.distance;
        [x + d * cp * sy, y + d * sp, z + d * cp * cy]
    }

    /// Turn by a movement of the pointer. The camera never goes under the floor or over the top.
    pub fn turn(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.006;
        self.pitch = (self.pitch + dy * 0.006).clamp(0.06, 1.35);
    }

    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(5., 60.);
    }
}
