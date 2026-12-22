//! เติมหน้า HTML ให้ครบทุกเส้นทางหลัง Trunk สร้างเว็บเสร็จ
//!
//! แต่ละหน้ามีชื่อเรื่อง คำอธิบาย และเนื้อหาเต็มอยู่ใน HTML จึงอ่านได้แม้ไม่มี JavaScript
//! และเครื่องมือค้นหากับการแชร์ลิงก์เห็นเนื้อหาจริง

pub mod serve;

use std::fmt::Write as _;
use std::path::Path;
use te_content::{Block, Category, Library, Rich, Span, Topic, plain};

pub const SITE: &str = "ท่องเอกภพ";

pub struct Page {
    /// path ใต้รากเว็บ เช่น `topic/saturn/`
    pub path: String,
    pub title: String,
    pub description: String,
    pub body: String,
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// ลิงก์ภายในทั้งหมดเป็นแบบอ้างอิง `<base>` จึงใช้ได้ทั้งที่รากโดเมนและ path ย่อย
fn rich(r: &Rich) -> String {
    let mut out = String::new();
    for s in r {
        let _ = match s {
            Span::Text(t) => write!(out, "{}", esc(t)),
            Span::Bold(t) => write!(out, "<strong>{}</strong>", esc(t)),
            Span::Cite(i) => write!(out, "<sup>[{}]</sup>", i + 1),
            Span::Link { slug, text } => write!(out, "<a href=\"topic/{slug}/\">{}</a>", esc(text)),
        };
    }
    out
}

fn topic(lib: &Library, t: &Topic) -> Page {
    let mut b = String::new();
    let _ = write!(
        b,
        "<p><a href=\"{}/\">{}</a></p><h1>{}</h1><p lang=\"en\">{}</p><p>{}</p>",
        t.category.slug(),
        t.category.title(),
        esc(&t.th),
        esc(&t.en),
        rich(&t.lead)
    );
    if !t.facts.is_empty() {
        b.push_str("<dl>");
        for f in &t.facts {
            let _ = write!(b, "<dt>{}</dt><dd>{}</dd>", esc(&f.label), rich(&f.value));
        }
        b.push_str("</dl>");
    }
    for (title, items) in [
        ("จุดรายละเอียด", t.spots.iter().map(|s| (&s.title, &s.note)).collect::<Vec<_>>()),
        ("โครงสร้างภายใน", t.layers.iter().map(|l| (&l.name, &l.note)).collect()),
    ] {
        if !items.is_empty() {
            let _ = write!(b, "<h2>{title}</h2><ul>");
            for (name, note) in items {
                let _ = write!(b, "<li><strong>{}</strong> {}</li>", esc(name), rich(note));
            }
            b.push_str("</ul>");
        }
    }
    for s in &t.sections {
        let _ = write!(b, "<h2>{}</h2><p>({})</p>", esc(&s.title), s.level.label());
        for block in &s.blocks {
            match block {
                Block::Para(r) => {
                    let _ = write!(b, "<p>{}</p>", rich(r));
                }
                Block::List(items) => {
                    b.push_str("<ul>");
                    for i in items {
                        let _ = write!(b, "<li>{}</li>", rich(i));
                    }
                    b.push_str("</ul>");
                }
                Block::Equation { formula, note } => {
                    let _ = write!(b, "<p><code>{}</code> {}</p>", esc(formula), rich(note));
                }
            }
        }
    }
    b.push_str("<h2>แหล่งอ้างอิง</h2><ol>");
    for s in t.sources.iter().filter_map(|k| lib.source(k)) {
        let _ = write!(b, "<li><a href=\"{}\">{}</a> {}</li>", esc(&s.url), esc(&s.title), esc(&s.by));
    }
    b.push_str("</ol>");
    Page {
        path: format!("topic/{}/", t.slug),
        title: format!("{} ({}) | {SITE}", t.th, t.en),
        description: plain(&t.lead),
        body: b,
    }
}

fn list<'a>(topics: impl IntoIterator<Item = &'a Topic>) -> String {
    let mut b = String::from("<ul>");
    for t in topics {
        let _ = write!(b, "<li><a href=\"topic/{}/\">{} ({})</a></li>", t.slug, esc(&t.th), esc(&t.en));
    }
    b + "</ul>"
}

