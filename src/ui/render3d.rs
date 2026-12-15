use crate::scene3d::MeshData;
use eframe::glow::{self, HasContext};
use glam::{Mat3, Mat4, Vec3};
use std::sync::Arc;

pub const MAX_LIGHTS: usize = 32;

#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec3,
    pub dir: Vec3,
    pub color: Vec3,
    pub cos: f32,
}

#[derive(Clone, Copy)]
pub struct Beam {
    pub pos: Vec3,
    pub dir: Vec3,
    pub color: Vec3,
    pub angle: f32,
    pub length: f32,
}

#[derive(Clone, Copy)]
pub struct Body {
    pub m: Mat4,
    pub tint: Vec3,
    pub unlit: bool,
}

#[derive(Clone, Default)]
pub struct Frame {
    pub view_proj: Mat4,
    pub cam: Vec3,
    pub model: Mat4,
    pub brightness: f32,
    pub lights: Vec<Light>,
    pub beams: Vec<Beam>,
    pub bodies: Vec<Body>,
    pub floor: bool,
    pub haze: f32,
}

struct Gpu {
    vao: glow::VertexArray,
    bufs: Vec<glow::Buffer>,
    count: i32,
    mode: u32,
}

impl Gpu {
    unsafe fn new(gl: &glow::Context, pos: &[[f32; 3]], col: &[[u8; 4]], idx: &[u32], mode: u32) -> Result<Gpu, String> {
        let vao = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(vao));
        let pb = gl.create_buffer()?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(pb));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes_of(pos), glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 12, 0);
        let cb = gl.create_buffer()?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(cb));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes_of(col), glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 4, glow::UNSIGNED_BYTE, true, 4, 0);
        let ib = gl.create_buffer()?;
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes_of(idx), glow::STATIC_DRAW);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        Ok(Gpu { vao, bufs: vec![pb, cb, ib], count: idx.len() as i32, mode })
    }

    unsafe fn draw(&self, gl: &glow::Context) {
        gl.bind_vertex_array(Some(self.vao));
        gl.draw_elements(self.mode, self.count, glow::UNSIGNED_INT, 0);
    }

    unsafe fn free(&self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        for b in &self.bufs {
            gl.delete_buffer(*b);
        }
    }
}

fn bytes_of<T>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

#[derive(Default)]
pub struct Renderer {
    mesh_prog: Option<glow::Program>,
    beam_prog: Option<glow::Program>,
    model: Option<Gpu>,
    floor: Option<Gpu>,
    grid: Option<Gpu>,
    cube: Option<Gpu>,
    cone: Option<Gpu>,
    upload: Option<Arc<MeshData>>,
    clear_model: bool,
    pub error: Option<String>,
    ready: bool,
}

const MESH_VS: &str = r#"
in vec3 a_pos;
in vec4 a_col;
uniform mat4 u_vp;
uniform mat4 u_model;
out vec3 v_world;
out vec4 v_col;
void main() {
    vec4 w = u_model * vec4(a_pos, 1.0);
    v_world = w.xyz;
    v_col = a_col;
    gl_Position = u_vp * w;
}
"#;

const MESH_FS: &str = r#"
in vec3 v_world;
in vec4 v_col;
out vec4 o_col;
uniform vec3 u_cam;
uniform vec3 u_tint;
uniform float u_bright;
uniform int u_unlit;
uniform int u_count;
uniform vec3 u_lpos[32];
uniform vec3 u_ldir[32];
uniform vec3 u_lcol[32];
uniform float u_lcos[32];
void main() {
    vec3 base = v_col.rgb * u_tint;
    if (u_unlit == 1) {
        o_col = vec4(base, 1.0);
        return;
    }
    vec3 n = normalize(cross(dFdx(v_world), dFdy(v_world)));
    vec3 vdir = normalize(u_cam - v_world);
    if (dot(n, vdir) < 0.0) n = -n;
    float amb = (0.16 + 0.10 * max(n.y, 0.0) + 0.05 * max(dot(n, vdir), 0.0)) * u_bright;
    vec3 col = base * amb;
    for (int i = 0; i < 32; i++) {
        if (i >= u_count) break;
        vec3 L = u_lpos[i] - v_world;
        float d = max(length(L), 0.05);
        vec3 l = L / d;
        float cs = dot(-l, u_ldir[i]);
        float spot = smoothstep(u_lcos[i], mix(u_lcos[i], 1.0, 0.35), cs);
        if (spot <= 0.0) continue;
        float diff = max(dot(n, l), 0.0);
        col += base * u_lcol[i] * spot * diff * (9.0 / (1.0 + 0.06 * d * d));
    }
    o_col = vec4(vec3(1.0) - exp(-col * 1.3), 1.0);
}
"#;

const BEAM_VS: &str = r#"
in vec3 a_pos;
in vec4 a_col;
uniform mat4 u_vp;
uniform mat4 u_model;
uniform mat3 u_nrm;
out vec3 v_local;
out vec3 v_world;
out vec3 v_n;
void main() {
    vec4 w = u_model * vec4(a_pos, 1.0);
    v_local = a_pos;
    v_world = w.xyz;
    vec3 n = vec3(a_pos.x, a_pos.y, -1.0);
    v_n = u_nrm * n;
    gl_Position = u_vp * w;
}
"#;

