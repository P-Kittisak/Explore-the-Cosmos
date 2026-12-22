@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist "target\release\te-sitegen.exe" goto notbuilt
if not exist "crates\web\dist\index.html" goto notbuilt
start "" http://127.0.0.1:4180/
"target\release\te-sitegen.exe" serve "crates\web\dist" 4180
if errorlevel 1 pause
exit /b
:notbuilt
echo Not built yet. See README.md: run scripts\setup.ps1 and scripts\build.ps1 first.
pause
exit /b 1
