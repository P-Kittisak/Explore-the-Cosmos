//! ตัววาด: รับ `Frame` แล้ววาดด้วย WebGL2

mod shaders;

use glam::{Mat3, Mat4, Vec2, Vec3, vec2};
use glow::HasContext;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use te_scenes::cloud::CloudKind;
use te_scenes::frame::{Backdrop, Frame, Mat, Rgb, RingKind, Sphere, Vertex};
use wasm_bindgen::{JsCast, prelude::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext};

type Gl = Rc<glow::Context>;

struct Program {
    id: glow::Program,
    at: RefCell<HashMap<&'static str, Option<glow::UniformLocation>>>,
}

struct Texture {
    id: glow::Texture,
    ready: Rc<Cell<bool>>,
}

#[derive(Clone, Copy)]
struct Mesh {
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
}

/// มุมมองของกล้องในเฟรมนี้
pub struct View {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    /// แทนเจนต์ของครึ่งมุมมองแนวนอนและแนวตั้ง
    pub tan: Vec2,
    /// เลื่อนศูนย์กลางภาพ (พิกัด -1..1) หลบแผงเนื้อหา
    pub shift: Vec2,
    pub vp: Mat4,
    /// ท้องฟ้าขยายน้อยกว่าวัตถุตอนซูม เหมือนเลนส์ที่ค่อยๆ แคบลง
    pub sky: f32,
}

impl View {
    pub fn new(eye: Vec3, target: Vec3, up_hint: Vec3, tan: Vec2, shift: Vec2, dist: f32, sky: f32) -> Self {
        let fwd = (target - eye).normalize_or(-Vec3::Z);
        let right = fwd.cross(up_hint).normalize_or(Vec3::X);
        let up = right.cross(fwd);
        let (near, far) = ((dist * 0.02).max(0.004), dist * 60.0 + 200.0);
        let view = Mat4::from_cols(
            glam::vec4(right.x, up.x, -fwd.x, 0.0),
            glam::vec4(right.y, up.y, -fwd.y, 0.0),
            glam::vec4(right.z, up.z, -fwd.z, 0.0),
            glam::vec4(-right.dot(eye), -up.dot(eye), fwd.dot(eye), 1.0),
        );
        let proj = Mat4::from_cols(
            glam::vec4(1.0 / tan.x, 0.0, 0.0, 0.0),
            glam::vec4(0.0, 1.0 / tan.y, 0.0, 0.0),
            glam::vec4(-shift.x, -shift.y, (far + near) / (near - far), -1.0),
            glam::vec4(0.0, 0.0, 2.0 * far * near / (near - far), 0.0),
        );
        Self { eye, right, up, fwd, tan, shift, vp: proj * view, sky }
    }

    /// ตำแหน่งบนจอ -1..1 หรือ None ถ้าอยู่หลังกล้อง
    pub fn project(&self, p: Vec3) -> Option<Vec2> {
        let q = self.vp * p.extend(1.0);
        (q.w > 0.001).then(|| vec2(q.x / q.w, q.y / q.w))
    }
}

pub struct Renderer {
    gl: Gl,
    base: String,
    sphere_mesh: Mesh,
    empty: glow::VertexArray,
    sky: Program,
    hole: Program,
    sphere: Program,
    air: Program,
    dot: Program,
    line: Program,
    tri: Program,
    ring: Program,
    dots: Mesh,
    lines: Mesh,
    tris: Mesh,
    stars: Program,
    star_mesh: Rc<Cell<Option<Mesh>>>,
    /// จอใหญ่พอและการ์ดจอรับภาพ 4096 จุดได้
    fine: bool,
    clouds: HashMap<String, Mesh>,
    textures: HashMap<&'static str, Texture>,
    blank: glow::Texture,
    aniso: f32,
    data: Vec<f32>,
}

fn bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 ไม่มีช่องว่างในหน่วยความจำ และ u8 จัดแนวได้ทุกตำแหน่ง
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

