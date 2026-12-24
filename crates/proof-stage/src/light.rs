//! The text of the two programs of the graphics card, and what they take.

/// The program for each corner, and the program for each pixel.
pub const CORNER: &str = include_str!("light.vert");
pub const PIXEL: &str = include_str!("light.frag");
/// Every uniform of the two programs, in the order of the text.
pub const NAMES: &str = "model view sunView eye sun color back rough metal glow clear isFloor hasPicture picture dark lampAt lampColor";
/// The picture of the shadows has this many points on each side.
pub const SHADOW: i32 = 2048;
