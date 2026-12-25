//! A small stage for the simulations of the course repos: WebGL2, one sun with real shadows, and a camera that turns.
//! It knows nothing about a course. A scene brings the shapes, and its numbers come from the proof manifest.

pub mod camera;
pub mod drag;
#[cfg(target_arch = "wasm32")]
mod draw;
#[cfg(target_arch = "wasm32")]
pub mod gl;
pub mod light;
pub mod math;
pub mod mesh;
#[cfg(target_arch = "wasm32")]
pub mod page;
pub mod paint;
#[cfg(target_arch = "wasm32")]
pub mod program;
pub mod record;