impl Renderer {
    /// คืน Err พร้อมเหตุผลถ้าเบราว์เซอร์ไม่มี WebGL2 หรือคอมไพล์ shader ไม่ผ่าน
    pub fn new(canvas: &HtmlCanvasElement, base: &str) -> Result<Self, String> {
        let options = js_sys::Object::new();
        for (k, v) in [("antialias", true), ("alpha", false)] {
            let _ = js_sys::Reflect::set(&options, &k.into(), &v.into());
        }
        let _ = js_sys::Reflect::set(&options, &"powerPreference".into(), &"high-performance".into());
        let raw = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<WebGl2RenderingContext>().ok())
            .ok_or("เบราว์เซอร์นี้ไม่รองรับ WebGL2")?;
        let gl = Rc::new(glow::Context::from_webgl2_context(raw));
        use shaders::*;
        // SAFETY: เรียก WebGL ผ่าน context ที่เพิ่งสร้าง ทุก object เป็นของ context นี้
        unsafe {
            let aniso = if gl.supported_extensions().contains("EXT_texture_filter_anisotropic") {
                gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).min(8.0)
            } else {
                0.0
            };
            let blank = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(blank));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                1,
                1,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&[0, 0, 0, 255])),
            );
            Ok(Self {
                sphere_mesh: sphere_mesh(&gl)?,
                empty: gl.create_vertex_array()?,
                sky: program(&gl, &[FULL_VS], &[NOISE, STARFIELD, SKY_FS])?,
                hole: program(&gl, &[FULL_VS], &[NOISE, STARFIELD, HOLE_FS])?,
                sphere: program(&gl, &[NOISE, SPHERE_VS], &[NOISE, SPHERE_FS])?,
                air: program(&gl, &[NOISE, SPHERE_VS], &[AIR_FS])?,
                dot: program(&gl, &[DOT_VS], &[DOT_FS])?,
                line: program(&gl, &[LINE_VS], &[LINE_FS])?,
                tri: program(&gl, &[TRI_VS], &[TRI_FS])?,
                ring: program(&gl, &[RING_VS], &[NOISE, RING_FS])?,
                dots: stream(&gl, &[4, 4, 1], true)?,
                lines: stream(&gl, &[3, 3, 4, 4, 1], true)?,
                tris: stream(&gl, &[3, 3, 4], false)?,
                stars: program(&gl, &[STAR_VS], &[STAR_FS])?,
                star_mesh: load_stars(&gl, base),
                fine: gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) >= 4096
                    && canvas.client_width().min(canvas.client_height()) >= 520,
                clouds: HashMap::new(),
                textures: HashMap::new(),
                blank,
                aniso,
                data: Vec::new(),
                base: base.to_string(),
                gl,
            })
        }
    }

    /// ทิ้งกลุ่มจุดของฉากก่อนหน้า
    pub fn forget_clouds(&mut self) {
        for (_, m) in self.clouds.drain() {
            // SAFETY: ลบ object ที่สร้างจาก context นี้และไม่ได้ใช้แล้ว
            unsafe {
                self.gl.delete_vertex_array(m.vao);
                self.gl.delete_buffer(m.buffer);
            }
        }
        // ภาพ 4K กินหน่วยความจำการ์ดจอภาพละราว 40 MB จึงไม่เก็บข้ามฉาก
        self.textures.retain(|name, t| {
            let keep = !name.ends_with("-4k") || *name == "milkyway-4k" || !t.ready.get();
            if !keep {
                // SAFETY: เหมือนด้านบน
                unsafe { self.gl.delete_texture(t.id) };
            }
            keep
        });
    }

    pub fn draw(&mut self, f: &Frame, v: &View, size: (i32, i32), time: f32, quality: f32) {
        let gl = self.gl.clone();
        self.texture("milkyway");
        let sky = self.sharpen("milkyway", true);
        let per_unit = size.1 as f32 / (2.0 * v.tan.y);
        for s in &f.spheres {
            // ภาพ 2048 จุดพอดีเมื่อรัศมีบนจอราว 330 พิกเซล ใหญ่กว่านั้นจึงขอภาพละเอียด
            let big = s.scale.max_element() * per_unit / (v.eye - s.pos).length().max(0.01) > 260.0;
            let names: &[&'static str] = match s.mat {
                Mat::Tex { name, .. } | Mat::Clouds(name) => &[name],
                Mat::Earth => &["earth", "earth-night"],
                _ => &[],
            };
            for name in names {
                self.texture(name);
                self.sharpen(name, big);
            }
        }
        if f.rings.iter().any(|r| r.kind == RingKind::Saturn) {
            self.texture("saturn-ring");
        }
        // SAFETY: ทุก object ที่ผูกเป็นของ context นี้ และขนาดข้อมูลตรงกับที่ประกาศไว้ตอนสร้าง
        unsafe {
            gl.viewport(0, 0, size.0, size.1);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.depth_mask(true);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);

            gl.bind_vertex_array(Some(self.empty));
            let p = if matches!(f.backdrop, Backdrop::Hole { .. }) { &self.hole } else { &self.sky };
            gl.use_program(Some(p.id));
            p.vec3(&gl, "uRight", v.right);
            p.vec3(&gl, "uUp", v.up);
            p.vec3(&gl, "uFwd", v.fwd);
            p.vec2(&gl, "uTan", if matches!(f.backdrop, Backdrop::Stars(_)) { v.tan * v.sky } else { v.tan });
            p.vec2(&gl, "uShift", v.shift);
            bind(&gl, 0, sky.0);
            p.int(&gl, "uSky", 0);
            p.mat3(&gl, "uEqu", te_scenes::starmap::to_equatorial());
            match f.backdrop {
                Backdrop::Stars(b) => {
                    p.float(&gl, "uBright", b);
                    p.float(&gl, "uPixel", v.sky / per_unit);
                    p.float(&gl, "uExpose", 1.0 / (v.sky * v.sky));
                    // รัศมีเชิงมุมของดวงอาทิตย์ที่ 1 au คือ 0.00465 เรเดียน
                    let d = f.light.normalize_or(Vec3::Y);
                    p.vec4(&gl, "uSun", [d.x, d.y, d.z, f.sun_au.map_or(0.0, |au| 0.00465 / au)]);
                }
                Backdrop::Hole { disk, beaming, source, mass } => {
                    p.vec3(&gl, "uEye", v.eye);
                    p.float(&gl, "uPixel", 1.3 / per_unit);
                    p.float(&gl, "uExpose", 2.6);
                    p.float(&gl, "uTime", time);
                    p.float(&gl, "uDisk", disk);
                    p.float(&gl, "uBeam", beaming as u8 as f32);
                    p.float(&gl, "uHasSource", source.is_some() as u8 as f32);
                    p.vec3(&gl, "uSource", source.unwrap_or(-Vec3::Z));
                    p.float(&gl, "uMass", mass);
                    p.int(&gl, "uSteps", (110.0 + 130.0 * quality) as i32);
                }
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            if let (Backdrop::Stars(b), Some(mesh)) = (f.backdrop, self.star_mesh.get()) {
                let p = &self.stars;
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE);
                gl.use_program(Some(p.id));
                p.vec3(&gl, "uRight", v.right);
                p.vec3(&gl, "uUp", v.up);
                p.vec3(&gl, "uFwd", v.fwd);
                p.vec2(&gl, "uTan", v.tan * v.sky);
                p.vec2(&gl, "uShift", v.shift);
                p.float(&gl, "uBright", b);
                p.float(&gl, "uPx", (per_unit / 1250.0).clamp(0.7, 2.6));
                // ซูมเข้าเก็บแสงได้มากขึ้น ดาวที่จางกว่าจึงโผล่ออกมา
                p.float(&gl, "uLimit", 5.4 - 5.0 * v.sky.log10());
                gl.bind_vertex_array(Some(mesh.vao));
                gl.draw_arrays(glow::POINTS, 0, mesh.count);
                gl.disable(glow::BLEND);
            }

            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            self.spheres(f, v, time);

            // ผิวทึบก่อน แล้วค่อยผิวโปร่ง
            self.triangles(f, v, true);
            gl.enable(glow::BLEND);
            gl.depth_mask(false);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.veils(f, v, time);
            self.triangles(f, v, false);

            gl.blend_func(glow::ONE, glow::ONE);
            self.point_clouds(f, v, size);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.draw_rings(f, v, time);
            self.draw_lines(f, v, size);
            gl.blend_func(glow::ONE, glow::ONE);
            self.airs(f, v);
            self.draw_dots(f, v, size);
            gl.depth_mask(true);
            gl.bind_vertex_array(None);
        }
    }

    unsafe fn sphere_uniforms(&self, p: &Program, s: &Sphere, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        p.mat4(gl, "uVP", v.vp);
        p.vec3(gl, "uPos", s.pos);
        p.vec3(gl, "uScale", s.scale);
        p.mat3(gl, "uRot", Mat3::from_quat(s.rot));
        p.float(gl, "uLumpy", s.lumpy);
        p.float(gl, "uSeed", s.seed);
        p.float(gl, "uGrow", 1.0);
        p.vec3(gl, "uEye", v.eye);
        p.vec3(gl, "uLight", s.lit_from.unwrap_or(f.light));
        p.float(gl, "uAmbient", f.ambient);
        p.float(gl, "uTime", time);
        p.vec4(gl, "uShade", s.shade.map_or([0.0; 4], |q| q.to_array()));
        let (c, h) = s.air.unwrap_or(([0.0; 3], 0.0));
        p.vec4(gl, "uAir", [c[0], c[1], c[2], h]);
        p.float(gl, "uCut", s.cut as u8 as f32);
        p.float(gl, "uHasRing", s.ring.is_some() as u8 as f32);
        let r = s.ring.unwrap_or((0.0, 0.0));
        p.vec2(gl, "uRing", vec2(r.0, r.1));
        let set = |kind: i32, c1: Rgb, c2: Rgb, alpha: f32| {
            p.int(gl, "uKind", kind);
            p.vec3(gl, "uC1", c1.into());
            p.vec3(gl, "uC2", c2.into());
            p.float(gl, "uAlpha", alpha);
        };
        let none = [0.0; 3];
        let mut tex = (self.blank, false);
        let mut tex2 = self.blank;
        match s.mat {
            Mat::Flat(c) => set(0, c, none, 1.0),
            Mat::Glow(c) => set(10, c, none, 1.0),
            Mat::Tex { name, tint, lon0 } => {
                // ระหว่างรอโหลดภาพ ใช้สีเทาอมสีของดาว
                set(1, tint, tint.map(|v| v * 0.35), 1.0);
                p.float(gl, "uLon0", lon0.to_radians());
                tex = self.loaded(name);
            }
            Mat::Earth => {
                set(7, none, none, 1.0);
                p.float(gl, "uLon0", -std::f32::consts::PI);
                tex = self.loaded("earth");
                tex2 = self.loaded("earth-night").0;
            }
            Mat::Clouds(name) => {
                let solid = if name == "earth-clouds" { 0.0 } else { 1.0 };
                set(8, none, [solid; 3], 1.0);
                p.float(gl, "uLon0", -std::f32::consts::PI);
                tex = self.loaded(name);
            }
            Mat::Rock(a, b) => set(2, a, b, 1.0),
            Mat::Ice(a, b) => set(3, a, b, 1.0),
            Mat::Gas(a, b) => set(4, a, b, 1.0),
            Mat::Star(c, spots) => set(5, c, [spots, 0.0, 0.0], 1.0),
            Mat::Lava(c) => set(9, c, none, 1.0),
            Mat::Ghost(c, a) => set(6, c, none, a),
            Mat::Cmb => set(11, none, none, 1.0),
        }
        p.float(gl, "uHasTex", tex.1 as u8 as f32);
        let grain = match s.mat {
            Mat::Tex { name: "jupiter" | "saturn" | "uranus" | "neptune" | "venus-atmo", .. } => 2,
            Mat::Tex { .. } | Mat::Earth => 1,
            _ => 0,
        };
        p.int(gl, "uGrain", grain);
        p.int(gl, "uTex", 0);
        p.int(gl, "uTex2", 1);
        // SAFETY: ผูก texture ของ context นี้
        unsafe {
            bind(gl, 1, tex2);
            bind(gl, 0, tex.0);
        }
    }

    unsafe fn spheres(&self, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(self.sphere.id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            for s in f.spheres.iter().filter(|s| !is_veil(s)) {
                self.sphere_uniforms(&self.sphere, s, f, v, time);
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
        }
    }

    /// ชั้นเมฆและเปลือกโปร่ง
    unsafe fn veils(&self, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(self.sphere.id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            gl.enable(glow::CULL_FACE);
            for s in f.spheres.iter().filter(|s| is_veil(s)) {
                let ghost = matches!(s.mat, Mat::Ghost(..));
                let inside = ((v.eye - s.pos) / s.scale).length() < 1.0;
                gl.cull_face(if inside { glow::FRONT } else { glow::BACK });
                gl.blend_func(glow::ONE, if ghost { glow::ONE } else { glow::ONE_MINUS_SRC_ALPHA });
                self.sphere_uniforms(&self.sphere, s, f, v, time);
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.disable(glow::CULL_FACE);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
    }

    unsafe fn airs(&self, f: &Frame, v: &View) {
        let gl = &self.gl;
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(self.air.id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            for s in &f.spheres {
                let Some((c, h)) = s.air else { continue };
                let p = &self.air;
                p.mat4(gl, "uVP", v.vp);
                p.vec3(gl, "uPos", s.pos);
                p.vec3(gl, "uScale", s.scale);
                p.mat3(gl, "uRot", Mat3::from_quat(s.rot));
                p.float(gl, "uLumpy", 0.0);
                p.float(gl, "uGrow", 1.0 + h * 3.2);
                p.vec3(gl, "uEye", v.eye);
                p.vec3(gl, "uLight", s.lit_from.unwrap_or(f.light));
                p.vec4(gl, "uAir", [c[0], c[1], c[2], h]);
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.disable(glow::CULL_FACE);
        }
    }

    unsafe fn triangles(&mut self, f: &Frame, v: &View, solid: bool) {
        self.data.clear();
        let opaque = |t: &[Vertex]| t.iter().all(|v| v.color[3] > 0.995);
        for t in f.tris.as_chunks::<3>().0.iter().filter(|t| opaque(t.as_slice()) == solid) {
            for q in t {
                self.data.extend(q.pos.to_array());
                self.data.extend(q.normal.to_array());
                self.data.extend(q.color);
            }
        }
        if self.data.is_empty() {
            return;
        }
        let gl = &self.gl;
        let p = &self.tri;
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(p.id));
            p.mat4(gl, "uVP", v.vp);
            p.vec3(gl, "uLight", f.light);
            p.vec3(gl, "uEye", v.eye);
            p.float(gl, "uAmbient", f.ambient);
            upload(gl, &self.tris, &self.data);
            gl.draw_arrays(glow::TRIANGLES, 0, (self.data.len() / 10) as i32);
        }
    }

    unsafe fn dot_uniforms(&self, v: &View, size: (i32, i32)) {
        let (gl, p) = (&self.gl, &self.dot);
        // SAFETY: ดู `draw`
        unsafe { gl.use_program(Some(p.id)) };
        p.mat4(gl, "uVP", v.vp);
        p.vec3(gl, "uRight", v.right);
        p.vec3(gl, "uUp", v.up);
        p.vec3(gl, "uEye", v.eye);
        p.float(gl, "uPx", v.tan.y * 2.0 / size.1 as f32);
    }

    unsafe fn point_clouds(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        for c in &f.clouds {
            let key = c.kind.key();
            if !self.clouds.contains_key(&key)
                && let Some(mesh) = self.build_cloud(&c.kind)
            {
                self.clouds.insert(key.clone(), mesh);
            }
            let Some(mesh) = self.clouds.get(&key) else { continue };
            let (gl, p) = (&self.gl, &self.dot);
            // SAFETY: ดู `draw`
            unsafe {
                self.dot_uniforms(v, size);
                p.mat4(gl, "uModel", c.model);
                let scale = c.model.to_scale_rotation_translation().0;
                p.float(gl, "uScaleK", (scale.x + scale.y + scale.z) / 3.0);
                p.float(gl, "uAlpha", c.alpha);
                p.float(gl, "uTime", c.time);
                gl.bind_vertex_array(Some(mesh.vao));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, mesh.count);
            }
        }
    }

    fn build_cloud(&self, kind: &CloudKind) -> Option<Mesh> {
        let pts = kind.generate();
        let mut data = Vec::with_capacity(pts.len() * 9);
        for p in &pts {
            data.extend([p.pos.x, p.pos.y, p.pos.z, p.size]);
            data.extend(p.color);
            data.push(p.spin);
        }
        // SAFETY: ดู `draw`
        unsafe {
            let mut mesh = stream(&self.gl, &[4, 4, 1], true).ok()?;
            upload(&self.gl, &mesh, &data);
            mesh.count = pts.len() as i32;
            Some(mesh)
        }
    }

    unsafe fn draw_dots(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        if f.dots.is_empty() {
            return;
        }
        self.data.clear();
        for d in &f.dots {
            self.data.extend([d.pos.x, d.pos.y, d.pos.z, d.size]);
            self.data.extend(d.color);
            self.data.push(0.0);
        }
        let (gl, p) = (&self.gl, &self.dot);
        // SAFETY: ดู `draw`
        unsafe {
            self.dot_uniforms(v, size);
            p.mat4(gl, "uModel", Mat4::IDENTITY);
            p.float(gl, "uScaleK", 1.0);
            p.float(gl, "uAlpha", 1.0);
            p.float(gl, "uTime", 0.0);
            upload(gl, &self.dots, &self.data);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, f.dots.len() as i32);
        }
    }

    unsafe fn draw_lines(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        if f.lines.is_empty() {
            return;
        }
        self.data.clear();
        // ความหนาเส้นกำหนดที่จอสูงราว 900 จุด
        let k = (size.1 as f32 / 900.0).clamp(0.8, 2.4);
        for l in &f.lines {
            self.data.extend(l.a.to_array());
            self.data.extend(l.b.to_array());
            self.data.extend(l.ca);
            self.data.extend(l.cb);
            self.data.push(l.width * k);
        }
        let (gl, p) = (&self.gl, &self.line);
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(p.id));
            p.mat4(gl, "uVP", v.vp);
            p.vec2(gl, "uView", vec2(size.0 as f32, size.1 as f32));
            upload(gl, &self.lines, &self.data);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, f.lines.len() as i32);
        }
    }

    unsafe fn draw_rings(&self, f: &Frame, v: &View, time: f32) {
        let (gl, p) = (&self.gl, &self.ring);
        // SAFETY: ดู `draw`
        unsafe {
            gl.use_program(Some(p.id));
            gl.bind_vertex_array(Some(self.empty));
            p.mat4(gl, "uVP", v.vp);
            p.vec3(gl, "uLight", f.light);
            p.vec3(gl, "uEye", v.eye);
            p.float(gl, "uTime", time);
            p.int(gl, "uTex", 0);
            let tex = self.loaded("saturn-ring");
            bind(gl, 0, tex.0);
            p.float(gl, "uHasTex", tex.1 as u8 as f32);
            for r in &f.rings {
                let (kind, c) = match r.kind {
                    RingKind::Saturn => (0, [1.0; 3]),
                    RingKind::Thin(c) => (1, c),
                    RingKind::Hot(c) => (2, c),
                    RingKind::Dust(c) => (3, c),
                    RingKind::Zone(c) => (4, c),
                };
                p.int(gl, "uKind", kind);
                p.vec3(gl, "uC1", c.into());
                p.vec3(gl, "uPos", r.pos);
                p.mat3(gl, "uRot", Mat3::from_quat(r.rot));
                p.float(gl, "uInner", r.inner);
                p.float(gl, "uOuter", r.outer);
                p.float(gl, "uAlpha", r.alpha);
                p.float(gl, "uPlanet", r.planet_r);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
        }
    }

    /// ภาพที่ชัดที่สุดเท่าที่โหลดเสร็จแล้ว
    fn loaded(&self, name: &str) -> (glow::Texture, bool) {
        let fine = FINE.iter().find(|f| f.0 == name).and_then(|f| self.textures.get(f.1));
        fine.filter(|t| t.ready.get())
            .or_else(|| self.textures.get(name))
            .filter(|t| t.ready.get())
            .map_or((self.blank, false), |t| (t.id, true))
    }

    /// ขอภาพ 4K ต่อจากภาพปกติที่โหลดเสร็จแล้ว
    fn sharpen(&mut self, name: &'static str, want: bool) -> (glow::Texture, bool) {
        if want
            && self.fine
            && self.textures.get(name).is_some_and(|t| t.ready.get())
            && let Some((_, hi)) = FINE.iter().find(|f| f.0 == name)
        {
            self.texture(hi);
        }
        self.loaded(name)
    }

    /// เริ่มโหลดภาพเมื่อถูกใช้ครั้งแรก ระหว่างรอใช้ภาพดำ
    fn texture(&mut self, name: &'static str) -> (glow::Texture, bool) {
        if !self.textures.contains_key(name)
            && let Some(t) = self.start_loading(name)
        {
            self.textures.insert(name, t);
        }
        self.loaded(name)
    }

    fn start_loading(&self, name: &'static str) -> Option<Texture> {
        // SAFETY: สร้าง texture ใน context นี้
        let id = unsafe { self.gl.create_texture().ok()? };
        let ready = Rc::new(Cell::new(false));
        let image = HtmlImageElement::new().ok()?;
        let (gl, flag, img, aniso) = (self.gl.clone(), ready.clone(), image.clone(), self.aniso);
        let done = Closure::once_into_js(move || {
            // SAFETY: อัปโหลดภาพที่โหลดเสร็จแล้วเข้า texture ของ context เดียวกัน
            unsafe {
                gl.bind_texture(glow::TEXTURE_2D, Some(id));
                gl.tex_image_2d_with_html_image(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    &img,
                );
                gl.generate_mipmap(glow::TEXTURE_2D);
                let wrap_x = if name == "saturn-ring" { glow::CLAMP_TO_EDGE } else { glow::REPEAT };
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, wrap_x),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
                }
                if aniso > 1.0 {
                    gl.tex_parameter_f32(glow::TEXTURE_2D, glow::TEXTURE_MAX_ANISOTROPY_EXT, aniso);
                }
            }
            flag.set(true);
        });
        image.set_onload(Some(done.unchecked_ref()));
        image.set_src(&format!("{}assets/tex/{name}.webp", self.base));
        Some(Texture { id, ready })
    }
}

