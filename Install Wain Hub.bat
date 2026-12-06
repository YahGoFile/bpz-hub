@echo off
REM Downloads the newest Wain Hub installer (built by GitHub) and runs it.
REM No Node, Rust or C++ tools needed. Takes under a minute.
title Install Wain Hub
echo Downloading the newest Wain Hub...
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -UseBasicParsing 'https://github.com/YahGoFile/bpz-hub/releases/download/latest/Wain-Hub-Setup.exe' -OutFile \"$env:TEMP\Wain-Hub-Setup.exe\""
if errorlevel 1 goto :error
echo Starting the installer...
start "" /wait "%TEMP%\Wain-Hub-Setup.exe"
exit /b 0

:error
echo.
echo Couldn't download it. Check the internet connection, or open
echo https://github.com/YahGoFile/bpz-hub/releases and run Wain-Hub-Setup.exe from there.
pause
exit /b 1
