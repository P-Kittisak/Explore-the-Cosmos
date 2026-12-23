//! วงรอบการวาด กล้อง การควบคุมด้วยเมาส์ นิ้ว และแป้นพิมพ์ และป้ายที่ลอยอยู่บนฉาก

use crate::gl::{Renderer, View};
use glam::{Vec2, Vec3, vec2, vec3};
use std::cell::RefCell;
use std::rc::Rc;
use te_content::Topic;
use te_scenes::frame::{Anchor, Frame, Mat};
use te_scenes::{Camera, Ctx, Param, Scene};
use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{
    AddEventListenerOptions, Element, HtmlCanvasElement, HtmlElement, KeyboardEvent, PointerEvent, WheelEvent,
};

/// สิ่งที่ฉากแจ้งกลับไปที่หน้าจอ
#[derive(Clone, PartialEq, Default)]
pub struct Report {
    pub readouts: Vec<(&'static str, String)>,
}

type Hook<T> = Box<dyn Fn(T)>;

struct Mark {
    el: HtmlElement,
    text: String,
    link: Option<String>,
}

pub struct Engine {
    canvas: HtmlCanvasElement,
    overlay: HtmlElement,
    gl: Renderer,
    base: String,
    scene: Option<Scene>,
    camera: Camera,
    values: Vec<f32>,
    /// (ชื่อจุดในฉาก, ชื่อที่แสดง)
    spots: Vec<(String, String)>,
    spot_els: Vec<HtmlElement>,
    marks: Vec<Mark>,
    focus: Option<usize>,
    // กล้อง: ค่าปัจจุบันและค่าเป้าหมาย (เรเดียน)
    yaw: f32,
    pitch: f32,
    dist: f32,
    target: Vec3,
    goal: (f32, f32, f32, Vec3),
    pointers: Vec<(i32, Vec2)>,
    moved: f32,
    time: f32,
    last: f64,
    playing: bool,
    /// พื้นที่ที่แผงบัง (ขวา, ล่าง) เป็นพิกเซล CSS
    inset: Vec2,
    scale: f32,
    slow: f32,
    reported: f64,
    on_report: Hook<Report>,
    on_spot: Hook<usize>,
    now_jd: f64,
}

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

/// เรียกใช้เครื่องวาดถ้ามี คืน None เมื่อเครื่องนี้ไม่มี WebGL2
pub fn with<R>(f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
    ENGINE.with(|e| e.try_borrow_mut().ok().and_then(|mut e| e.as_mut().map(f)))
}

fn window() -> web_sys::Window {
    web_sys::window().expect("รันในเบราว์เซอร์เท่านั้น")
}

pub fn start(
    canvas: HtmlCanvasElement,
    overlay: HtmlElement,
    base: &str,
    playing: bool,
    on_report: Hook<Report>,
    on_spot: Hook<usize>,
) -> Result<(), String> {
    let gl = Renderer::new(&canvas, base)?;
    let engine = Engine {
        gl,
        base: base.into(),
        scene: None,
        camera: Camera { yaw: 0.0, pitch: 0.0, dist: 5.0, near: 1.0, far: 20.0, fit: 1.0 },
        values: vec![],
        spots: vec![],
        spot_els: vec![],
        marks: vec![],
        focus: None,
        yaw: 0.6,
        pitch: 0.3,
        dist: 30.0,
        target: Vec3::ZERO,
        goal: (0.6, 0.3, 26.0, Vec3::ZERO),
        pointers: vec![],
        moved: 0.0,
        time: 0.0,
        last: 0.0,
        playing,
        inset: Vec2::ZERO,
        scale: 1.0,
        slow: 0.0,
        reported: 0.0,
        on_report,
        on_spot,
        // เวลายูนิกซ์เป็นวันจูเลียน
        now_jd: js_sys::Date::now() / 86_400_000.0 + 2_440_587.5,
        canvas: canvas.clone(),
        overlay,
    };
    ENGINE.with(|e| *e.borrow_mut() = Some(engine));
    listen(&canvas);
    run();
    Ok(())
}

fn run() {
    type Frame = Closure<dyn FnMut(f64)>;
    let slot: Rc<RefCell<Option<Frame>>> = Rc::default();
    let next = slot.clone();
    let tick = move |now: f64| {
        with(|e| e.tick(now));
        if let Some(f) = next.borrow().as_ref() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    };
    *slot.borrow_mut() = Some(Closure::new(tick));
    if let Some(f) = slot.borrow().as_ref() {
        let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
    }
}

fn on<E: JsCast + 'static>(target: &web_sys::EventTarget, name: &str, f: impl Fn(E) + 'static) {
    let c = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let opts = AddEventListenerOptions::new();
    opts.set_passive(false);
    let _ =
        target.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
    c.forget();
}