const BEAM_FS: &str = r#"
in vec3 v_local;
in vec3 v_world;
in vec3 v_n;
out vec4 o_col;
uniform vec3 u_cam;
uniform vec3 u_col;
uniform float u_alpha;
void main() {
    float t = clamp(v_local.z, 0.0, 1.0);
    vec3 V = normalize(u_cam - v_world);
    float f = abs(dot(normalize(v_n), V));
    float a = u_alpha * pow(1.0 - t, 1.4) * pow(f, 1.6);
    o_col = vec4(u_col * a, a);
}
"#;

unsafe fn compile(gl: &glow::Context, header: &str, vs: &str, fs: &str) -> Result<glow::Program, String> {
    let prog = gl.create_program()?;
    let mut shaders = Vec::new();
    for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
        let sh = gl.create_shader(kind)?;
        gl.shader_source(sh, &format!("{header}\n{src}"));
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            return Err(gl.get_shader_info_log(sh));
        }
        gl.attach_shader(prog, sh);
        shaders.push(sh);
    }
    gl.bind_attrib_location(prog, 0, "a_pos");
    gl.bind_attrib_location(prog, 1, "a_col");
    gl.link_program(prog);
    if !gl.get_program_link_status(prog) {
        return Err(gl.get_program_info_log(prog));
    }
    for sh in shaders {
        gl.detach_shader(prog, sh);
        gl.delete_shader(sh);
    }
    Ok(prog)
}

fn cube() -> (Vec<[f32; 3]>, Vec<[u8; 4]>, Vec<u32>) {
    let mut p = Vec::new();
    let mut idx = Vec::new();
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    ];
    for (n, a, b) in faces {
        let (n, a, b) = (Vec3::from(n) * 0.5, Vec3::from(a) * 0.5, Vec3::from(b) * 0.5);
        let base = p.len() as u32;
        for c in [n - a - b, n + a - b, n + a + b, n - a + b] {
            p.push(c.to_array());
        }
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let c = vec![[255u8; 4]; p.len()];
    (p, c, idx)
}

fn cone() -> (Vec<[f32; 3]>, Vec<[u8; 4]>, Vec<u32>) {
    let seg = 40;
    let mut p = vec![[0.0, 0.0, 0.0]];
    let mut idx = Vec::new();
    for i in 0..seg {
        let a = std::f32::consts::TAU * i as f32 / seg as f32;
        p.push([a.cos(), a.sin(), 1.0]);
    }
    for i in 0..seg {
        let a = 1 + i;
        let b = 1 + (i + 1) % seg;
        idx.extend_from_slice(&[0, a as u32, b as u32]);
    }
    let c = vec![[255u8; 4]; p.len()];
    (p, c, idx)
}

impl Renderer {
    pub fn set_mesh(&mut self, mesh: Option<Arc<MeshData>>) {
        match mesh {
            Some(m) => self.upload = Some(m),
            None => self.clear_model = true,
        }
    }

    unsafe fn init(&mut self, gl: &glow::Context, header: &str) -> Result<(), String> {
        self.mesh_prog = Some(compile(gl, header, MESH_VS, MESH_FS)?);
        self.beam_prog = Some(compile(gl, header, BEAM_VS, BEAM_FS)?);
        let (p, c, i) = cube();
        self.cube = Some(Gpu::new(gl, &p, &c, &i, glow::TRIANGLES)?);
        let (p, c, i) = cone();
        self.cone = Some(Gpu::new(gl, &p, &c, &i, glow::TRIANGLES)?);
        let s = 60.0;
        let fp = [[-s, 0.0, -s], [s, 0.0, -s], [s, 0.0, s], [-s, 0.0, s]];
        self.floor = Some(Gpu::new(gl, &fp, &[[46, 46, 52, 255]; 4], &[0, 2, 1, 0, 3, 2], glow::TRIANGLES)?);
        let mut gp = Vec::new();
        let mut gc = Vec::new();
        let mut gi = Vec::new();
        for k in -30..=30 {
            let v = k as f32;
            let col = if k == 0 {
                [90, 90, 104, 255]
            } else if k % 5 == 0 {
                [66, 66, 74, 255]
            } else {
                [54, 54, 60, 255]
            };
            for (a, b) in [([v, 0.002, -30.0], [v, 0.002, 30.0]), ([-30.0, 0.002, v], [30.0, 0.002, v])] {
                gi.push(gp.len() as u32);
                gp.push(a);
                gc.push(col);
                gi.push(gp.len() as u32);
                gp.push(b);
                gc.push(col);
            }
        }
        self.grid = Some(Gpu::new(gl, &gp, &gc, &gi, glow::LINES)?);
        Ok(())
    }

