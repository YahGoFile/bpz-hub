@echo off
REM Builds the BPZ Hub installer. Double-click to run.
cd /d "%~dp0"
title BPZ Hub build

call scripts\ensure-tools.bat
if errorlevel 1 goto :error

echo.
echo === Installing app packages ===
call npm install
if errorlevel 1 goto :error

echo.
echo === Running tests ===
call npm test
if errorlevel 1 goto :error
cargo test --workspace
if errorlevel 1 goto :error

echo.
echo === Building the app (the first build takes 5-15 minutes) ===
call npm run tauri build
if errorlevel 1 goto :error

echo.
echo Done. The installer is in target\release\bundle\nsis
if exist "target\release\bundle\nsis" explorer "target\release\bundle\nsis"
if exist "src-tauri\target\release\bundle\nsis" explorer "src-tauri\target\release\bundle\nsis"
pause
exit /b 0

:error
echo.
echo Build stopped. Scroll up to the first red error, or send Claude a screenshot.
pause
exit /b 1
