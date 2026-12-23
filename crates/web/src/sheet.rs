//! แผ่นเนื้อหาบนจอแคบ: ลากขึ้นเพื่ออ่านเต็มจอ ลากลงเพื่อดูแบบจำลองเต็มจอ

use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Sheet {
    /// แบบจำลองเต็มจอ
    Model,
    #[default]
    Half,
    /// เนื้อหาเต็มจอ
    Read,
}

impl Sheet {
    pub fn name(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Half => "half",
            Self::Read => "read",
        }
    }

    /// ตำแหน่งที่ใกล้จุดปล่อยนิ้วที่สุด `at` คือสัดส่วนจากขอบบน `flick` คือระยะที่ลากมา (ลงเป็นบวก)
    fn settle(at: f64, flick: f64) -> Self {
        match at + flick * 0.5 {
            x if x < 0.3 => Self::Read,
            x if x > 0.7 => Self::Model,
            _ => Self::Half,
        }
    }
}

/// ขอบแผ่นที่ใช้ลาก แตะเพื่อสลับอ่านเต็มจอกับครึ่งจอ
#[component]
pub fn Grip(sheet: RwSignal<Sheet>) -> impl IntoView {
    // (จุดที่เริ่มแตะ, ลากไปแล้วหรือยัง)
    let from = StoredValue::new(None::<f64>);
    let moved = StoredValue::new(false);
    let app = || document().query_selector(".app").ok().flatten().and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let height = move || app().map_or(1.0, |a| f64::from(a.client_height()).max(1.0));

    let down = move |e: ev::PointerEvent| {
        from.set_value(Some(f64::from(e.client_y())));
        moved.set_value(false);
        if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
    };
    let drag = move |e: ev::PointerEvent| {
        let (Some(start), Some(a)) = (from.get_value(), app()) else { return };
        let y = f64::from(e.client_y());
        if (y - start).abs() > 6.0 {
            moved.set_value(true);
        }
        if moved.get_value() {
            let _ = a.set_attribute("data-drag", "");
            let _ = a.style().set_property("--split", &format!("clamp(var(--top), {y:.0}px, var(--low))"));
        }
    };
    let release = move |snap: Option<f64>| {
        let Some(start) = from.get_value() else { return };
        from.set_value(None);
        if let Some(a) = app() {
            let _ = a.remove_attribute("data-drag");
            let _ = a.style().remove_property("--split");
        }
        if let (true, Some(y)) = (moved.get_value(), snap) {
            sheet.set(Sheet::settle(y / height(), (y - start) / height()));
        }
    };
    let tap = move |_| {
        // เบราว์เซอร์ส่ง click ตามหลังการลากด้วย
        if moved.get_value() {
            moved.set_value(false);
            return;
        }
        sheet.update(|s| *s = if *s == Sheet::Half { Sheet::Read } else { Sheet::Half });
    };
    view! {
        <button
            type="button"
            class="grip"
            aria-label=move || if sheet.get() == Sheet::Half { "อ่านเนื้อหาเต็มจอ" } else { "กลับไปแบ่งครึ่งจอ" }
            on:pointerdown=down
            on:pointermove=drag
            on:pointerup=move |e| release(Some(f64::from(e.client_y())))
            // ปัดเร็วแล้วเบราว์เซอร์จะนับว่าหน้ายังไถลอยู่และกลืนการแตะครั้งถัดไป
            on:touchmove=|e| e.prevent_default()
            on:pointercancel=move |_| release(None)
            on:click=tap
        ></button>
    }
}
