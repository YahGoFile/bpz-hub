@echo off
REM Downloads the newest BPZ Hub installer (built by GitHub) and runs it.
REM No Node, Rust or C++ tools needed. Takes under a minute.
title Install BPZ Hub
echo Downloading the newest BPZ Hub...
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -UseBasicParsing 'https://github.com/YahGoFile/bpz-hub/releases/download/latest/BPZ-Hub-Setup.exe' -OutFile \"$env:TEMP\BPZ-Hub-Setup.exe\""
if errorlevel 1 goto :error
echo Starting the installer...
start "" /wait "%TEMP%\BPZ-Hub-Setup.exe"
exit /b 0

:error
echo.
echo Couldn't download it. Check the internet connection, or open
echo https://github.com/YahGoFile/bpz-hub/releases and run BPZ-Hub-Setup.exe from there.
pause
exit /b 1
