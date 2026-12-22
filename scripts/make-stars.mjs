// สร้าง crates/web/assets/stars.bin จากแคตตาล็อกฮิปปาร์คอส (คลังข้อมูล ESA)
// ใช้: node scripts/make-stars.mjs            ดึงข้อมูลใหม่จาก ESA
//      node scripts/make-stars.mjs a.csv ...  ใช้ไฟล์ CSV ที่มีอยู่ (hip,ra,de,vmag,b_v)
// ดาวละ 6 ไบต์ เรียงจากสว่างไปจาง: RA u16, Dec i16, โชติมาตร u8, ดัชนีสี B−V u8
import { readFileSync, writeFileSync } from "node:fs";

const SLICES = ["vmag<6.5", "vmag>=6.5 AND vmag<7.4", "vmag>=7.4 AND vmag<8.0", "vmag>=8.0 AND vmag<8.6", "vmag>=8.6 AND vmag<9.0"];
async function fetchSlice(where) {
  const q = new URLSearchParams({ REQUEST: "doQuery", LANG: "ADQL", FORMAT: "csv", QUERY: `SELECT hip,ra,de,vmag,b_v FROM public.hipparcos WHERE ${where}` });
  const r = await fetch(`https://gea.esac.esa.int/tap-server/tap/sync?${q}`, { signal: AbortSignal.timeout(60000) });
  const text = await r.text();
  if (!r.ok || !text.startsWith("hip,")) throw new Error(`ESA ตอบกลับผิดปกติ (${r.status}) สำหรับ ${where}`);
  return text;
}
const files = process.argv.slice(2);
const parts = files.length ? files.map((f) => readFileSync(f, "utf8")) : await Promise.all(SLICES.map(fetchSlice));
const stars = parts
  .flatMap((t) => t.trim().split(/\r?\n/).slice(1))
  .map((l) => l.split(","))
  .filter((c) => c[1] && c[2] && c[3])
  .map(([hip, ra, de, v, bv]) => ({ hip: +hip, ra: +ra, de: +de, v: +v, bv: bv ? +bv : 0.6 }))
  .sort((a, b) => a.v - b.v || a.hip - b.hip);
if (stars.length < 80000) throw new Error(`ได้ดาวแค่ ${stars.length} ดวง ข้อมูลไม่ครบ`);
const byte = (x) => Math.max(0, Math.min(255, Math.round(x)));
const out = Buffer.alloc(stars.length * 6);
stars.forEach((s, i) => {
  out.writeUInt16LE(Math.round((s.ra / 360) * 65536) % 65536, i * 6);
  out.writeInt16LE(Math.round((s.de / 90) * 32767), i * 6 + 2);
  out[i * 6 + 4] = byte((s.v + 2) * 20);
  out[i * 6 + 5] = byte((s.bv + 0.5) * 80);
});
writeFileSync(new URL("../crates/web/assets/stars.bin", import.meta.url), out);
console.log(`${stars.length} ดวง ${out.length} ไบต์`);
