use crate::consts::{BG, CANVAS_H, CANVAS_W};
use bytemuck::{Pod, Zeroable};
use glow::HasContext;
use glutin::display::GlDisplay;
use std::io;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 2],
    color: [f32; 4],
}

pub struct Renderer {
    gl: glow::Context,
    program: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    u_canvas: Option<glow::UniformLocation>,
    verts: Vec<Vertex>,
    viewport: (i32, i32, i32, i32),
}

const VERTEX_SRC: &str = r#"#version 330 core
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec4 a_color;
uniform vec2 u_canvas;
out vec4 v_color;
void main() {
    vec2 ndc = vec2(
        a_pos.x / u_canvas.x * 2.0 - 1.0,
        1.0 - a_pos.y / u_canvas.y * 2.0
    );
    gl_Position = vec4(ndc, 0.0, 1.0);
    v_color = a_color;
}
"#;

const FRAGMENT_SRC: &str = r#"#version 330 core
in vec4 v_color;
out vec4 f_color;
void main() {
    f_color = v_color;
}
"#;

impl Renderer {
    pub fn new<D: GlDisplay>(display: &D) -> Self {
        unsafe {
            let gl =
                glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s).cast());

            let vs = compile_shader(&gl, glow::VERTEX_SHADER, VERTEX_SRC);
            let fs = compile_shader(&gl, glow::FRAGMENT_SHADER, FRAGMENT_SRC);

            let program = gl.create_program().expect("create_program");
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                panic!("link error: {}", gl.get_program_info_log(program));
            }
            gl.detach_shader(program, vs);
            gl.detach_shader(program, fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);

            let vao = gl.create_vertex_array().expect("create_vertex_array");
            let vbo = gl.create_buffer().expect("create_buffer");
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_size(glow::ARRAY_BUFFER, 0, glow::DYNAMIC_DRAW);
            let stride = std::mem::size_of::<Vertex>() as i32;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, stride, 8);
            gl.bind_vertex_array(None);

            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.disable(glow::DEPTH_TEST);

            let u_canvas = gl.get_uniform_location(program, "u_canvas");

            Self {
                gl,
                program,
                vao,
                vbo,
                u_canvas,
                verts: Vec::with_capacity(4096),
                viewport: (0, 0, CANVAS_W as i32, CANVAS_H as i32),
            }
        }
    }

    pub fn begin(&mut self) {
        self.verts.clear();
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if w <= 0.0 || h <= 0.0 || color[3] <= 0.0 {
            return;
        }
        let (x0, y0, x1, y1) = (x, y, x + w, y + h);
        self.tri(x0, y0, x1, y0, x1, y1, color);
        self.tri(x0, y0, x1, y1, x0, y1, color);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 4]) {
        self.verts.push(Vertex {
            pos: [x0, y0],
            color,
        });
        self.verts.push(Vertex {
            pos: [x1, y1],
            color,
        });
        self.verts.push(Vertex {
            pos: [x2, y2],
            color,
        });
    }

    pub fn flush(&mut self, win_w: u32, win_h: u32) {
        let w = win_w.max(1) as i32;
        let h = win_h.max(1) as i32;

        let scale = (w as f32 / CANVAS_W).min(h as f32 / CANVAS_H);
        let vw = (CANVAS_W * scale).round() as i32;
        let vh = (CANVAS_H * scale).round() as i32;
        let vx = (w - vw) / 2;
        let vy = (h - vh) / 2;
        self.viewport = (vx, vy, vw, vh);

        unsafe {
            self.gl.viewport(0, 0, w, h);
            self.gl.clear_color(BG[0], BG[1], BG[2], 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);

            self.gl.viewport(vx, vy, vw.max(1), vh.max(1));
            self.gl.use_program(Some(self.program));
            self.gl
                .uniform_2_f32(self.u_canvas.as_ref(), CANVAS_W, CANVAS_H);
            self.gl.bind_vertex_array(Some(self.vao));
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));

            if !self.verts.is_empty() {
                let bytes: &[u8] = bytemuck::cast_slice(&self.verts);
                self.gl
                    .buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
                self.gl
                    .draw_arrays(glow::TRIANGLES, 0, self.verts.len() as i32);
            }

            self.gl.bind_vertex_array(None);
        }

        self.verts.clear();
    }

    pub fn screen_to_canvas(&self, x: f64, y: f64) -> (f32, f32) {
        let (vx, vy, vw, vh) = self.viewport;
        let sx = vw as f32 / CANVAS_W;
        let sy = vh as f32 / CANVAS_H;
        (
            (x as f32 - vx as f32) / sx.max(0.0001),
            (y as f32 - vy as f32) / sy.max(0.0001),
        )
    }

    /// Guarda el framebuffer actual (antes de hacer swap) como PPM.
    pub fn save_ppm(&self, win_w: u32, win_h: u32, path: &str) -> io::Result<()> {
        let w = win_w.max(1);
        let h = win_h.max(1);
        let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                0,
                0,
                w as i32,
                h as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(rgba.as_mut_slice())),
            );
        }

        let mut out = Vec::with_capacity((w as usize) * (h as usize) * 3 + 32);
        out.extend_from_slice(format!("P6\n{} {}\n255\n", w, h).as_bytes());
        for y in (0..h).rev() {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                out.extend_from_slice(&rgba[i..i + 3]);
            }
        }
        std::fs::write(path, out)
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_program(self.program);
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_buffer(self.vbo);
        }
    }
}

unsafe fn compile_shader(gl: &glow::Context, kind: u32, src: &str) -> glow::Shader {
    let shader = gl.create_shader(kind).expect("create_shader");
    gl.shader_source(shader, src);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        panic!("shader compile error: {}", gl.get_shader_info_log(shader));
    }
    shader
}
