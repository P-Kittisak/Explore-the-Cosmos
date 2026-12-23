//! หน้าเว็บ "ท่องเอกภพ"

mod article;
mod engine;
mod gl;
mod route;
mod sheet;
mod stage;

use leptos::ev;
use leptos::prelude::*;
use route::{Route, link, topic_link};
use sheet::{Grip, Sheet};
use te_content::{Category, library};
use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    // เนื้อหาแบบ HTML ล้วนที่ sitegen สร้างไว้สำหรับเครื่องที่รันแอปไม่ได้
    if let Some(el) = document().get_element_by_id("static") {
        el.remove();
    }
    mount_to_body(App);
}

/// หัวข้อที่กำลังแสดงในฉาก 3D
fn scene_of(route: &Route) -> &str {
    match route {
        Route::Topic(slug) => slug,
        Route::Category(c) => match c {
            Category::SolarSystem => "saturn",
            Category::Galaxies => "milky-way",
            Category::Phenomena => "black-hole",
            Category::Knowledge => "celestial-sphere",
        },
        Route::Home | Route::Missing => "solar-system",
        Route::Sources => "cosmic-web",
    }
}

#[component]
fn App() -> impl IntoView {
    let route = route::provide();
    let (searching, set_searching) = signal(false);
    let sheet = RwSignal::new(Sheet::default());
    // หัวข้อที่ชี้อยู่ในหน้ารายการ ใช้แสดงตัวอย่างในฉาก
    let (hover, set_hover) = signal(None::<String>);
    let slug = Memo::new(move |_| {
        let r = route.get();
        hover.get().unwrap_or_else(|| scene_of(&r).to_string())
    });

    Effect::new(move |_| {
        let r = route.get();
        document().set_title(&r.title());
        set_hover.set(None);
        set_searching.set(false);
        sheet.set(Sheet::Half);
        if let Some(p) = document().get_element_by_id("panel") {
            p.set_scroll_top(0);
        }
    });
    let keys = window_event_listener(ev::keydown, move |e| {
        let typing = document().active_element().is_some_and(|a| matches!(a.tag_name().as_str(), "INPUT" | "SELECT"));
        match e.key().as_str() {
            "/" if !typing => {
                e.prevent_default();
                set_searching.set(true);
            }
            "Escape" => set_searching.set(false),
            _ => {}
        }
    });
    on_cleanup(move || keys.remove());

    let kind = move || match route.get() {
        Route::Home => "home",
        Route::Category(_) => "list",
        Route::Topic(_) => "topic",
        _ => "page",
    };

    view! {
        <a class="skip" href="#panel">"ข้ามไปที่เนื้อหา"</a>
        <div class="app" data-page=kind data-sheet=move || sheet.get().name()>
            <Header route set_searching />
            <stage::Stage slug route sheet />
            <Grip sheet />
            <main id="panel" class="panel" tabindex="-1">
                {move || match route.get() {
                    Route::Home => view! { <Home /> }.into_any(),
                    Route::Category(c) => view! { <article::Catalog category=c set_hover /> }.into_any(),
                    Route::Topic(s) => match library().topic(&s) {
                        Some(topic) => view! { <article::Article topic /> }.into_any(),
                        None => view! { <Missing /> }.into_any(),
                    },
                    Route::Sources => view! { <article::Sources /> }.into_any(),
                    Route::Missing => view! { <Missing /> }.into_any(),
                }}
            </main>
        </div>
        <Show when=move || searching.get()>
            <Search close=move || set_searching.set(false) />
        </Show>
    }
}

#[component]
fn Header(route: ReadSignal<Route>, set_searching: WriteSignal<bool>) -> impl IntoView {
    let here = move |c: Category| match route.get() {
        Route::Category(x) => x == c,
        Route::Topic(s) => library().topic(&s).is_some_and(|t| t.category == c),
        _ => false,
    };
    view! {
        <header class="top">
            <a class="brand" href=link("")>
                <svg viewBox="0 0 32 32" aria-hidden="true">
                    <circle cx="16" cy="16" r="5" fill="currentColor" />
                    <ellipse cx="16" cy="16" rx="14" ry="5.2" transform="rotate(-24 16 16)" fill="none" stroke="currentColor" stroke-width="1.6" />
                </svg>
                "ท่องเอกภพ"
            </a>
            <nav aria-label="หมวดหลัก">
                {Category::ALL
                    .into_iter()
                    .map(|c| {
                        view! {
                            <a href=link(&format!("{}/", c.slug())) aria-current=move || here(c).then_some("page")>
                                <Icon d=icon(c) />
                                {c.title()}
                            </a>
                        }
                    })
                    .collect_view()}
                <a href=link("sources/") aria-current=move || (route.get() == Route::Sources).then_some("page")>
                    <Icon d="M10 7H5v6h4c0 3-1 4-3 5M20 7h-5v6h4c0 3-1 4-3 5" />
                    "แหล่งอ้างอิง"
                </a>
            </nav>
            <button type="button" class="find" aria-label="ค้นหา" on:click=move |_| set_searching.set(true)>
                <svg viewBox="0 0 20 20" aria-hidden="true">
                    <circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" stroke-width="1.8" />
                    <path d="M13 13l5 5" stroke="currentColor" stroke-width="1.8" />
                </svg>
                <span>"ค้นหา"</span>
                <kbd>"/"</kbd>
            </button>
        </header>
    }
}

