# ท่องเอกภพ Implementation Plan

> **For agentic workers:** ทำทีละ task ด้วย superpowers:executing-plans

**Goal:** เว็บดาราศาสตร์ 3D ภาษาไทยที่ทุกหัวข้อหมุนดูได้และมีแหล่งอ้างอิง ขึ้น GitHub Pages ได้

**Architecture:** `content` อ่านไฟล์เนื้อหา, `scenes` คำนวณว่าแต่ละเฟรมมีอะไรบ้าง (ไม่รู้จักเบราว์เซอร์ จึงทดสอบบนเครื่องได้), `web` วาดด้วย WebGL2 และทำหน้าจอ, `sitegen` สร้างหน้า HTML ของทุกหัวข้อ

**Tech Stack:** Rust 1.100 edition 2024, Leptos 0.8 CSR, glow, glam, Trunk, GitHub Actions

**Spec:** docs/superpowers/specs/2026-12-23-tong-ekkaphop-design.md

## Global Constraints
- ทุกหัวข้อมีแหล่งอ้างอิงอย่างน้อย 2 แหล่ง และ URL เป็น https
- ทุกหัวข้อมีฉาก 3D และจุดรายละเอียดอย่างน้อย 2 จุด
- ใช้ใต้ path ย่อยได้ (`/ชื่อ-repo/`)
- เครื่องมือทั้งหมดอยู่ใน `.tools` ไม่แก้ PATH ของเครื่อง

## Review Focus
- เปิดลิงก์ตรงเข้าหัวข้อย่อยใต้ path ย่อย: ต้องไม่ 404 (sitegen test)
- เครื่องไม่มี WebGL2: เนื้อหายังอ่านได้ (ตรวจในเบราว์เซอร์)
- เลื่อนตัวปรับไปสุดทั้งสองด้าน: ฉากต้องไม่มี NaN (scenes test)
- จอมือถือ: ข้อความไม่ล้น และเลื่อนอ่านได้โดยไม่ไปหมุนฉาก (ตรวจในเบราว์เซอร์)
- ค้นหาทั้งไทย อังกฤษ และชื่อรหัสอย่าง M31 (content test)

### Task 1: content
`parse(&str) -> Result<Vec<Topic>, String>`, `library() -> &'static Library`, `search(q) -> Vec<&Topic>`
- [ ] เทสต์: อ่านรูปแบบไฟล์, แจ้งบรรทัดที่ผิด, อ้างแหล่งที่ไม่มีต้องล้ม, slug ไม่ซ้ำ, ลิงก์ภายในมีจริง
### Task 2: scenes
`build(scene: &str, topic: &Topic) -> Option<Scene>`; `Scene { params, camera, draw(&mut Frame, &Ctx) }`; Kepler solver
- [ ] เทสต์: ตำแหน่งดาวเทียบ JPL, ทุกหัวข้อวาดได้ที่ค่าต่ำสุด/กลาง/สูงสุดโดยไม่มี NaN, จุดรายละเอียดทุกจุดมีตำแหน่งในฉาก
### Task 3: web (ตัววาด, กล้อง, หน้าจอ, ค้นหา, มือถือ)
- [ ] ตรวจในเบราว์เซอร์: ทุกหัวข้อไม่มี error และภาพไม่ว่าง
### Task 4: เนื้อหาทั้งหมดและแหล่งอ้างอิง
- [ ] ตรวจลิงก์แหล่งอ้างอิงทุกอันว่าเปิดได้และชื่อเรื่องตรง
### Task 5: sitegen, README, GitHub Actions
- [ ] เทสต์: ทุก route มีไฟล์ มีชื่อเรื่อง และมีแหล่งอ้างอิงใน HTML
