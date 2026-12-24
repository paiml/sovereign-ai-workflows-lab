//! The programs of the graphics card, and the picture of the shadows.

use crate::math::Mat4;
use wasm_bindgen::JsValue;
use web_sys::{WebGl2RenderingContext as Gl, WebGlFramebuffer, WebGlProgram, WebGlUniformLocation};

/// The text of the two programs: one for each corner, one for each pixel.
pub const CORNER: &str = include_str!("light.vert");
pub const PIXEL: &str = include_str!("light.frag");
/// Every number that the two take.
const NAMES: &str = "model view sunView eye sun back color rough metal glow clear isFloor hasPicture dark lampAt lampColor";
/// The picture of the shadows has this many points on each side.
pub const SHADOW: i32 = 2048;

/// A program of the graphics card, and the places where it takes its numbers.
pub struct Program {
    pub handle: WebGlProgram,
    places: Vec<(&'static str, Option<WebGlUniformLocation>)>,
}

impl Program {
    pub fn new(gl: &Gl, corner: &str, pixel: &str) -> Result<Program, JsValue> {
        let handle = link(gl, corner, pixel)?;
        let names = NAMES.split(' ');
        let places = names
            .map(|n| (n, gl.get_uniform_location(&handle, n)))
            .collect();
        Ok(Program { handle, places })
    }

    pub fn place(&self, name: &str) -> Option<&WebGlUniformLocation> {
        let found = self.places.iter().find(|(n, _)| *n == name);
        found.and_then(|(_, place)| place.as_ref())
    }

    pub fn matrix(&self, gl: &Gl, name: &str, value: &Mat4) {
        gl.uniform_matrix4fv_with_f32_array(self.place(name), false, value);
    }
}

/// Translate the two programs of the graphics card, and say what is wrong when it refuses them.
fn link(gl: &Gl, corner: &str, pixel: &str) -> Result<WebGlProgram, JsValue> {
    let program = gl.create_program().ok_or("no program")?;
    for (kind, text) in [(Gl::VERTEX_SHADER, corner), (Gl::FRAGMENT_SHADER, pixel)] {
        let shader = gl.create_shader(kind).ok_or("no shader")?;
        gl.shader_source(&shader, text);
        gl.compile_shader(&shader);
        if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS) != JsValue::TRUE {
            return Err(gl.get_shader_info_log(&shader).unwrap_or_default().into());
        }
        gl.attach_shader(&program, &shader);
    }
    gl.link_program(&program);
    if gl.get_program_parameter(&program, Gl::LINK_STATUS) != JsValue::TRUE {
        return Err(gl.get_program_info_log(&program).unwrap_or_default().into());
    }
    Ok(program)
}

/// A picture that only holds how far the sun can see. It stays on place 1 of the graphics card.
pub fn dark_picture(gl: &Gl) -> Result<WebGlFramebuffer, JsValue> {
    let depth = gl.create_texture().ok_or("no texture")?;
    gl.active_texture(Gl::TEXTURE1);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&depth));
    gl.tex_storage_2d(Gl::TEXTURE_2D, 1, Gl::DEPTH_COMPONENT24, SHADOW, SHADOW);
    for (name, value) in [
        (Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE),
        (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
    }
    let buffer = gl.create_framebuffer().ok_or("no framebuffer")?;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&buffer));
    gl.framebuffer_texture_2d(
        Gl::FRAMEBUFFER,
        Gl::DEPTH_ATTACHMENT,
        Gl::TEXTURE_2D,
        Some(&depth),
        0,
    );
    gl.active_texture(Gl::TEXTURE0);
    Ok(buffer)
}