fn listen(canvas: &HtmlCanvasElement) {
    let c = canvas.clone();
    on(canvas, "pointerdown", move |e: PointerEvent| {
        let _ = c.set_pointer_capture(e.pointer_id());
        with(|g| {
            g.pointers.retain(|p| p.0 != e.pointer_id());
            g.pointers.push((e.pointer_id(), vec2(e.client_x() as f32, e.client_y() as f32)));
            g.moved = 0.0;
        });
    });
    on(canvas, "pointermove", |e: PointerEvent| {
        with(|g| g.drag(e.pointer_id(), vec2(e.client_x() as f32, e.client_y() as f32)));
    });
    for name in ["pointerup", "pointercancel", "lostpointercapture"] {
        on(canvas, name, |e: PointerEvent| {
            with(|g| g.pointers.retain(|p| p.0 != e.pointer_id()));
        });
    }
    on(canvas, "wheel", |e: WheelEvent| {
        e.prevent_default();
        let lines = if e.delta_mode() == 1 { 30.0 } else { 1.0 };
        with(|g| g.zoom((e.delta_y() as f32 * lines * 0.0012).clamp(-0.5, 0.5).exp()));
    });
    on(canvas, "keydown", |e: KeyboardEvent| {
        let step = 0.12;
        let used = with(|g| {
            match e.key().as_str() {
                "ArrowLeft" => g.turn(-step, 0.0),
                "ArrowRight" => g.turn(step, 0.0),
                "ArrowUp" => g.turn(0.0, step),
                "ArrowDown" => g.turn(0.0, -step),
                "+" | "=" => g.zoom(0.85),
                "-" => g.zoom(1.18),
                _ => return false,
            }
            true
        });
        if used == Some(true) {
            e.prevent_default();
        }
    });
}

impl Engine {
    pub fn show(&mut self, topic: &Topic) -> Vec<Param> {
        self.gl.forget_clouds();
        self.scene = te_scenes::build(topic);
        self.time = 0.0;
        self.focus = None;
        let layers = topic.layers.iter().enumerate().map(|(i, l)| (format!("layer:{i}"), l.name.clone()));
        self.spots = topic.spots.iter().map(|s| (s.anchor.clone(), s.title.clone())).chain(layers).collect();
        for el in self.spot_els.drain(..) {
            el.remove();
        }
        for m in self.marks.drain(..) {
            m.el.remove();
        }
        for (i, (_, title)) in self.spots.iter().enumerate() {
            let Some(el) = element("button") else { continue };
            el.set_class_name("spot");
            let _ = el.set_attribute("type", "button");
            let _ = el.set_attribute("aria-label", title);
            let _ = el.set_attribute("data-title", title);
            el.set_text_content(Some(&(i + 1).to_string()));
            on(&el, "click", move |_: web_sys::Event| {
                ENGINE.with(|e| {
                    if let Some(g) = e.borrow().as_ref() {
                        (g.on_spot)(i);
                    }
                });
            });
            let _ = self.overlay.append_child(&el);
            self.spot_els.push(el);
        }
        let _ = self.canvas.set_attribute("data-scene", &topic.slug);
        let Some(scene) = &self.scene else { return vec![] };
        self.values = scene.defaults();
        self.camera = scene.camera;
        let params = scene.params.clone();
        self.reset();
        // เข้าฉากด้วยการเคลื่อนเข้าหา
        self.yaw = self.goal.0 - 0.5;
        self.pitch = self.goal.1 + 0.12;
        self.dist = self.goal.2 * 1.5;
        self.target = Vec3::ZERO;
        params
    }

    pub fn reset(&mut self) {
        let c = self.camera;
        self.focus = None;
        self.goal = (c.yaw.to_radians(), c.pitch.to_radians(), c.dist, Vec3::ZERO);
    }

    pub fn set(&mut self, i: usize, v: f32) {
        if let Some(slot) = self.values.get_mut(i) {
            *slot = v;
        }
        self.reported = 0.0;
    }

    pub fn play(&mut self, on: bool) {
        self.playing = on;
    }

    pub fn set_inset(&mut self, right: f32, bottom: f32) {
        self.inset = vec2(right, bottom);
    }

    /// หันกล้องหาจุดรายละเอียดแล้วตามไปจนกว่าผู้ใช้จะลาก
    pub fn focus(&mut self, spot: Option<usize>) {
        self.focus = spot;
        if spot.is_none() {
            self.goal.3 = Vec3::ZERO;
        }
    }