/// ภาพที่มีฉบับ 4096 × 2048
const FINE: [(&str, &str); 10] = [
    ("milkyway", "milkyway-4k"),
    ("earth", "earth-4k"),
    ("earth-night", "earth-night-4k"),
    ("earth-clouds", "earth-clouds-4k"),
    ("moon", "moon-4k"),
    ("mars", "mars-4k"),
    ("mercury", "mercury-4k"),
    ("venus", "venus-4k"),
    ("jupiter", "jupiter-4k"),
    ("saturn", "saturn-4k"),
];

/// โหลดแคตตาล็อกดาวครั้งเดียว ถ้าโหลดไม่ได้ก็ยังมีทางช้างเผือกกับดาวจางเป็นฉากหลัง
fn load_stars(gl: &Gl, base: &str) -> Rc<Cell<Option<Mesh>>> {
    let slot = Rc::new(Cell::new(None));
    let (gl, out, url) = (gl.clone(), slot.clone(), format!("{base}assets/stars.bin"));
    leptos::task::spawn_local(async move {
        let get = async {
            let reply = JsFuture::from(web_sys::window()?.fetch_with_str(&url)).await.ok()?;
            let reply: web_sys::Response = reply.dyn_into().ok()?;
            if !reply.ok() {
                return None;
            }
            let data = JsFuture::from(reply.array_buffer().ok()?).await.ok()?;
            Some(te_scenes::starmap::decode(&js_sys::Uint8Array::new(&data).to_vec()))
        };
        let Some(stars) = get.await else { return };
        let data: Vec<f32> =
            stars.iter().flat_map(|s| [s.dir.x, s.dir.y, s.dir.z, s.mag, s.color[0], s.color[1], s.color[2]]).collect();
        // SAFETY: สร้าง buffer ใน context เดียวกัน ข้อมูลเรียงตาม attribute ที่ประกาศ
        unsafe {
            if let Ok(mut mesh) = stream(&gl, &[4, 3], false) {
                upload(&gl, &mesh, &data);
                gl.bind_vertex_array(None);
                mesh.count = stars.len() as i32;
                out.set(Some(mesh));
            }
        }
    });
    slot
}

