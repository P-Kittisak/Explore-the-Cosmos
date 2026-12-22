# เปิดใช้เครื่องมือใน .tools เฉพาะหน้าต่างนี้ ไม่แก้ PATH ของเครื่อง:  . .\scripts\env.ps1
$root = Split-Path -Parent $PSScriptRoot
$tools = Join-Path $root '.tools'
$env:RUSTUP_HOME = "$tools\rustup"
$env:CARGO_HOME = "$tools\cargo"
$env:CARGO_TARGET_DIR = "$root\target"
if ($env:PATH -notlike "*$tools\cargo\bin*") {
    $env:PATH = "$tools\cargo\bin;$tools\mingw64\bin;$tools\bin;$env:PATH"
}
