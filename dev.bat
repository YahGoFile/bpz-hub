@echo off
REM Runs BPZ Hub in development mode (live reload).
cd /d "%~dp0"
if not exist node_modules call npm install || goto :error
call npm run tauri dev
goto :eof
:error
echo.
echo Something went wrong. Is Node.js installed? https://nodejs.org
pause