fn is_veil(s: &Sphere) -> bool {
    matches!(s.mat, Mat::Ghost(..) | Mat::Clouds(_))
}

unsafe fn bind(gl: &glow::Context, unit: u32, t: glow::Texture) {
    // SAFETY: ผู้เรียกรับรองว่า texture เป็นของ context นี้
    unsafe {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
    }
}

impl Program {
    fn loc(&self, gl: &glow::Context, name: &'static str) -> Option<glow::UniformLocation> {
        // SAFETY: โปรแกรมนี้สร้างจาก context เดียวกัน
        self.at.borrow_mut().entry(name).or_insert_with(|| unsafe { gl.get_uniform_location(self.id, name) }).clone()
    }
    // SAFETY ของทุกฟังก์ชันด้านล่าง: location มาจากโปรแกรมที่กำลังใช้งาน
    fn float(&self, gl: &glow::Context, n: &'static str, v: f32) {
        unsafe { gl.uniform_1_f32(self.loc(gl, n).as_ref(), v) }
    }
    fn int(&self, gl: &glow::Context, n: &'static str, v: i32) {
        unsafe { gl.uniform_1_i32(self.loc(gl, n).as_ref(), v) }
    }
    fn vec2(&self, gl: &glow::Context, n: &'static str, v: Vec2) {
        unsafe { gl.uniform_2_f32(self.loc(gl, n).as_ref(), v.x, v.y) }
    }
    fn vec3(&self, gl: &glow::Context, n: &'static str, v: Vec3) {
        unsafe { gl.uniform_3_f32(self.loc(gl, n).as_ref(), v.x, v.y, v.z) }
    }
    fn vec4(&self, gl: &glow::Context, n: &'static str, v: [f32; 4]) {
        unsafe { gl.uniform_4_f32(self.loc(gl, n).as_ref(), v[0], v[1], v[2], v[3]) }
    }
    fn mat3(&self, gl: &glow::Context, n: &'static str, v: Mat3) {
        unsafe { gl.uniform_matrix_3_f32_slice(self.loc(gl, n).as_ref(), false, &v.to_cols_array()) }
    }
    fn mat4(&self, gl: &glow::Context, n: &'static str, v: Mat4) {
        unsafe { gl.uniform_matrix_4_f32_slice(self.loc(gl, n).as_ref(), false, &v.to_cols_array()) }
    }
}