    fn turn(&mut self, dx: f32, dy: f32) {
        if self.focus.is_some() {
            self.focus = None;
            self.goal.3 = Vec3::ZERO;
        }
        self.goal.0 += dx;
        self.goal.1 = (self.goal.1 + dy).clamp(-1.5, 1.5);
    }

    /// มากกว่า 1 คือถอยออก น้อยกว่า 1 คือเข้าใกล้
    pub fn zoom(&mut self, k: f32) {
        self.goal.2 = (self.goal.2 * k).clamp(self.camera.near, self.camera.far);
    }

    fn drag(&mut self, id: i32, at: Vec2) {
        let Some(i) = self.pointers.iter().position(|p| p.0 == id) else { return };
        let d = at - self.pointers[i].1;
        if self.pointers.len() == 1 {
            self.moved += d.length();
            if self.moved > 3.0 {
                self.turn(-d.x * 0.006, d.y * 0.006);
            }
        } else if self.pointers.len() == 2 {
            let other = self.pointers[1 - i].1;
            let (before, after) = (self.pointers[i].1.distance(other), at.distance(other));
            if before > 1.0 && after > 1.0 {
                self.zoom(before / after);
            }
        }
        self.pointers[i].1 = at;
    }

    fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + vec3(cp * sy, sp, cp * cy) * self.dist
    }

    fn tick(&mut self, now: f64) {
        let dt = ((now - self.last) / 1000.0).clamp(0.0, 0.1) as f32;
        let real = ((now - self.last) / 1000.0) as f32;
        self.last = now;
        if self.playing {
            self.time += dt;
        }
        let (w, h) = (self.canvas.client_width() as f32, self.canvas.client_height() as f32);
        if w < 2.0 || h < 2.0 {
            return;
        }
        self.adapt(real);
        let dpr = (window().device_pixel_ratio() as f32).min(2.0) * self.scale;
        let size = ((w * dpr) as u32, (h * dpr) as u32);
        if (self.canvas.width(), self.canvas.height()) != size {
            self.canvas.set_width(size.0);
            self.canvas.set_height(size.1);
        }
        let k = 1.0 - (-dt * 7.0).exp();
        self.yaw += (self.goal.0 - self.yaw) * k;
        self.pitch += (self.goal.1 - self.pitch) * k;
        self.dist *= (self.goal.2 / self.dist).powf(k);
        self.target += (self.goal.3 - self.target) * k;

        let eye = self.eye();
        let Some(scene) = &mut self.scene else { return };
        let frame = scene.frame(&Ctx { t: self.time, now: self.now_jd, p: &self.values, eye });

        // พื้นที่ว่างที่ไม่ถูกแผงบัง ภาพจัดกึ่งกลางในส่วนนั้น
        let free = vec2((w - self.inset.x).max(80.0), (h - self.inset.y).max(80.0));
        let aspect = free.x / free.y;
        let tan_free = 20f32.to_radians().tan() * (self.camera.fit / aspect).max(1.0);
        let tan_y = tan_free * h / free.y;
        let tan = vec2(tan_y * w / h, tan_y);
        let shift = vec2(-self.inset.x / w, self.inset.y / h);
        let sky = (self.dist / self.camera.dist).powf(0.45).clamp(0.45, 1.3);
        let view = View::new(eye, self.target, Vec3::Y, tan, shift, self.dist, sky);
        self.gl.draw(&frame, &view, (size.0 as i32, size.1 as i32), self.time, self.scale);
        self.follow(&frame);
        self.overlay(&frame, &view, vec2(w, h), free);
        if now - self.reported > 140.0 {
            self.reported = now;
            (self.on_report)(Report { readouts: frame.readouts });
        }
    }

    /// ลดความละเอียดเมื่อเครื่องวาดไม่ทัน และเพิ่มกลับเมื่อไหว
    fn adapt(&mut self, real: f32) {
        if real > 0.5 {
            return; // เพิ่งกลับมาจากแท็บอื่น
        }
        self.slow += ((real - 0.021).clamp(-0.01, 0.04) - self.slow) * 0.05;
        if self.slow > 0.009 && self.scale > 0.45 {
            self.scale = (self.scale * 0.82).max(0.45);
            self.slow = 0.0;
        } else if self.slow < -0.0035 && self.scale < 1.0 {
            self.scale = (self.scale * 1.05).min(1.0);
            self.slow = 0.0;
        }
    }

    fn follow(&mut self, f: &Frame) {
        let Some(a) = self.focus.and_then(|i| self.spots.get(i)).and_then(|s| find(f, &s.0)) else { return };
        let turn = |yaw: f32, to: Vec3| {
            // เลือกรอบที่ใกล้ที่สุด กล้องจะได้ไม่หมุนอ้อม
            let want = to.x.atan2(to.z);
            yaw + (want - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
        };
        if let Some(n) = a.normal {
            self.goal.0 = turn(self.goal.0, n) + 0.25;
            self.goal.1 = (n.y.clamp(-1.0, 1.0).asin() * 0.85 + 0.08).clamp(-1.4, 1.4);
            self.goal.3 = Vec3::ZERO;
        } else {
            self.goal.3 = a.pos * 0.6;
        }
    }

    fn overlay(&mut self, f: &Frame, v: &View, size: Vec2, free: Vec2) {
        let at = |p: Vec3| v.project(p).map(|q| vec2((q.x * 0.5 + 0.5) * size.x, (0.5 - q.y * 0.5) * size.y));
        let inside = |p: Vec2| p.x > 8.0 && p.y > 56.0 && p.x < free.x - 8.0 && p.y < free.y - 8.0;
        let mut used: Vec<(Vec2, Vec2)> = Vec::new();
        for (i, el) in self.spot_els.iter().enumerate() {
            let hit = find(f, &self.spots[i].0)
                .filter(|a| a.normal.is_none_or(|n| n.dot((v.eye - a.pos).normalize()) > 0.08))
                .and_then(|a| at(a.pos))
                .filter(|p| inside(*p));
            place(el, hit);
            let _ = el.class_list().toggle_with_force("on", self.focus == Some(i));
            if let Some(p) = hit {
                used.push((p - 12.0, p + 12.0));
            }
        }
        while self.marks.len() < f.labels.len() {
            let Some(el) = element("a") else { break };
            el.set_class_name("mark");
            let _ = self.overlay.append_child(&el);
            self.marks.push(Mark { el, text: String::new(), link: None });
        }
        for (i, m) in self.marks.iter_mut().enumerate() {
            let Some(l) = f.labels.get(i) else {
                place(&m.el, None);
                continue;
            };
            if m.text != l.text {
                m.el.set_text_content(Some(&l.text));
                m.text.clone_from(&l.text);
            }
            if m.link != l.link {
                let _ = match &l.link {
                    Some(slug) => m.el.set_attribute("href", &format!("{}topic/{slug}/", self.base)),
                    None => m.el.remove_attribute("href"),
                };
                m.link.clone_from(&l.link);
            }
            // ป้ายกว้างราว 7.5 พิกเซลต่ออักษร ไม่นับสระและวรรณยุกต์ที่ซ้อนบนล่าง
            let wide = l.text.chars().filter(|c| !matches!(*c as u32, 0xE31 | 0xE34..=0xE3A | 0xE47..=0xE4E)).count()
                as f32
                * 7.5
                + 10.0;
            let hit = at(l.pos).filter(|p| inside(*p) && !hidden(f, v.eye, l.pos)).filter(|p| {
                let b = (*p + vec2(-wide / 2.0, -24.0), *p + vec2(wide / 2.0, -2.0));
                let clear = used.iter().all(|u| b.0.x > u.1.x || b.1.x < u.0.x || b.0.y > u.1.y || b.1.y < u.0.y);
                if clear {
                    used.push(b);
                }
                clear
            });
            place(&m.el, hit);
        }
    }
}

