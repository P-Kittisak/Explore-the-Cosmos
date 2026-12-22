//! เส้นทางของหน้าเว็บ ใช้ได้ทั้งที่รากโดเมนและใต้ path ย่อยของ GitHub Pages

use leptos::prelude::*;
use te_content::{Category, library};
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{Element, HtmlAnchorElement, MouseEvent};

#[derive(Clone, PartialEq, Debug)]
pub enum Route {
    Home,
    Category(Category),
    Topic(String),
    Sources,
    Missing,
}

impl Route {
    pub fn parse(path: &str) -> Self {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty() && *p != "index.html").collect();
        match parts[..] {
            [] => Self::Home,
            ["sources"] => Self::Sources,
            ["topic", slug] if library().topic(slug).is_some() => Self::Topic(slug.into()),
            [name] => Category::ALL.into_iter().find(|c| c.slug() == name).map_or(Self::Missing, Self::Category),
            _ => Self::Missing,
        }
    }

    pub fn title(&self) -> String {
        const SITE: &str = "ท่องเอกภพ";
        match self {
            Self::Home => format!("{SITE}: แบบจำลอง 3 มิติของระบบสุริยะ กาแล็กซี และปรากฏการณ์"),
            Self::Category(c) => format!("{} | {SITE}", c.title()),
            Self::Topic(s) => library().topic(s).map_or(SITE.into(), |t| format!("{} ({}) | {SITE}", t.th, t.en)),
            Self::Sources => format!("แหล่งอ้างอิงและวิธีจัดทำ | {SITE}"),
            Self::Missing => format!("ไม่พบหน้านี้ | {SITE}"),
        }
    }
}

/// path ของรากเว็บ ลงท้ายด้วย / เสมอ อ่านจากแท็ก `<base>`
pub fn base() -> String {
    let uri = document().base_uri().ok().flatten().unwrap_or_default();
    web_sys::Url::new(&uri).map_or("/".into(), |u| u.pathname())
}

pub fn link(path: &str) -> String {
    format!("{}{path}", base())
}

pub fn topic_link(slug: &str) -> String {
    link(&format!("topic/{slug}/"))
}

fn current() -> Route {
    let path = window().location().pathname().unwrap_or_default();
    Route::parse(path.strip_prefix(&base()).unwrap_or(&path))
}

pub fn provide() -> ReadSignal<Route> {
    let (route, set) = signal(current());
    let pop = Closure::<dyn Fn()>::new(move || set.set(current()));
    let _ = window().add_event_listener_with_callback("popstate", pop.as_ref().unchecked_ref());
    pop.forget();
    // ดักคลิกลิงก์ภายในทั้งหน้า รวมถึงป้ายในฉาก 3D
    let click = Closure::<dyn Fn(MouseEvent)>::new(move |e: MouseEvent| {
        if e.default_prevented() || e.button() != 0 || e.ctrl_key() || e.meta_key() || e.shift_key() || e.alt_key() {
            return;
        }
        let Some(a) = e
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|t| t.closest("a[href]").ok().flatten())
            .and_then(|a| a.dyn_into::<HtmlAnchorElement>().ok())
        else {
            return;
        };
        let here = window().location();
        let same = Ok(a.origin()) == here.origin() && a.target().is_empty() && a.pathname().starts_with(&base());
        if !same || !a.hash().is_empty() {
            return;
        }
        e.prevent_default();
        if Ok(a.pathname()) != here.pathname() {
            let _ = window().history().and_then(|h| h.push_state_with_url(&JsValue::NULL, "", Some(&a.pathname())));
            set.set(current());
        }
    });
    let _ = document().add_event_listener_with_callback("click", click.as_ref().unchecked_ref());
    click.forget();
    route
}
