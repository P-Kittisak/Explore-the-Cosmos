//! บทความ รายการหัวข้อ และหน้าแหล่งอ้างอิง

use crate::route::{link, topic_link};
use leptos::prelude::*;
use te_content::{Block, CHECKED, Category, Level, Rich, Span, Topic, library, plain};

/// ข้อความพร้อมลิงก์และเลขอ้างอิง
#[component]
pub fn Text(rich: Rich, #[prop(into)] slug: String) -> impl IntoView {
    let lib = library();
    rich.into_iter()
        .map(|s| match s {
            Span::Text(t) => t.into_any(),
            Span::Bold(t) => view! { <strong>{t}</strong> }.into_any(),
            Span::Link { slug, text } => view! { <a href=topic_link(&slug)>{text}</a> }.into_any(),
            Span::Cite(i) => {
                let source = lib.topic(&slug).and_then(|t| t.sources.get(i)).and_then(|k| lib.source(k));
                source
                    .map(|s| {
                        view! {
                            <a class="cite" href=s.url.as_str() target="_blank" rel="noopener" title=format!("{} ({})", s.title, s.by)>
                                {i + 1}
                            </a>
                        }
                    })
                    .into_any()
            }
        })
        .collect_view()
}

fn host(url: &str) -> &str {
    url.trim_start_matches("https://").split('/').next().unwrap_or(url).trim_start_matches("www.")
}