/// ทุกหน้าของเว็บ หน้าแรกมี path ว่าง
pub fn pages(lib: &Library) -> Vec<Page> {
    let mut home = format!("<h1>{SITE}</h1><p>แบบจำลอง 3 มิติของระบบสุริยะ กาแล็กซี และปรากฏการณ์บนท้องฟ้า พร้อมแหล่งอ้างอิง</p>");
    let mut out = Vec::new();
    for c in Category::ALL {
        let _ = write!(home, "<h2><a href=\"{}/\">{}</a></h2><p>{}</p>", c.slug(), c.title(), c.blurb());
        home += &list(lib.in_category(c));
        let mut body = format!("<h1>{}</h1><p>{}</p>", c.title(), c.blurb());
        for (group, topics) in lib.groups(c) {
            let _ = write!(body, "<h2>{}</h2>{}", esc(group), list(topics));
        }
        out.push(Page {
            path: format!("{}/", c.slug()),
            title: format!("{} | {SITE}", c.title()),
            description: c.blurb().into(),
            body,
        });
    }
    home += "<p><a href=\"sources/\">แหล่งอ้างอิงทั้งหมด</a></p>";
    let mut sources = String::from("<h1>แหล่งอ้างอิงและวิธีจัดทำ</h1><ul>");
    for s in &lib.sources {
        let _ = write!(sources, "<li><a href=\"{}\">{}</a> {}</li>", esc(&s.url), esc(&s.title), esc(&s.by));
    }
    sources += "</ul>";
    out.insert(
        0,
        Page {
            path: String::new(),
            title: format!("{SITE}: แบบจำลอง 3 มิติของระบบสุริยะ กาแล็กซี และปรากฏการณ์"),
            description: format!("สำรวจ {} หัวข้อดาราศาสตร์ด้วยแบบจำลอง 3 มิติที่หมุนดูได้ พร้อมแหล่งอ้างอิงทุกหน้า", lib.topics.len()),
            body: home,
        },
    );
    out.push(Page {
        path: "sources/".into(),
        title: format!("แหล่งอ้างอิงและวิธีจัดทำ | {SITE}"),
        description: format!("แหล่งอ้างอิง {} รายการที่ใช้ในเว็บ", lib.sources.len()),
        body: sources,
    });
    out.extend(lib.topics.iter().map(|t| topic(lib, t)));
    out
}

/// ใส่เนื้อหาของหน้าลงในแม่แบบที่ Trunk สร้างไว้
pub fn render(template: &str, page: &Page, origin: &str, base: &str) -> Result<String, String> {
    const HEAD: &str = "<!--head-->";
    const BODY: &str = "<!--static-->";
    if !template.contains(HEAD) || !template.contains(BODY) {
        return Err("index.html ไม่มีช่อง <!--head--> หรือ <!--static--> ให้ build ด้วย trunk ใหม่ก่อน".into());
    }
    let start = template.find("<title>").ok_or("ไม่มี <title>")?;
    let end = template.find("</title>").ok_or("ไม่มี </title>")? + "</title>".len();
    let (title, text) = (esc(&page.title), esc(&page.description));
    let mut head = format!(
        "<meta name=\"description\" content=\"{text}\" />\n    \
         <meta property=\"og:type\" content=\"article\" />\n    \
         <meta property=\"og:site_name\" content=\"{SITE}\" />\n    \
         <meta property=\"og:title\" content=\"{title}\" />\n    \
         <meta property=\"og:description\" content=\"{text}\" />"
    );
    if !origin.is_empty() {
        let url = format!("{origin}{base}{}", page.path);
        let _ = write!(
            head,
            "\n    <link rel=\"canonical\" href=\"{url}\" />\n    \
             <meta property=\"og:url\" content=\"{url}\" />\n    \
             <meta property=\"og:image\" content=\"{origin}{base}assets/share.jpg\" />\n    \
             <meta name=\"twitter:card\" content=\"summary_large_image\" />"
        );
    }
    let html = format!("{}<title>{title}</title>{}", &template[..start], &template[end..]);
    Ok(html.replacen(HEAD, &head, 1).replacen(BODY, &format!("<main id=\"static\">{}</main>", page.body), 1))
}

/// path ย่อยที่เว็บถูกสร้างไว้ อ่านจาก `<base href>`
pub fn base_of(template: &str) -> Option<&str> {
    let rest = &template[template.find("<base href=\"")? + 12..];
    Some(&rest[..rest.find('"')?])
}

pub fn write_site(dist: &Path, origin: &str) -> Result<usize, String> {
    let io = |e: std::io::Error| format!("{}: {e}", dist.display());
    let index = dist.join("index.html");
    // เก็บแม่แบบเดิมไว้ เพื่อให้สั่งซ้ำได้โดยไม่ต้อง build ใหม่
    let keep = dist.with_file_name("template.html");
    let current = std::fs::read_to_string(&index).map_err(io)?;
    let template = if current.contains("<!--static-->") {
        std::fs::write(&keep, &current).map_err(io)?;
        current
    } else {
        std::fs::read_to_string(&keep).map_err(io)?
    };
    let base = base_of(&template).unwrap_or("/").to_string();
    let origin = origin.trim_end_matches('/');
    let lib = Library::load()?;
    let pages = pages(&lib);
    let mut map = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for p in &pages {
        let dir = dist.join(&p.path);
        std::fs::create_dir_all(&dir).map_err(io)?;
        std::fs::write(dir.join("index.html"), render(&template, p, origin, &base)?).map_err(io)?;
        let _ = writeln!(map, "<url><loc>{origin}{base}{}</loc></url>", p.path);
    }
    let missing = Page {
        path: "404.html".into(),
        title: format!("ไม่พบหน้านี้ | {SITE}"),
        description: "ไม่พบหน้าที่ต้องการ".into(),
        body: format!("<h1>ไม่พบหน้านี้</h1><p><a href=\"{base}\">กลับหน้าแรก</a></p>"),
    };
    std::fs::write(dist.join("404.html"), render(&template, &missing, "", &base)?).map_err(io)?;
    std::fs::write(dist.join(".nojekyll"), "").map_err(io)?;
    if !origin.is_empty() {
        std::fs::write(dist.join("sitemap.xml"), map + "</urlset>\n").map_err(io)?;
        std::fs::write(
            dist.join("robots.txt"),
            format!("User-agent: *\nAllow: /\nSitemap: {origin}{base}sitemap.xml\n"),
        )
        .map_err(io)?;
    }
    Ok(pages.len())
}
