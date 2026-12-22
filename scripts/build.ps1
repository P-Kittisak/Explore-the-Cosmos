# build เว็บทั้งหมดลง crates\web\dist แล้วเปิดด้วย start.cmd ครั้งแรกใช้เวลาหลายนาที
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
if (-not (Get-Command trunk -ErrorAction SilentlyContinue)) { throw 'ยังไม่ได้ติดตั้งเครื่องมือ รัน scripts\setup.ps1 ก่อน' }

# cargo และ trunk เขียนความคืบหน้าทาง stderr ซึ่งไม่ใช่ข้อผิดพลาด ดูผลจาก exit code แทน
$ErrorActionPreference = 'Continue'
Push-Location -LiteralPath "$root\crates\web"
trunk build --release
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { Write-Host 'build หน้าเว็บไม่สำเร็จ' -ForegroundColor Red; exit $code }

Push-Location -LiteralPath $root
# ถ้า start.cmd เปิดค้างอยู่ Windows จะไม่ให้เขียนทับไฟล์โปรแกรม
cargo build --release -p te-sitegen
$code = $LASTEXITCODE
if ($code -eq 0) {
    & "$root\target\release\te-sitegen.exe" build "$root\crates\web\dist"
    $code = $LASTEXITCODE
}
Pop-Location
if ($code -ne 0) { Write-Host 'สร้างหน้า HTML ไม่สำเร็จ' -ForegroundColor Red; exit $code }
Write-Host 'build เสร็จแล้ว เปิดดูด้วย start.cmd'