#[component]
pub fn Article(topic: &'static Topic) -> impl IntoView {
    let lib = library();
    let slug = topic.slug.clone();
    let text = move |r: &Rich| view! { <Text rich=r.clone() slug=slug.clone() /> };
    let open = use_context::<crate::stage::OpenSpot>();
    let row = |i: usize, title: &str| {
        let title = title.to_string();
        view! {
            <li>
                <button type="button" on:click=move |_| {
                    if let Some(o) = open {
                        o.0.set(Some(i));
                    }
                }>
                    <i>{i + 1}</i>
                    {title}
                </button>
            </li>
        }
    };
    let spots = topic.spots.iter().enumerate().map(|(i, s)| row(i, &s.title)).collect_view();
    let n = topic.spots.len();
    let layers = topic
        .layers
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let c = l.color.map(|v| (v * 255.0) as u8);
            let title = l.name.clone();
            let from = if i == 0 { 0.0 } else { topic.layers[i - 1].outer };
            view! {
                <li>
                    <button type="button" on:click=move |_| {
                        if let Some(o) = open {
                            o.0.set(Some(n + i));
                        }
                    }>
                        <i style=format!("background:rgb({},{},{})", c[0], c[1], c[2])></i>
                        {title}
                        <small>{format!("{:.0}–{:.0}% ของรัศมี", from * 100.0, l.outer * 100.0)}</small>
                    </button>
                </li>
            }
        })
        .collect_view();
    let near = lib.groups(topic.category).into_iter().find(|g| g.0 == topic.group).map(|g| g.1).unwrap_or_default();
    let at = near.iter().position(|t| t.slug == topic.slug).unwrap_or(0);
    let step = |t: Option<&&'static Topic>, word: &'static str| {
        t.map(|t| view! { <a href=topic_link(&t.slug)><small>{word}</small>{t.th.as_str()}</a> })
    };
    let (prev, next) = (at.checked_sub(1).and_then(|i| near.get(i)), near.get(at + 1));

    view! {
        <article class="text" style=format!("--accent:{}", topic.accent)>
            <p class="crumb">
                <a href=link(&format!("{}/", topic.category.slug()))>{topic.category.title()}</a>
                " / "
                {topic.group.as_str()}
            </p>
            <h1>{topic.th.as_str()}</h1>
            <p class="en" lang="en">{topic.en.as_str()}</p>
            <p class="lead">{text(&topic.lead)}</p>
            {(!topic.facts.is_empty())
                .then(|| {
                    view! {
                        <dl class="facts">
                            {topic
                                .facts
                                .iter()
                                .map(|f| view! { <div><dt>{f.label.as_str()}</dt><dd>{text(&f.value)}</dd></div> })
                                .collect_view()}
                        </dl>
                    }
                })}
            {(!topic.spots.is_empty())
                .then(|| view! { <h2 class="small">"จุดรายละเอียดบนแบบจำลอง"</h2><ol class="spots">{spots}</ol> })}
            {(!topic.layers.is_empty())
                .then(|| view! { <h2 class="small">"โครงสร้างภายใน"</h2><ol class="spots layers">{layers}</ol> })}
            {topic
                .sections
                .iter()
                .map(|s| {
                    view! {
                        <section>
                            <h2>{s.title.as_str()}</h2>
                            <p class=format!("level {}", s.level.class())>{s.level.label()}</p>
                            {s
                                .blocks
                                .iter()
                                .map(|b| match b {
                                    Block::Para(r) => view! { <p>{text(r)}</p> }.into_any(),
                                    Block::List(items) => {
                                        view! { <ul>{items.iter().map(|r| view! { <li>{text(r)}</li> }).collect_view()}</ul> }
                                            .into_any()
                                    }
                                    Block::Equation { formula, note } => {
                                        view! {
                                            <figure class="eq">
                                                <div class="formula" tabindex="0">{formula.as_str()}</div>
                                                <figcaption>{text(note)}</figcaption>
                                            </figure>
                                        }
                                            .into_any()
                                    }
                                })
                                .collect_view()}
                        </section>
                    }
                })
                .collect_view()}
            {(!topic.see.is_empty())
                .then(|| {
                    view! {
                        <h2 class="small">"อ่านต่อ"</h2>
                        <ul class="see">
                            {topic
                                .see
                                .iter()
                                .filter_map(|s| lib.topic(s))
                                .map(|t| view! { <li><a href=topic_link(&t.slug)>{t.th.as_str()}</a></li> })
                                .collect_view()}
                        </ul>
                    }
                })}
            <h2 class="small" id="refs">"แหล่งอ้างอิง"</h2>
            <ol class="refs">
                {topic
                    .sources
                    .iter()
                    .filter_map(|k| lib.source(k))
                    .map(|s| {
                        view! {
                            <li>
                                <a href=s.url.as_str() target="_blank" rel="noopener">{s.title.as_str()}</a>
                                <small>{s.by.as_str()} " · " {host(&s.url)}</small>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            <p class="note">{te_scenes::provenance(topic)}</p>
            <nav class="steps" aria-label="หัวข้อก่อนหน้าและถัดไป">{step(prev, "ก่อนหน้า")} {step(next, "ถัดไป")}</nav>
        </article>
    }
}

#[component]
pub fn Catalog(category: Category, set_hover: WriteSignal<Option<String>>) -> impl IntoView {
    view! {
        <article class="text catalog">
            <h1>{category.title()}</h1>
            <p class="lead">{category.blurb()}</p>
            {library()
                .groups(category)
                .into_iter()
                .map(|(group, topics)| {
                    view! {
                        <section>
                            <h2 class="small">{group}</h2>
                            <ul>
                                {topics
                                    .into_iter()
                                    .map(|t| {
                                        let slug = t.slug.clone();
                                        let again = slug.clone();
                                        view! {
                                            <li style=format!("--accent:{}", t.accent)>
                                                <a
                                                    href=topic_link(&t.slug)
                                                    on:mouseenter=move |_| set_hover.set(Some(slug.clone()))
                                                    on:focus=move |_| set_hover.set(Some(again.clone()))
                                                >
                                                    <b>{t.th.as_str()}</b>
                                                    <span lang="en">{t.en.as_str()}</span>
                                                </a>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </section>
                    }
                })
                .collect_view()}
        </article>
    }
}

/// พื้นผิวและฟอนต์: (สิ่งที่ใช้, ที่มา, สัญญาอนุญาต, ลิงก์)
const CREDITS: [(&str, &str, &str, &str); 7] = [
    (
        "ดาวฉากหลัง 82,984 ดวง (สว่างกว่าโชติมาตร 9)",
        "แคตตาล็อกฮิปปาร์คอส จากคลังข้อมูลภารกิจไกอาของ ESA ตำแหน่ง ความสว่าง และสีตรงตามที่วัดได้",
        "อ้างอิง ESA 1997, SP-1200",
        "https://www.cosmos.esa.int/web/hipparcos/catalogues",
    ),
    (
        "แผนที่ทางช้างเผือกฉากหลัง",
        "NASA/Goddard Space Flight Center Scientific Visualization Studio, Deep Star Maps 2020 จากข้อมูล Gaia DR2 (ESA/Gaia/DPAC) ปรับขนาดและความสว่าง",
        "ใช้ได้โดยอ้างอิงที่มา",
        "https://svs.gsfc.nasa.gov/4851/",
    ),
    (
        "แผนที่ดาวเคราะห์และดวงจันทร์ของโลก",
        "Solar System Scope (INOVE) ปรับขนาด แปลงไฟล์ และปรับสีเนปจูนตามผลเทียบสีปี 2024",
        "CC BY 4.0",
        "https://www.solarsystemscope.com/textures/",
    ),
    (
        "แผนที่ไอโอ ยูโรปา แกนีมีด คัลลิสโต โฟบอส ดีมอส ซีรีส และเวสตา",
        "USGS Astrogeology Science Center ปรับความสว่างและเติมพื้นที่ว่าง",
        "สาธารณสมบัติ",
        "https://astrogeology.usgs.gov/",
    ),
    (
        "แผนที่บริวารดาวเสาร์ ไทรทัน พลูโต และคารอน",
        "NASA/JPL (PIA18434 ถึง PIA18439, PIA18668, PIA22770, PIA11707, PIA19866) ลดความอิ่มสีและเติมพื้นที่ว่าง",
        "สาธารณสมบัติ",
        "https://images.nasa.gov/",
    ),
    ("ฟอนต์ Chakra Petch", "Cadson Demak", "SIL OFL 1.1", "https://fonts.google.com/specimen/Chakra+Petch"),
    (
        "ฟอนต์ IBM Plex Sans Thai Looped",
        "IBM",
        "SIL OFL 1.1",
        "https://fonts.google.com/specimen/IBM+Plex+Sans+Thai+Looped",
    ),
];

#[component]
pub fn Sources() -> impl IntoView {
    let lib = library();
    view! {
        <article class="text">
            <h1>"แหล่งอ้างอิงและวิธีจัดทำ"</h1>
            <p class="lead">
                {format!("เว็บนี้อ้างอิง {} แหล่ง เลขเล็กท้ายประโยคกดไปที่ต้นทางได้ ตัวเลขที่เปลี่ยนบ่อย เช่น จำนวนดวงจันทร์ ตรวจล่าสุดเมื่อ {CHECKED}", lib.sources.len())}
            </p>
            <h2>"ป้ายระดับความมั่นใจ"</h2>
            <ul class="levels">
                {[
                    (Level::Observed, "มีการสังเกตหรือวัดโดยตรง"),
                    (Level::Supported, "แบบจำลองที่อธิบายหลักฐานได้ดีและทำนายผลได้ แต่ไม่ได้เห็นตรงๆ"),
                    (Level::Open, "ข้อเสนอที่ยังทดสอบไม่ได้ หรือผู้เชี่ยวชาญยังเห็นต่างกัน"),
                ]
                    .into_iter()
                    .map(|(l, note)| view! { <li><span class=format!("level {}", l.class())>{l.label()}</span> {note}</li> })
                    .collect_view()}
            </ul>
            <h2>"แบบจำลองจริงแค่ไหน"</h2>
            <p>
                "ทุกฉากเป็นภาพจำลองที่คำนวณในเบราว์เซอร์ ไม่ใช่ภาพถ่าย ตำแหน่งดาวเคราะห์ใช้องค์ประกอบวงโคจรของ JPL และตัวเลขข้างฉากคำนวณจากสูตรในบทความ ส่วนขนาดและระยะมักย่อหรือขยายให้มองเห็นพร้อมกันได้"
            </p>
            <p>
                "ท้องฟ้าด้านหลังเป็นดาวจริงในตำแหน่งจริง ซูมเข้าแล้วดาวที่จางกว่าจะปรากฏเพิ่ม ส่วนดาวที่จางกว่าโชติมาตร 9 และลายผิวดาวเคราะห์ที่ละเอียดกว่าแผนที่ เป็นลายจำลองที่เติมให้ภาพไม่เบลอ ไม่ใช่ข้อมูลจริง"
            </p>
            <h2>"ภาพพื้นผิวและฟอนต์"</h2>
            <ul class="refs">
                {CREDITS
                    .into_iter()
                    .map(|(what, by, licence, url)| {
                        view! {
                            <li>
                                <a href=url target="_blank" rel="noopener">{what}</a>
                                <small>{by} " · " {licence}</small>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <h2>"แหล่งอ้างอิงทั้งหมด"</h2>
            <ul class="refs">
                {lib
                    .sources
                    .iter()
                    .map(|s| {
                        let used: Vec<_> = lib.topics.iter().filter(|t| t.sources.contains(&s.key)).collect();
                        let n = used.len();
                        view! {
                            <li>
                                <a href=s.url.as_str() target="_blank" rel="noopener">{s.title.as_str()}</a>
                                <small>{s.by.as_str()} " · " {host(&s.url)}</small>
                                <small class="used">
                                    "ใช้ใน "
                                    {used
                                        .into_iter()
                                        .take(4)
                                        .map(|t| view! { <a href=topic_link(&t.slug) title=plain(&t.lead)>{t.th.as_str()}</a> " " })
                                        .collect_view()}
                                    {(n > 4).then(|| format!("และอีก {} หัวข้อ", n - 4))}
                                </small>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </article>
    }
}
