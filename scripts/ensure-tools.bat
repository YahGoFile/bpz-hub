@echo off
REM ==========================================================================
REM  Checks that Node.js, Rust and the C++ build tools are installed.
REM  Offers to install anything missing with winget (asks first).
REM  Called by dev.bat and build.bat. Exit code 0 = ready to build.
REM ==========================================================================

REM Fresh installs aren't on PATH until a new window opens, so add the
REM usual install folders for this window straight away.
if exist "%USERPROFILE%\.cargo\bin" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if exist "%ProgramFiles%\nodejs" set "PATH=%ProgramFiles%\nodejs;%PATH%"

call :check
if not defined MISSING (
  echo All build tools found.
  exit /b 0
)

echo.
echo  Wain Hub needs these to build, and they aren't installed yet:
echo    %MISSING%
echo.
where winget >nul 2>nul
if errorlevel 1 goto :manual

echo  They can be installed now with winget (Windows' own installer).
echo  The C++ build tools take about 5-10 minutes (only the parts Rust needs).
echo  Windows may ask for permission once or twice.
echo.
choice /c YN /m "Install them now"
if errorlevel 2 goto :manual

call :has_node
if errorlevel 1 (
  echo.
  echo === Installing Node.js LTS ===
  winget install -e --id OpenJS.NodeJS.LTS --accept-package-agreements --accept-source-agreements
)

call :has_msvc
if errorlevel 1 (
  echo.
  echo === Installing Microsoft C++ Build Tools ^(needed by Rust^) ===
  winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-package-agreements --accept-source-agreements --override "--wait --passive --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.22621"
)

call :has_cargo
if errorlevel 1 (
  echo.
  echo === Installing Rust ===
  winget install -e --id Rustlang.Rustup --accept-package-agreements --accept-source-agreements
)

REM Pick up the new installs in this window.
if exist "%USERPROFILE%\.cargo\bin" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if exist "%ProgramFiles%\nodejs" set "PATH=%ProgramFiles%\nodejs;%PATH%"

REM rustup is installed but has no compiler yet: get the standard one.
call :has_cargo
if errorlevel 1 if exist "%USERPROFILE%\.cargo\bin\rustup.exe" (
  echo.
  echo === Setting up the Rust compiler ===
  "%USERPROFILE%\.cargo\bin\rustup.exe" set profile minimal
  "%USERPROFILE%\.cargo\bin\rustup.exe" default stable-msvc
)

call :check
if not defined MISSING (
  echo.
  echo All build tools installed.
  exit /b 0
)
echo.
echo  Still missing: %MISSING%
echo  Close this window and double-click the .bat again ^(a new window sees
echo  newly installed programs^). If it still fails, restart the PC once.
exit /b 1

:manual
echo  Install them yourself, then double-click the .bat again:
echo    Node.js LTS:          https://nodejs.org
echo    C++ Build Tools:      https://visualstudio.microsoft.com/visual-cpp-build-tools/
echo                          ^(tick "Desktop development with C++"^)
echo    Rust:                 https://rustup.rs
exit /b 1

REM --------------------------------------------------------------------------
:check
set "MISSING="
call :has_node
if errorlevel 1 set "MISSING=%MISSING% Node.js,"
call :has_msvc
if errorlevel 1 set "MISSING=%MISSING% C++ Build Tools,"
call :has_cargo
if errorlevel 1 set "MISSING=%MISSING% Rust,"
exit /b 0

:has_node
node --version >nul 2>nul
exit /b %errorlevel%

:has_cargo
cargo --version >nul 2>nul
exit /b %errorlevel%

:has_msvc
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" exit /b 1
set "VCPATH="
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VCPATH=%%i"
if defined VCPATH exit /b 0
exit /b 1
