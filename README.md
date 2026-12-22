# ท่องเอกภพ

เว็บดาราศาสตร์ภาษาไทยที่เขียนด้วย Rust ทั้งหมด มี 140 หัวข้อ แต่ละหัวข้อเป็นแบบจำลอง 3 มิติที่หมุนและซูมได้ พร้อมแหล่งอ้างอิงที่กดไปอ่านต่อได้

- **ระบบสุริยะ** 58 หัวข้อ: ดวงอาทิตย์ ดาวเคราะห์ ดาวเคราะห์แคระ ดวงจันทร์ ดาวเคราะห์น้อย ดาวหาง และการผ่าดูชั้นภายใน
- **กาแล็กซี** 24 หัวข้อ
- **ปรากฏการณ์** 46 หัวข้อ: อุปราคา วงจรชีวิตดาว หลุมดำ สัมพัทธภาพ บิกแบง สสารมืด และอื่นๆ
- **ความรู้** 12 หัวข้อ

## เปิดดูในเครื่อง

เปิด PowerShell ในโฟลเดอร์นี้ แล้วรันครั้งแรกครั้งเดียว:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1   # ติดตั้งเครื่องมือลง .tools (ไม่แตะส่วนอื่นของเครื่อง)
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
```

จากนั้นดับเบิลคลิก `start.cmd` เบราว์เซอร์จะเปิด <http://127.0.0.1:4180/> ถ้าแก้โค้ดหรือเนื้อหา ให้ปิดหน้าต่าง `start.cmd` แล้วรัน `build.ps1` ใหม่

## เอาขึ้นเว็บสาธารณะ (ฟรี ด้วย GitHub Pages)

1. สมัครหรือเข้าสู่ระบบที่ <https://github.com> แล้วสร้าง repository ใหม่ที่ <https://github.com/new> เลือก **Public** และไม่ต้องติ๊กเพิ่มไฟล์ใดๆ
2. ใน repository นั้น ไปที่ **Settings → Pages → Build and deployment → Source** แล้วเลือก **GitHub Actions**
3. กลับมาที่โฟลเดอร์นี้ แล้วรันคำสั่งด้านล่าง โดยแทน `ชื่อผู้ใช้` และ `ชื่อ-repo` ครั้งแรกจะมีหน้าต่างให้ล็อกอิน GitHub

   ```powershell
   git remote add origin https://github.com/ชื่อผู้ใช้/ชื่อ-repo.git
   git push -u origin main
   ```

4. ดูความคืบหน้าที่แท็บ **Actions** เมื่อเสร็จ เว็บจะอยู่ที่ `https://ชื่อผู้ใช้.github.io/ชื่อ-repo/`

หลังจากนี้ทุกครั้งที่ `git push` เว็บจะตรวจ build และอัปเดตเอง ถ้าตรวจไม่ผ่าน เว็บเดิมจะยังอยู่

สิ่งที่ควรรู้ก่อนเผยแพร่: repository แบบ Public เปิดให้ทุกคนเห็นโค้ดและประวัติ commit รวมถึงอีเมลที่ตั้งไว้ใน git ถ้าไม่อยากให้เห็นอีเมล ให้ใช้อีเมล noreply จาก <https://github.com/settings/emails>

## โครงสร้าง

| ส่วน | หน้าที่ |
| --- | --- |
| [crates/content](crates/content) | เนื้อหาและแหล่งอ้างอิงทั้งหมด ([วิธีแก้เนื้อหา](crates/content/data/README.md)) |
| [crates/scenes](crates/scenes) | ฉาก 3 มิติและการคำนวณฟิสิกส์ ไม่ขึ้นกับเบราว์เซอร์จึงทดสอบได้ตรงๆ |
| [crates/web](crates/web) | หน้าเว็บ (Leptos) และตัววาดภาพ WebGL2 |
| [crates/sitegen](crates/sitegen) | สร้างหน้า HTML ให้ทุกหัวข้อ และเซิร์ฟเวอร์สำหรับดูในเครื่อง |

ตรวจทั้งโปรเจค: `scripts\check.ps1` เพิ่ม `-Links` เพื่อตรวจลิงก์แหล่งอ้างอิงทุกลิงก์ (ต้องมี Node.js)

## ข้อมูลและสิทธิ์การใช้

- ดาวฉากหลัง 82,984 ดวงมาจากแคตตาล็อกฮิปปาร์คอสของ ESA สร้างใหม่ได้ด้วย `node scripts/make-stars.mjs`
- ทางช้างเผือกฉากหลัง: NASA/Goddard Space Flight Center Scientific Visualization Studio, [Deep Star Maps 2020](https://svs.gsfc.nasa.gov/4851/), ข้อมูล ESA/Gaia/DPAC
- แผนที่ดาวเคราะห์: [Solar System Scope](https://www.solarsystemscope.com/textures/) (CC BY 4.0) แผนที่ดวงจันทร์อื่นๆ: NASA/JPL และ USGS
- รายการครบทุกชิ้นอยู่ที่หน้า "แหล่งอ้างอิง" ของเว็บ