unsafe fn program(gl: &glow::Context, vs: &[&str], fs: &[&str]) -> Result<Program, String> {
    // SAFETY: สร้างและเชื่อม shader ใน context นี้
    unsafe {
        let id = gl.create_program()?;
        for (kind, parts) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let sh = gl.create_shader(kind)?;
            gl.shader_source(sh, &format!("{}{}", shaders::HEAD, parts.concat()));
            gl.compile_shader(sh);
            if !gl.get_shader_compile_status(sh) {
                return Err(format!("shader: {}", gl.get_shader_info_log(sh)));
            }
            gl.attach_shader(id, sh);
        }
        gl.link_program(id);
        if !gl.get_program_link_status(id) {
            return Err(format!("link: {}", gl.get_program_info_log(id)));
        }
        Ok(Program { id, at: RefCell::default() })
    }
}

/// buffer ที่เติมข้อมูลใหม่ได้ทุกเฟรม `parts` คือจำนวน f32 ของแต่ละ attribute
unsafe fn stream(gl: &glow::Context, parts: &[i32], instanced: bool) -> Result<Mesh, String> {
    // SAFETY: ตั้งค่า attribute ของ buffer ที่เพิ่งสร้าง
    unsafe {
        let vao = gl.create_vertex_array()?;
        let buffer = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        let stride = parts.iter().sum::<i32>() * 4;
        let mut offset = 0;
        for (i, n) in parts.iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, *n, glow::FLOAT, false, stride, offset);
            if instanced {
                gl.vertex_attrib_divisor(i as u32, 1);
            }
            offset += n * 4;
        }
        Ok(Mesh { vao, buffer, count: 0 })
    }
}

