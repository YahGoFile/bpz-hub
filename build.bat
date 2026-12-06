@echo off
REM Builds the Wain Hub installer on this PC. Double-click to run.
REM Quicker: "Install Wain Hub.bat" downloads the installer GitHub already built.
cd /d "%~dp0"
title Wain Hub build

call scripts\ensure-tools.bat
if errorlevel 1 goto :error

echo.
echo === Installing app packages ===
REM Skipped when nothing changed since last time.
fc /b package-lock.json node_modules\.package-lock.json >nul 2>nul
if errorlevel 1 (
  call npm ci --no-audit --no-fund --prefer-offline
  if errorlevel 1 goto :error
)

REM Tests run on GitHub for every change, so the PC build skips them.
REM Run "build.bat test" to run them here too.
if /i "%~1"=="test" (
  echo.
  echo === Running tests ===
  call npm test
  if errorlevel 1 goto :error
  cargo test --workspace
  if errorlevel 1 goto :error
)

echo.
echo === Building the app (first build 4-8 minutes, then about 1 minute) ===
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