/// ไอคอนในแถบเมนูล่างของจอแคบ
fn icon(c: Category) -> &'static str {
    match c {
        Category::SolarSystem => {
            "M12 7a5 5 0 1 0 0 10a5 5 0 1 0 0-10M7.2 13.6C3.6 16 1.6 18 2.3 19s4.7-.2 10-3.5S21.9 7 21.5 5.5s-2.6-.5-5.6.9"
        }
        Category::Galaxies => {
            "M12 12c0-2.5 3.5-3.5 5.5-1s1 7.5-4.5 8.5S2.5 17 2.5 10.5M12 12c0 2.5-3.5 3.5-5.5 1s-1-7.5 4.5-8.5S21.5 7 21.5 13.5"
        }
        Category::Phenomena => "M12 2v6M12 16v6M2 12h6M16 12h6M5 5l3.5 3.5M15.5 15.5L19 19M19 5l-3.5 3.5M8.5 15.5L5 19",
        Category::Knowledge => "M12 6c-2-1.5-5-2-9-2v14c4 0 7 .5 9 2c2-1.5 5-2 9-2V4c-4 0-7 .5-9 2v14",
    }
}

#[component]
fn Icon(d: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d=d fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

/// จุดบนไม้บรรทัดเวลาเดินทางของแสง: ชื่อ, เวลา, หัวข้อ, log10 ของวินาที
const RULER: [(&str, &str, &str, f32); 10] = [
    ("ดวงจันทร์", "1.3 วินาที", "moon", 0.11),
    ("ดวงอาทิตย์", "8.3 นาที", "sun", 2.70),
    ("เนปจูน", "4.2 ชั่วโมง", "neptune", 4.18),
    ("ขอบเฮลิโอสเฟียร์", "17 ชั่วโมง", "heliosphere", 4.78),
    ("เมฆออร์ต", "ราว 1 ปี", "oort-cloud", 7.5),
    ("ใจกลางทางช้างเผือก", "27,000 ปี", "milky-way", 11.93),
    ("แอนดรอเมดา", "2.5 ล้านปี", "andromeda", 13.9),
    ("M87", "54 ล้านปี", "m87", 15.23),
    ("MoM-z14", "13,500 ล้านปี", "mom-z14", 17.3),
    ("แสงแรกของเอกภพ", "13,800 ล้านปี", "cmb", 17.64),
];

#[component]
fn Home() -> impl IntoView {
    let total = library().topics.len();
    view! {
        <section class="hero">
            <h1>"ท่องเอกภพ"</h1>
            <p>
                {format!("ระบบสุริยะ กาแล็กซี และปรากฏการณ์ที่มนุษย์รู้จัก {total} หัวข้อ แต่ละหัวข้อเป็นแบบจำลองที่หมุนดูได้ พร้อมแหล่งอ้างอิงให้อ่านต่อ")}
            </p>
            <ul class="gates">
                {Category::ALL
                    .into_iter()
                    .map(|c| {
                        view! {
                            <li>
                                <a href=link(&format!("{}/", c.slug()))>
                                    <b>{c.title()}</b>
                                    <span>{library().in_category(c).count()} " หัวข้อ"</span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
        <section class="ruler" aria-label="แสงใช้เวลาเดินทางมาถึงเรานานแค่ไหน">
            <h2>"แสงจากที่นั่นใช้เวลาเดินทางมาหาเรา"</h2>
            <ol>
                {RULER
                    .into_iter()
                    .map(|(name, time, slug, _)| {
                        view! {
                            <li>
                                <a href=topic_link(slug)>
                                    <span class="time">{time}</span>
                                    <span class="name">{name}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
    }
}

#[component]
fn Missing() -> impl IntoView {
    view! {
        <article class="text">
            <h1>"ไม่พบหน้านี้"</h1>
            <p>"ลิงก์อาจพิมพ์ผิดหรือหัวข้อเปลี่ยนชื่อ ลองค้นหา หรือเริ่มจากหมวดด้านล่าง"</p>
            <ul>
                {Category::ALL
                    .into_iter()
                    .map(|c| view! { <li><a href=link(&format!("{}/", c.slug()))>{c.title()}</a></li> })
                    .collect_view()}
            </ul>
        </article>
    }
}

#[component]
fn Search(close: impl Fn() + Copy + Send + Sync + 'static) -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let hits = Memo::new(move |_| {
        library().search(&query.get()).into_iter().take(12).map(|t| t.slug.clone()).collect::<Vec<_>>()
    });
    let input = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(el) = input.get() {
            let _ = el.focus();
        }
    });
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if let Some(a) = document().query_selector(".results a").ok().flatten() {
            a.unchecked_into::<web_sys::HtmlElement>().click();
        }
    };
    view! {
        <div class="search" role="dialog" aria-modal="true" aria-label="ค้นหา" on:click=move |e| {
            if e.target() == e.current_target() {
                close();
            }
        }>
            <form on:submit=submit>
                <div class="field">
                    <input
                        node_ref=input
                        type="search"
                        placeholder="ชื่อไทย อังกฤษ หรือรหัส เช่น M31"
                        aria-label="คำค้นหา"
                        autocomplete="off"
                        enterkeyhint="search"
                        on:input=move |e| set_query.set(event_target_value(&e))
                    />
                    <button type="button" on:click=move |_| close()>"ปิด"</button>
                </div>
                <ul class="results">
                    {move || {
                        hits.get()
                            .iter()
                            .filter_map(|s| library().topic(s))
                            .map(|t| {
                                view! {
                                    <li>
                                        <a href=topic_link(&t.slug) on:click=move |_| close()>
                                            <b>{t.th.as_str()}</b>
                                            <span lang="en">{t.en.as_str()}</span>
                                            <small>{t.category.title()}</small>
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
                <Show when=move || !query.get().trim().is_empty() && hits.get().is_empty()>
                    <p class="none">"ไม่พบหัวข้อที่ตรงกับ “" {move || query.get()} "” ลองใช้คำสั้นลงหรือชื่ออังกฤษ"</p>
                </Show>
            </form>
        </div>
    }
}