    pub fn paint(&mut self, gl: &glow::Context, header: &str, f: &Frame) {
        unsafe {
            if !self.ready && self.error.is_none() {
                match self.init(gl, header) {
                    Ok(()) => self.ready = true,
                    Err(e) => self.error = Some(e),
                }
            }
            if !self.ready {
                return;
            }
            if self.clear_model {
                self.clear_model = false;
                if let Some(m) = self.model.take() {
                    m.free(gl);
                }
            }
            if let Some(m) = self.upload.take() {
                if let Some(old) = self.model.take() {
                    old.free(gl);
                }
                match Gpu::new(gl, &m.positions, &m.colors, &m.indices, glow::TRIANGLES) {
                    Ok(g) => self.model = Some(g),
                    Err(e) => self.error = Some(e),
                }
            }
            gl.clear_color(0.035, 0.035, 0.045, 1.0);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            let mp = self.mesh_prog.unwrap();
            gl.use_program(Some(mp));
            let loc = |n: &str| gl.get_uniform_location(mp, n);
            gl.uniform_matrix_4_f32_slice(loc("u_vp").as_ref(), false, &f.view_proj.to_cols_array());
            gl.uniform_3_f32(loc("u_cam").as_ref(), f.cam.x, f.cam.y, f.cam.z);
            let n = f.lights.len().min(MAX_LIGHTS);
            let mut lp = Vec::with_capacity(n * 3);
            let mut ld = Vec::with_capacity(n * 3);
            let mut lc = Vec::with_capacity(n * 3);
            let mut lcos = Vec::with_capacity(n);
            for l in &f.lights[..n] {
                lp.extend_from_slice(&l.pos.to_array());
                ld.extend_from_slice(&l.dir.to_array());
                lc.extend_from_slice(&l.color.to_array());
                lcos.push(l.cos);
            }
            gl.uniform_1_i32(loc("u_count").as_ref(), n as i32);
            if n > 0 {
                gl.uniform_3_f32_slice(loc("u_lpos").as_ref(), &lp);
                gl.uniform_3_f32_slice(loc("u_ldir").as_ref(), &ld);
                gl.uniform_3_f32_slice(loc("u_lcol").as_ref(), &lc);
                gl.uniform_1_f32_slice(loc("u_lcos").as_ref(), &lcos);
            }
            let set = |m: &Mat4, tint: Vec3, unlit: bool, bright: f32| {
                gl.uniform_matrix_4_f32_slice(loc("u_model").as_ref(), false, &m.to_cols_array());
                gl.uniform_3_f32(loc("u_tint").as_ref(), tint.x, tint.y, tint.z);
                gl.uniform_1_i32(loc("u_unlit").as_ref(), unlit as i32);
                gl.uniform_1_f32(loc("u_bright").as_ref(), bright);
            };
            if f.floor {
                set(&Mat4::IDENTITY, Vec3::ONE, false, 1.0);
                if let Some(fl) = &self.floor {
                    gl.enable(glow::POLYGON_OFFSET_FILL);
                    gl.polygon_offset(1.0, 1.0);
                    fl.draw(gl);
                    gl.disable(glow::POLYGON_OFFSET_FILL);
                }
                set(&Mat4::IDENTITY, Vec3::ONE, true, 1.0);
                if let Some(g) = &self.grid {
                    g.draw(gl);
                }
            }
            if let Some(m) = &self.model {
                set(&f.model, Vec3::ONE, false, f.brightness);
                m.draw(gl);
            }
            if let Some(c) = &self.cube {
                for b in &f.bodies {
                    set(&b.m, b.tint, b.unlit, 1.0);
                    c.draw(gl);
                }
            }
            if !f.beams.is_empty() {
                if let (Some(bp), Some(cone)) = (self.beam_prog, &self.cone) {
                    gl.use_program(Some(bp));
                    let bl = |n: &str| gl.get_uniform_location(bp, n);
                    gl.uniform_matrix_4_f32_slice(bl("u_vp").as_ref(), false, &f.view_proj.to_cols_array());
                    gl.uniform_3_f32(bl("u_cam").as_ref(), f.cam.x, f.cam.y, f.cam.z);
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::ONE, glow::ONE);
                    gl.depth_mask(false);
                    let (um, un, uc, ua) = (bl("u_model"), bl("u_nrm"), bl("u_col"), bl("u_alpha"));
                    for b in &f.beams {
                        let r = (b.angle.to_radians() * 0.5).tan() * b.length;
                        let rot = Mat4::from_quat(glam::Quat::from_rotation_arc(Vec3::Z, b.dir.normalize_or(Vec3::NEG_Y)));
                        let m = Mat4::from_translation(b.pos) * rot * Mat4::from_scale(Vec3::new(r.max(0.01), r.max(0.01), b.length));
                        let nrm = Mat3::from_mat4(m).inverse().transpose();
                        gl.uniform_matrix_4_f32_slice(um.as_ref(), false, &m.to_cols_array());
                        gl.uniform_matrix_3_f32_slice(un.as_ref(), false, &nrm.to_cols_array());
                        gl.uniform_3_f32(uc.as_ref(), b.color.x, b.color.y, b.color.z);
                        gl.uniform_1_f32(ua.as_ref(), 0.55 * f.haze);
                        cone.draw(gl);
                    }
                    gl.depth_mask(true);
                }
            }
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
        }
    }
}