/// ป้ายอยู่หลังทรงกลมทึบลูกอื่นหรือไม่
fn hidden(f: &Frame, eye: Vec3, p: Vec3) -> bool {
    f.spheres.iter().filter(|s| !matches!(s.mat, Mat::Ghost(..) | Mat::Clouds(_))).any(|s| {
        let r = s.scale.min_element() * 0.96;
        let way = p - eye;
        let t = (s.pos - eye).dot(way) / way.length_squared();
        // ป้ายที่เกาะผิวของลูกนั้นเองไม่นับ
        t > 0.0 && t < 1.0 && p.distance(s.pos) > r * 1.25 && (eye + way * t).distance(s.pos) < r
    })
}

fn find<'a>(f: &'a Frame, name: &str) -> Option<&'a Anchor> {
    f.anchors.iter().find(|a| a.name == name)
}

fn element(tag: &str) -> Option<HtmlElement> {
    let el: Element = window().document()?.create_element(tag).ok()?;
    el.dyn_into().ok()
}

fn place(el: &HtmlElement, at: Option<Vec2>) {
    let style = el.style();
    match at {
        Some(p) => {
            let _ = style.set_property("transform", &format!("translate({:.1}px,{:.1}px)", p.x, p.y));
            let _ = style.set_property("visibility", "visible");
        }
        None => {
            let _ = style.set_property("visibility", "hidden");
        }
    }
}
