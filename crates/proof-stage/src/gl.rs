//! The stage: a WebGL2 canvas with the shapes and the pictures that the graphics card holds.

use crate::light::{CORNER, PIXEL};
use crate::mesh::{plate, Mesh};
use crate::program::{dark_picture, Program};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlFramebuffer,
    WebGlTexture, WebGlVertexArrayObject,
};

pub struct Stage {
    pub canvas: HtmlCanvasElement,
    pub(crate) gl: Gl,
    pub(crate) light: Program,
    pub(crate) shadow: Program,
    pub(crate) dark: WebGlFramebuffer,
    pub(crate) shapes: Vec<(WebGlVertexArrayObject, i32)>,
    pub(crate) pictures: Vec<WebGlTexture>,
}

impl Stage {
    /// Err when the browser has no WebGL2. When it takes the graphics card away later, the page has to be loaded again.
    pub fn new(canvas: HtmlCanvasElement) -> Result<Stage, JsValue> {
        let gl = canvas
            .get_context("webgl2")?
            .ok_or("this browser has no WebGL2")?;
        let gl: Gl = gl.dyn_into()?;
        let light = Program::new(&gl, CORNER, PIXEL)?;
        let nothing = "#version 300 es\nprecision lowp float;\nvoid main() {}\n";
        let shadow = Program::new(&gl, CORNER, nothing)?;
        gl.enable(Gl::DEPTH_TEST);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        let dark = dark_picture(&gl)?;
        let mut stage = Stage {
            canvas,
            gl,
            light,
            shadow,
            dark,
            shapes: vec![],
            pictures: vec![],
        };
        stage.shape(&plate(120., 120.))?; // the floor is shape 0
        Ok(stage)
    }

    /// Bring a shape to the graphics card. Returns its number. Each corner has eight numbers: place, direction, spot.
    pub fn shape(&mut self, mesh: &Mesh) -> Result<usize, JsValue> {
        let gl = &self.gl;
        let array = gl.create_vertex_array().ok_or("no vertex array")?;
        gl.bind_vertex_array(Some(&array));
        gl.bind_buffer(Gl::ARRAY_BUFFER, gl.create_buffer().as_ref());
        let corners = js_sys::Float32Array::from(&mesh.corners[..]);
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &corners, Gl::STATIC_DRAW);
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, gl.create_buffer().as_ref());
        let triangles = js_sys::Uint16Array::from(&mesh.triangles[..]);
        gl.buffer_data_with_array_buffer_view(
            Gl::ELEMENT_ARRAY_BUFFER,
            &triangles,
            Gl::STATIC_DRAW,
        );
        for (n, (size, start)) in [(3, 0), (3, 12), (2, 24)].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(n as u32);
            gl.vertex_attrib_pointer_with_i32(n as u32, size, Gl::FLOAT, false, 32, start);
        }
        self.shapes.push((array, mesh.triangles.len() as i32));
        Ok(self.shapes.len() - 1)
    }

    /// Paint a picture with the 2D canvas of the browser. `old`, a number from
    /// this function, paints over that picture. Returns the number.
    pub fn picture(
        &mut self,
        old: Option<usize>,
        (width, height): (u32, u32),
        draw: impl Fn(&CanvasRenderingContext2d),
    ) -> Result<usize, JsValue> {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or("no page")?;
        let sheet: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
        sheet.set_width(width);
        sheet.set_height(height);
        let pen = sheet.get_context("2d")?.ok_or("no 2D canvas")?;
        draw(&pen.dyn_into()?);
        let gl = &self.gl;
        let number = old.unwrap_or(self.pictures.len());
        if number == self.pictures.len() {
            self.pictures.push(gl.create_texture().ok_or("no texture")?);
        }
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.pictures[number]));
        let (inside, outside) = (Gl::RGBA8 as i32, Gl::RGBA);
        gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
            Gl::TEXTURE_2D,
            0,
            inside,
            outside,
            Gl::UNSIGNED_BYTE,
            &sheet,
        )?;
        gl.generate_mipmap(Gl::TEXTURE_2D);
        let smooth = Gl::LINEAR_MIPMAP_LINEAR as i32;
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, smooth);
        Ok(number)
    }
}
