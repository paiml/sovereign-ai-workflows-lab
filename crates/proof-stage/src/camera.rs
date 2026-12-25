//! Where the viewer stands.

use crate::math::Vec3;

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

    /// Turn by a movement of the pointer. The camera never goes under its target or over the top.
    pub fn turn(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.006;
        self.pitch = (self.pitch + dy * 0.006).clamp(0.06, 1.35);
    }

    /// Go nearer (a factor below 1) or away (above 1). The distance stays from 5 to 60.
    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(5., 60.);
    }
}
