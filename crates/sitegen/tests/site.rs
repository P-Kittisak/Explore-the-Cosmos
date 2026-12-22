use std::path::{Path, PathBuf};
use te_content::Library;
use te_sitegen::serve::resolve;
use te_sitegen::{base_of, esc, pages, render, write_site};

const TEMPLATE: &str = "<!doctype html><html><head><base href=\"/repo/\" /><title>x</title><!--head--></head><body><!--static--></body></html>";

#[test]
fn every_route_has_a_full_page() {
    let lib = Library::load().unwrap();
    let pages = pages(&lib);
    assert_eq!(pages.len(), lib.topics.len() + 6);
    let saturn = pages.iter().find(|p| p.path == "topic/saturn/").unwrap();
    let html = render(TEMPLATE, saturn, "https://x.github.io", "/repo/").unwrap();
    assert!(html.contains("<title>ดาวเสาร์ (Saturn) | ท่องเอกภพ</title>"));
    assert!(html.contains("href=\"https://x.github.io/repo/topic/saturn/\""));
    assert!(html.contains("https://doi.org/10.1038/s41550-021-01448-3"));
    assert!(html.contains("<main id=\"static\">"));
    assert!(!html.contains("<!--"));
}

/// ลิงก์ภายในทุกอันในหน้า static ต้องมีหน้าปลายทางจริง
#[test]
fn internal_links_resolve() {
    let lib = Library::load().unwrap();
    let pages = pages(&lib);
    for p in &pages {
        for link in p.body.split("href=\"").skip(1).map(|s| s.split('"').next().unwrap()) {
            if !link.starts_with("https://") {
                assert!(pages.iter().any(|q| q.path == link), "{} -> {link}", p.path);
            }
        }
    }
}

#[test]
fn site_can_be_written_twice() {
    let root = std::env::temp_dir().join(format!("te-sitegen-{}", std::process::id()));
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("index.html"), TEMPLATE).unwrap();
    let n = write_site(&dist, "https://x.github.io/").unwrap();
    assert_eq!(write_site(&dist, "").unwrap(), n);
    for f in ["index.html", "404.html", ".nojekyll", "sitemap.xml", "topic/moon/index.html", "galaxies/index.html"] {
        assert!(dist.join(f).is_file(), "{f}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn template_without_slots_is_an_error() {
    let lib = Library::load().unwrap();
    assert!(render("<title>x</title>", &pages(&lib)[0], "", "/").is_err());
    assert_eq!(base_of(TEMPLATE), Some("/repo/"));
    assert_eq!(esc("a<b & \"c\""), "a&lt;b &amp; &quot;c&quot;");
}

#[test]
fn server_never_leaves_its_folder() {
    let root = Path::new("site");
    let ok = |u: &str, f: &str| assert_eq!(resolve(root, "/repo/", u), Some(PathBuf::from("site").join(f)), "{u}");
    ok("/repo/", "index.html");
    ok("/repo/topic/moon/?x=1", "topic/moon/index.html");
    ok("/repo/assets/a.webp", "assets/a.webp");
    for bad in [
        "/",
        "/other/",
        "/repo/../secret",
        "/repo/%2e%2e/secret",
        "/repo/..%5csecret",
        "/repo/C:/x",
        "/repo//etc",
        "/repo/%zz",
    ] {
        assert_eq!(resolve(root, "/repo/", bad), None, "{bad}");
    }
}
