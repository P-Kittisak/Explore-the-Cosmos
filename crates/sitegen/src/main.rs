use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "ใช้:
  te-sitegen build <โฟลเดอร์ dist> [https://ชื่อ.github.io]   เติมหน้า HTML ให้ครบทุกหัวข้อ
  te-sitegen serve <โฟลเดอร์ dist> [พอร์ต]                    เปิดดูในเครื่อง (ค่าเริ่มต้น 4180)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["build", dist] => te_sitegen::write_site(&PathBuf::from(dist), "").map(|n| println!("สร้างแล้ว {n} หน้า")),
        ["build", dist, origin] => {
            te_sitegen::write_site(&PathBuf::from(dist), origin).map(|n| println!("สร้างแล้ว {n} หน้า"))
        }
        ["serve", dist] => serve(dist, "4180"),
        ["serve", dist, port] => serve(dist, port),
        _ => Err(HELP.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn serve(dist: &str, port: &str) -> Result<(), String> {
    let root = PathBuf::from(dist);
    let port = port.parse().map_err(|_| format!("พอร์ตไม่ถูกต้อง: {port}"))?;
    let index = std::fs::read_to_string(root.join("index.html")).map_err(|e| format!("ยังไม่มีเว็บใน {dist}: {e}"))?;
    let base = te_sitegen::base_of(&index).unwrap_or("/").to_string();
    te_sitegen::serve::run(root, base, port)
}
