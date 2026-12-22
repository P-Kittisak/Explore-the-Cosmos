// ตรวจแหล่งอ้างอิงทุกอัน: ลิงก์เปิดได้ และชื่อเรื่องตรงกับที่ต้นทาง (Crossref, arXiv หรือ <title> ของหน้า)
// ใช้: node scripts/check-sources.mjs
import { readFileSync } from "node:fs";
const file = new URL("../crates/content/data/sources.txt", import.meta.url);
const rows = readFileSync(file, "utf8").split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("//")).map((l) => l.split(" | "));
const words = (s) => new Set(s.toLowerCase().replace(/<[^>]*>/g, " ").normalize("NFKD").replace(/[^a-z0-9ก-๙]+/g, " ").split(" ").filter((w) => w.length > 0));
const get = (u, ms = 25000) => fetch(u, { redirect: "follow", signal: AbortSignal.timeout(ms), headers: { "user-agent": "Mozilla/5.0 (link checker)", accept: "text/html,application/json,*/*" } });
async function real(url) {
  let m;
  if ((m = url.match(/^https:\/\/doi\.org\/(.+)/))) {
    const r = await get("https://api.crossref.org/works/" + encodeURIComponent(m[1]));
    if (!r.ok) return [r.status, ""];
    const j = (await r.json()).message;
    return [200, [j.title, j.subtitle].flat().filter(Boolean).join(" ")];
  }
  const r = await get(url);
  const html = await r.text();
  const t = html.match(/<meta[^>]+(?:og:title|citation_title)"[^>]+content="([^"]*)"/i)?.[1] ?? "";
  return [r.status, t + " " + (html.match(/<title[^>]*>([^<]*)/i)?.[1] ?? "") + " " + (html.match(/<h1[^>]*>([\s\S]*?)<\/h1>/i)?.[1] ?? "")];
}
const queue = [...rows];
const bad = [];
let ok = 0;
await Promise.all(Array.from({ length: 12 }, async () => {
  for (let row; (row = queue.shift()); ) {
    const [key, title, , url] = row;
    let res;
    for (let i = 0; i < 5; i++) {
      try { res = await real(url); if (res[0] !== 429 && res[0] < 500) break; } catch (e) { res = [String(e.cause?.code ?? e.name), ""]; }
      await new Promise((s) => setTimeout(s, 1500 * (i + 1)));
    }
    const [status, found] = res;
    const want = [...words(title)], have = words(found);
    const share = want.filter((w) => have.has(w)).length / Math.max(1, want.length);
    if (status === 200 && share >= 0.25) ok++;
    else bad.push(`${key}\n    status ${status} ตรง ${(share * 100).toFixed(0)}%  ${url}\n    เรา:  ${title}\n    จริง: ${found.replace(/\s+/g, " ").trim().slice(0, 150)}`);
  }
}));
console.log(`ผ่าน ${ok}/${rows.length}`);
if (bad.length) { console.log("ต้องดู:\n" + bad.sort().join("\n")); process.exitCode = 1; }
