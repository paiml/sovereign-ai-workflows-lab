//! The text of the two programs of the graphics card, and what they take. The light: one sun with shadows, a weak second
//! light from the other side, the sky, and four lamps.

/// The program for each corner of a shape.
pub const CORNER: &str = include_str!("light.vert");
/// The program for each pixel.
pub const PIXEL: &str = include_str!("light.frag");
/// Every number and picture that the two take.
pub const NAMES: &str = "model view sunView eye sun color back rough metal glow clear isFloor hasPicture picture dark lampAt lampColor";
/// The picture of the shadows has this many points on each side.
pub const SHADOW: i32 = 2048;
