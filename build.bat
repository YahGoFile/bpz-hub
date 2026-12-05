@echo off
REM Builds the BPZ Hub installer.
cd /d "%~dp0"
call npm install || goto :error
call npm test || goto :error
cargo test --workspace || goto :error
call npm run tauri build || goto :error
echo.
echo Done. Installer: src-tauri\target\release\bundle\nsis\
explorer "src-tauri\target\release\bundle\nsis"
pause
goto :eof
:error
echo.
echo Build failed. Scroll up for the first error.
pause
