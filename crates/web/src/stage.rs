//! เวที 3D: ผืนผ้าใบ ป้าย ตัวปรับค่า และการ์ดของจุดรายละเอียด

use crate::article::Text;
use crate::engine::{self, Report};
use crate::route::{Route, base};
use crate::sheet::Sheet;
use leptos::ev;
use leptos::prelude::*;
use te_content::{Rich, library};
use te_scenes::{Control, Param};

/// จุดที่เปิดอยู่ ใช้ร่วมกันระหว่างฉากกับรายการในบทความ
#[derive(Clone, Copy)]
pub struct OpenSpot(pub RwSignal<Option<usize>>);

/// ชื่อและคำอธิบายของจุดลำดับที่ `i` (จุดรายละเอียดก่อน แล้วตามด้วยชั้นภายใน)
fn spot_text(slug: &str, i: usize) -> Option<(String, Rich)> {
    let t = library().topic(slug)?;
    if let Some(s) = t.spots.get(i) {
        return Some((s.title.clone(), s.note.clone()));
    }
    t.layers.get(i - t.spots.len()).map(|l| (l.name.clone(), l.note.clone()))
}

#[component]
pub fn Stage(slug: Memo<String>, route: ReadSignal<Route>, sheet: RwSignal<Sheet>) -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let marks = NodeRef::<leptos::html::Div>::new();
    let calm = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let (playing, set_playing) = signal(!calm);
    let (report, set_report) = signal(Report::default());
    let (params, set_params) = signal(Vec::<Param>::new());
    let values = RwSignal::new(Vec::<f32>::new());
    let (broken, set_broken) = signal(None::<String>);
    let open = RwSignal::new(None::<usize>);
    // จอแคบแสดงตัวปรับตัวแรก ที่เหลือเปิดด้วยปุ่ม
    let (tuning, set_tuning) = signal(false);
    provide_context(OpenSpot(open));

    let show = move |slug: &str| {
        if let Some(p) = library().topic(slug).and_then(|t| engine::with(|e| e.show(t))) {
            values.set(p.iter().map(|p| p.default).collect());
            set_params.set(p);
        }
    };
    let fit = move || {
        // แผงเนื้อหาบังด้านขวาบนจอกว้าง ส่วนจอแคบเวทีมีพื้นที่ของตัวเอง
        let (Some(c), Some(p)) = (canvas.get_untracked(), document().get_element_by_id("panel")) else { return };
        let (c, p) = (c.get_bounding_client_rect(), p.get_bounding_client_rect());
        let side = p.left() > c.left() + 200.0 && p.top() < c.bottom() - 100.0;
        let right = if side { (c.right() - p.left()).max(0.0) } else { 0.0 };
        // จอแคบ: ตัวปรับค่าที่กางอยู่กินที่มากกว่าหัวเว็บด้านบน จึงดันภาพขึ้นให้พ้น
        let deck = document().query_selector(".deck").ok().flatten().map(|d| d.get_bounding_client_rect());
        let low = deck.filter(|d| !side && d.height() > 0.0).map_or(0.0, |d| (c.bottom() - d.top() - 60.0).max(0.0));
        engine::with(|e| e.set_inset(right as f32, low as f32));
    };
    Effect::new(move |started: Option<bool>| {
        let (Some(c), Some(m)) = (canvas.get(), marks.get()) else { return false };
        if started != Some(true) {
            let made = engine::start(
                c,
                m.into(),
                &base(),
                !calm,
                Box::new(move |r| {
                    if report.get_untracked() != r {
                        set_report.set(r);
                    }
                }),
                Box::new(move |i| open.update(|o| *o = if *o == Some(i) { None } else { Some(i) })),
            );
            if let Err(why) = made {
                leptos::logging::warn!("เปิดฉาก 3D ไม่ได้: {why}");
                set_broken.set(Some(why));
                return true;
            }
        }
        true
    });
    Effect::new(move |_| {
        let s = slug.get();
        open.set(None);
        set_tuning.set(false);
        show(&s);
    });
    let lines = Memo::new(move |_| report.with(|r| r.readouts.len()));
    Effect::new(move |_| {
        route.track();
        tuning.track();
        params.track();
        lines.track();
        // รอให้หน้าใหม่จัดวางเสร็จก่อนวัด
        request_animation_frame(fit);
    });
    let resized = window_event_listener(ev::resize, move |_| fit());
    on_cleanup(move || resized.remove());
    Effect::new(move |_| {
        // ชั้นภายในเห็นได้เฉพาะตอนผ่าดาว จึงเปิดให้เองเมื่อเลือกชั้น
        let i = open.get();
        if i.is_some() && sheet.get_untracked() == Sheet::Read {
            sheet.set(Sheet::Half);
        }
        let layer = i.is_some_and(|i| library().topic(&slug.get_untracked()).is_some_and(|t| i >= t.spots.len()));
        let cut = params.get_untracked().first().is_some_and(|p| p.label == "มุมมอง");
        if cut && i.is_some() {
            let v = layer as u8 as f32;
            values.update(|x| x[0] = v);
            engine::with(|e| e.set(0, v));
        }
        engine::with(|e| e.focus(i));
    });
    Effect::new(move |_| {
        let on = playing.get();
        engine::with(|e| e.play(on));
    });

    let control = move |i: usize, p: Param| {
        let now = move || values.with(|v| v.get(i).copied().unwrap_or(0.0));
        let set = move |v: f32| {
            values.update(|x| {
                if let Some(s) = x.get_mut(i) {
                    *s = v;
                }
            });
            engine::with(|e| e.set(i, v));
        };
        match p.control {
            Control::Slider { min, max, step, unit } => {
                let digits = if step >= 1.0 { 0 } else if step >= 0.1 { 1 } else if step >= 0.005 { 2 } else { 4 };
                view! {
                    <label class="slide">
                        <span>{p.label} <output>{move || te_scenes::num(now(), digits)} " " {unit}</output></span>
                        <input
                            type="range"
                            min=min
                            max=max
                            step=step
                            prop:value=now
                            on:input=move |e| set(event_target_value(&e).parse().unwrap_or(p.default))
                        />
                    </label>
                }
                .into_any()
            }
            Control::Toggle => view! {
                <label class="check">
                    <input type="checkbox" prop:checked=move || { now() > 0.5 } on:change=move |e| set(event_target_checked(&e) as u8 as f32) />
                    <span>{p.label}</span>
                </label>
            }
            .into_any(),
            Control::Choice(options) if options.len() <= 2 => view! {
                <div class="pick" role="group" aria-label=p.label>
                    {options
                        .iter()
                        .enumerate()
                        .map(|(k, o)| {
                            view! {
                                <button type="button" aria-pressed=move || (now() as usize == k).to_string() on:click=move |_| set(k as f32)>
                                    {*o}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            }
            .into_any(),
            Control::Choice(options) => view! {
                <label class="menu">
                    <span>{p.label}</span>
                    <select on:change=move |e| set(event_target_value(&e).parse().unwrap_or(0.0))>
                        {options
                            .iter()
                            .enumerate()
                            .map(|(k, o)| view! { <option value=k selected=move || now() as usize == k>{*o}</option> })
                            .collect_view()}
                    </select>
                </label>
            }
            .into_any(),
        }
    };

    view! {
        <section class="stage" aria-label="แบบจำลอง 3 มิติ">
            <canvas
                node_ref=canvas
                tabindex="0"
                role="img"
                aria-label=move || {
                    let name = library().topic(&slug.get()).map_or("", |t| t.th.as_str());
                    format!("แบบจำลอง 3 มิติ: {name} ลากหรือกดลูกศรเพื่อหมุน เลื่อนล้อหรือกด + และ - เพื่อซูม")
                }
            ></canvas>
            <div class="marks" node_ref=marks></div>
            <Show when=move || broken.get().is_some()>
                <p class="broken">
                    "เครื่องนี้แสดงฉาก 3 มิติไม่ได้ เพราะไม่มี WebGL2 เนื้อหาทั้งหมดยังอ่านได้ตามปกติ ลองเปิดด้วย Chrome, Edge, Firefox หรือ Safari รุ่นล่าสุด"
                </p>
            </Show>
            <Show when=move || broken.get().is_none()>
                <p class="hint" aria-hidden="true">"ลากเพื่อหมุน ใช้สองนิ้วเพื่อซูม"</p>
                <div class="zoom">
                    <button
                        type="button"
                        aria-label=move || if sheet.get() == Sheet::Model { "ย่อแบบจำลอง" } else { "ขยายแบบจำลองเต็มจอ" }
                        on:click=move |_| sheet.update(|s| *s = if *s == Sheet::Model { Sheet::Half } else { Sheet::Model })
                    >
                        <svg viewBox="0 0 20 20" aria-hidden="true">
                            <path
                                d=move || if sheet.get() == Sheet::Model { "M8 3v5H3M12 17v-5h5M8 8L3 3M12 12l5 5" } else { "M12 3h5v5M8 17H3v-5M17 3l-6 6M3 17l6-6" }
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                            />
                        </svg>
                    </button>
                    <button type="button" aria-label="ซูมเข้า" on:click=move |_| { engine::with(|e| e.zoom(0.75)); }>
                        <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 3v14M3 10h14" stroke="currentColor" stroke-width="1.8" /></svg>
                    </button>
                    <button type="button" aria-label="ซูมออก" on:click=move |_| { engine::with(|e| e.zoom(1.33)); }>
                        <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 10h14" stroke="currentColor" stroke-width="1.8" /></svg>
                    </button>
                </div>
                <div class="deck">
                    <dl class="reads">
                        {move || {
                            report
                                .get()
                                .readouts
                                .into_iter()
                                .map(|(k, v)| view! { <div><dt>{k}</dt><dd>{v}</dd></div> })
                                .collect_view()
                        }}
                    </dl>
                    <div class="knobs" class:open=move || tuning.get()>
                        <div class="play">
                            <button
                                type="button"
                                aria-label=move || if playing.get() { "หยุดเวลา" } else { "เดินเวลา" }
                                title=move || if playing.get() { "หยุดเวลา" } else { "เดินเวลา" }
                                on:click=move |_| set_playing.update(|p| *p = !*p)
                            >
                                <svg viewBox="0 0 20 20" aria-hidden="true">
                                    <path fill="currentColor" d=move || if playing.get() { "M5 3h4v14H5zM11 3h4v14h-4z" } else { "M5 3l12 7-12 7z" } />
                                </svg>
                            </button>
                            <button
                                type="button"
                                aria-label="กลับมุมมองเริ่มต้น"
                                title="กลับมุมมองเริ่มต้น"
                                on:click=move |_| {
                                    open.set(None);
                                    engine::with(engine::Engine::reset);
                                }
                            >
                                <svg viewBox="0 0 20 20" aria-hidden="true">
                                    <path d="M4 10a6 6 0 1 1 2 4.5M4 16v-4h4" fill="none" stroke="currentColor" stroke-width="1.8" />
                                </svg>
                            </button>
                        </div>
                        {move || params.get().into_iter().enumerate().map(|(i, p)| control(i, p)).collect_view()}
                        <Show when=move || { params.with(Vec::len) > 1 }>
                            <button
                                type="button"
                                class="tune"
                                aria-label="ปรับค่าเพิ่มเติม"
                                aria-expanded=move || tuning.get().to_string()
                                on:click=move |_| set_tuning.update(|t| *t = !*t)
                            >
                                <svg viewBox="0 0 20 20" aria-hidden="true">
                                    <path d="M2 6h8M14 6h4M2 14h4M10 14h8M12 3.5v5M8 11.5v5" fill="none" stroke="currentColor" stroke-width="1.8" />
                                </svg>
                            </button>
                        </Show>
                    </div>
                </div>
            </Show>
            {move || {
                let i = open.get()?;
                let (title, note) = spot_text(&slug.get(), i)?;
                let slug = slug.get();
                let total = library().topic(&slug).map_or(1, |t| t.spots.len() + t.layers.len()).max(1);
                Some(
                    view! {
                        <aside class="card" aria-live="polite">
                            <h2><i>{i + 1}</i> {title}</h2>
                            <p><Text rich=note slug /></p>
                            <button type="button" class="shut" aria-label="ปิดรายละเอียด" on:click=move |_| open.set(None)>"✕"</button>
                            <div class="hop">
                                <button type="button" on:click=move |_| open.set(Some((i + total - 1) % total))>"‹ ก่อนหน้า"</button>
                                <span>{i + 1} " / " {total}</span>
                                <button type="button" on:click=move |_| open.set(Some((i + 1) % total))>"ถัดไป ›"</button>
                            </div>
                        </aside>
                    },
                )
            }}
        </section>
    }
}
