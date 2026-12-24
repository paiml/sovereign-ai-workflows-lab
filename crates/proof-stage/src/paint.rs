//! What stands on the stage: things with a shape, a place and a paint, and lamps.

use crate::math::{Mat4, Vec3};

/// What a surface is made of. `color` is linear light. `clear` is 1 for a solid thing; less lets the things behind it through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub color: Vec3,
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    pub clear: f32,
    pub picture: Option<usize>,
}

impl Paint {
    pub const fn new(color: Vec3, rough: f32, metal: f32) -> Self {
        let (glow, clear, picture) = (0., 1., None);
        Paint {
            color,
            rough,
            metal,
            glow,
            clear,
            picture,
        }
    }
}

/// One thing on the stage: which shape, where, and its paint. `place` turns and moves; it does not stretch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub shape: usize,
    pub place: Mat4,
    pub paint: Paint,
}

/// A small light without a shadow; the colour also says how strong it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lamp {
    pub place: Vec3,
    pub color: Vec3,
}