unsafe fn upload(gl: &glow::Context, m: &Mesh, data: &[f32]) {
    // SAFETY: `data` จัดเรียงตาม attribute ที่ประกาศใน `stream`
    unsafe {
        gl.bind_vertex_array(Some(m.vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(data), glow::DYNAMIC_DRAW);
    }
}

unsafe fn sphere_mesh(gl: &glow::Context) -> Result<Mesh, String> {
    const W: u16 = 128;
    const H: u16 = 72;
    let mut v = Vec::new();
    let mut idx: Vec<u8> = Vec::new();
    for j in 0..=H {
        for i in 0..=W {
            let lat = 90.0 - 180.0 * f32::from(j) / f32::from(H);
            v.extend(te_scenes::frame::lat_lon(lat, 360.0 * f32::from(i) / f32::from(W)).to_array());
        }
    }
    let mut count = 0;
    for j in 0..H {
        for i in 0..W {
            let a = j * (W + 1) + i;
            let b = a + W + 1;
            for k in [a, b, a + 1, a + 1, b, b + 1] {
                idx.extend(k.to_ne_bytes());
                count += 1;
            }
        }
    }
    // SAFETY: สร้าง buffer ใน context นี้ ดัชนีสูงสุดน้อยกว่าจำนวนจุดยอด
    unsafe {
        let mut m = stream(gl, &[3], false)?;
        upload(gl, &m, &v);
        let ib = gl.create_buffer()?;
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &idx, glow::STATIC_DRAW);
        gl.bind_vertex_array(None);
        m.count = count;
        Ok(m)
    }
}
