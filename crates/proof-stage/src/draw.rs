//! Draws the stage: the shadows as the sun sees them, then the picture for the reader.

use crate::camera::Camera;
use crate::gl::Stage;
use crate::light::SHADOW;
use crate::math::{look_at, mul, orthographic, perspective, turned_x, unit, Vec3};
use crate::paint::{Item, Lamp, Paint};
use web_sys::WebGl2RenderingContext as Gl;

const SUN: Vec3 = [0.45, 0.85, 0.55];
/// The colour behind everything, as numbers between 0 and 1.
const BACK: Vec3 = [0.039, 0.039, 0.039];

impl Stage {
    /// Draw everything once. The shape and the picture of each item are numbers that this stage gave. Things that let light
    /// through come last, in the order of the list, and give no shadow.
    ///
    /// The page must give the canvas its size with CSS. Without that, a canvas takes its size from its own pixels, and on a
    /// dense screen it grows with each call.
    pub fn draw(&self, camera: &Camera, items: &[Item], lamps: &[Lamp; 4]) {
        let (width, height) = self.fit();
        let gl = &self.gl;
        let sun = unit(SUN);
        let middle = [camera.target[0], 0., camera.target[2]];
        let from = std::array::from_fn(|i| middle[i] + sun[i] * 30.);
        let sun_view = mul(&orthographic(15., 1., 60.), &look_at(from, middle));
        gl.use_program(Some(&self.shadow.handle));
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.dark));
        gl.viewport(0, 0, SHADOW, SHADOW);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        self.shadow.matrix(gl, "view", &sun_view);
        for item in items.iter().filter(|i| i.paint.clear >= 1.) {
            self.shadow.matrix(gl, "model", &item.place);
            self.triangles(item);
        }
        let light = &self.light;
        gl.use_program(Some(&light.handle));
        light.matrix(gl, "sunView", &sun_view);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, width, height);
        gl.clear_color(BACK[0], BACK[1], BACK[2], 1.);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        let eye = camera.eye();
        let view = perspective(0.72, width as f32 / height as f32, 0.5, 140.);
        light.matrix(gl, "view", &mul(&view, &look_at(eye, camera.target)));
        for (name, value) in [("eye", eye), ("sun", sun), ("back", BACK)] {
            gl.uniform3fv_with_f32_array(self.light.place(name), &value);
        }
        let list = |part: fn(&Lamp) -> Vec3| lamps.iter().flat_map(part).collect::<Vec<f32>>();
        gl.uniform3fv_with_f32_array(self.light.place("lampAt"), &list(|l| l.place));
        gl.uniform3fv_with_f32_array(self.light.place("lampColor"), &list(|l| l.color));
        gl.uniform1i(self.light.place("dark"), 1);
        self.floor();
        items
            .iter()
            .filter(|i| i.paint.clear >= 1.)
            .for_each(|i| self.item(i));
        gl.enable(Gl::BLEND);
        gl.depth_mask(false);
        items
            .iter()
            .filter(|i| i.paint.clear < 1.)
            .for_each(|i| self.item(i));
        gl.depth_mask(true);
        gl.disable(Gl::BLEND);
    }

    /// The canvas gets as many pixels as the screen shows, but not more than two for each step of the page.
    fn fit(&self) -> (i32, i32) {
        let dense = web_sys::window()
            .map_or(1., |w| w.device_pixel_ratio())
            .min(2.);
        let size = |n: i32| ((n as f64 * dense) as u32).max(1);
        let (width, height) = (
            size(self.canvas.client_width()),
            size(self.canvas.client_height()),
        );
        if (self.canvas.width(), self.canvas.height()) != (width, height) {
            self.canvas.set_width(width);
            self.canvas.set_height(height);
        }
        (width as i32, height as i32)
    }

    fn floor(&self) {
        let place = turned_x(-std::f32::consts::FRAC_PI_2);
        let paint = Paint::new([0.012, 0.012, 0.012], 0.62, 0.);
        self.gl.uniform1i(self.light.place("isFloor"), 1);
        self.item(&Item {
            shape: 0,
            place,
            paint,
        });
        self.gl.uniform1i(self.light.place("isFloor"), 0);
    }

    fn item(&self, item: &Item) {
        let (gl, paint) = (&self.gl, &item.paint);
        self.light.matrix(gl, "model", &item.place);
        gl.uniform3fv_with_f32_array(self.light.place("color"), &paint.color);
        let numbers = [
            ("rough", paint.rough),
            ("metal", paint.metal),
            ("glow", paint.glow),
            ("clear", paint.clear),
        ];
        for (name, value) in numbers {
            gl.uniform1f(self.light.place(name), value);
        }
        gl.uniform1i(
            self.light.place("hasPicture"),
            paint.picture.is_some() as i32,
        );
        if let Some(number) = paint.picture {
            gl.bind_texture(Gl::TEXTURE_2D, self.pictures.get(number));
        }
        self.triangles(item);
    }

    fn triangles(&self, item: &Item) {
        let gl = &self.gl;
        let (array, corners) = &self.shapes[item.shape];
        gl.bind_vertex_array(Some(array));
        gl.draw_elements_with_i32(Gl::TRIANGLES, *corners, Gl::UNSIGNED_SHORT, 0);
    }
}
