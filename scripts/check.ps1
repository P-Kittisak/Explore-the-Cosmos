# ตรวจโค้ดและเนื้อหาทั้งโปรเจค  เพิ่ม -Links เพื่อตรวจลิงก์แหล่งอ้างอิงทุกลิงก์ด้วย (ต้องต่อเน็ตและมี Node.js)
param([switch]$Links)
. "$PSScriptRoot\env.ps1"
$failed = @()
Push-Location -LiteralPath $root
cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { $failed += 'fmt' }
cargo clippy --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'clippy' }
cargo clippy -p te-web --target wasm32-unknown-unknown -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'clippy (wasm)' }
cargo test
if ($LASTEXITCODE -ne 0) { $failed += 'test' }
if ($Links) {
    node scripts/check-sources.mjs
    if ($LASTEXITCODE -ne 0) { $failed += 'links' }
}
Pop-Location
if ($failed) { Write-Host "ไม่ผ่าน: $($failed -join ', ')" -ForegroundColor Red; exit 1 }
Write-Host 'ผ่านทั้งหมด' -ForegroundColor Green
