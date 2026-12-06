@echo off
REM Runs Wain Hub in development mode (live reload). Double-click to run.
cd /d "%~dp0"
title Wain Hub dev

call scripts\ensure-tools.bat
if errorlevel 1 goto :error

if not exist node_modules (
  echo.
  echo === Installing app packages ===
  call npm install
  if errorlevel 1 goto :error
)

echo.
echo === Starting Wain Hub (the first start takes 5-15 minutes to compile) ===
call npm run tauri dev
if errorlevel 1 goto :error
exit /b 0

:error
echo.
echo Something went wrong. Scroll up to the first red error, or send Claude a screenshot.
pause
exit /b 1
