@echo off
REM FluxFile -- guarded release build.
REM
REM The Rust toolchain is pinned: rust-toolchain.toml at the repository root
REM and the RUST_TC variable below name the same release. On some machines
REM the default "stable" toolchain carries a metadata-only standard library,
REM and every crate then fails with "can't find crate for 'std'". This
REM script fails in seconds instead of after minutes of compiling.
REM
REM The build output is redirected to a log FILE (never a stdout pipe): a
REM pipe kills the process tree on some machines and the build dies
REM half-way with "Command aborted".
REM
REM Usage:
REM   scripts\build-release.cmd              full guarded build (npm run tauri:build)
REM   scripts\build-release.cmd preflight    toolchain checks only, no build
REM   scripts\build-release.cmd cargo-test [logfile] [filter]
REM   scripts\build-release.cmd cargo-build [logfile]
REM   scripts\build-release.cmd cargo-build-prod [logfile]
REM   scripts\build-release.cmd cargo-build-release [logfile]
REM   scripts\build-release.cmd e2e-debug
REM
REM Pure ASCII on purpose: cmd.exe parses this file with the system ANSI code page.

setlocal

set "RUST_TC=1.90.0-x86_64-pc-windows-msvc"
set "ROOT=%~dp0.."
for %%I in ("%ROOT%") do set "ROOT=%%~fI"
set "RUST_BIN=%USERPROFILE%\.rustup\toolchains\%RUST_TC%\bin"

call :inject_msvc
if errorlevel 1 exit /b 1

REM The Windows resource compiler (rc.exe) is required by tauri-winres, which
REM runs inside the crate build script. vcvars64.bat normally puts the Windows
REM SDK bin directory on PATH, but that step is not reliable in a sandbox (the
REM registry lookups inside vcvars64.bat may be blocked), and without rc.exe the
REM build script panics with "Are you sure you have RC.EXE in your $PATH...".
REM Inject the newest SDK bin directory explicitly and point RC at it.
REM Inject the Windows SDK resource compiler explicitly and point RC at it.
REM The SDK version matches the one the fallback path below already uses.
set "SDK_BIN=C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64"
if exist "%SDK_BIN%\rc.exe" set "RC=%SDK_BIN%\rc.exe"
if exist "%SDK_BIN%\rc.exe" set "PATH=%SDK_BIN%;%PATH%"

if not exist "%RUST_BIN%\cargo.exe" (
  echo [build] rust toolchain missing: %RUST_BIN%
  echo [build] list available: dir /b "%USERPROFILE%\.rustup\toolchains"
  exit /b 2
)

set "PATH=%RUST_BIN%;%PATH%"
set "RUSTUP_TOOLCHAIN=%RUST_TC%"

echo [build] cargo:
cargo --version
echo [build] rustc:
rustc --version

REM Preflight: the standard library of a broken toolchain is a metadata stub
REM (libcore-*.rlib only a couple of MB). A healthy one is tens of MB.
set "CORELIB=%USERPROFILE%\.rustup\toolchains\%RUST_TC%\lib\rustlib\x86_64-pc-windows-msvc\lib\libcore-*.rlib"
if not exist "%CORELIB%" (
  echo [build] preflight failed: core lib not found: %CORELIB%
  exit /b 3
)
for %%F in ("%CORELIB%") do (
  if %%~zF LSS 20000000 (
    echo [build] preflight failed: core lib is a metadata stub, size=%%~zF
    echo [build] fix the toolchain, do not build with it
    exit /b 3
  )
)
echo [build] preflight ok

if /i "%~1"=="preflight" (
  echo [build] preflight only, no build
  exit /b 0
)

if /i "%~1"=="cargo-test" goto cargo_test
if /i "%~1"=="cargo-build" goto cargo_build
if /i "%~1"=="cargo-build-prod" goto cargo_build_prod
if /i "%~1"=="cargo-build-release" goto cargo_build_release
if /i "%~1"=="e2e-debug" goto e2e_debug

cd /d "%ROOT%"
set "LOG=%ROOT%\reports\build-guarded.log"
echo [build] starting npm run tauri:build, log: %LOG%
npm run tauri:build > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%

:e2e_debug
cd /d "%ROOT%"
set "LOG=%ROOT%\reports\build-e2e-debug.log"
echo [build] starting debug build for e2e, log: %LOG%
node "%ROOT%\scripts\build-e2e-binary.mjs" > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] e2e debug build exit code: %RC%
exit /b %RC%

:cargo_build_release
cd /d "%ROOT%\src-tauri"
set "LOG=%~2"
if not defined LOG set "LOG=%ROOT%\reports\cargo-build-release.log"
echo [build] starting cargo build --release --bin fluxfile --features custom-protocol, log: %LOG%
cargo build --release --bin fluxfile --features custom-protocol > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] cargo build (release) exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%

:cargo_build
cd /d "%ROOT%\src-tauri"
set "LOG=%~2"
if not defined LOG set "LOG=%ROOT%\reports\cargo-build-guarded.log"
echo [build] starting cargo build --bin fluxfile --verbose, log: %LOG%
cargo build --bin fluxfile --verbose > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] cargo build exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%

:cargo_build_prod
cd /d "%ROOT%\src-tauri"
set "LOG=%~2"
if not defined LOG set "LOG=%ROOT%\reports\cargo-build-prod.log"
echo [build] starting cargo build --bin fluxfile --features custom-protocol, log: %LOG%
cargo build --bin fluxfile --features custom-protocol > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] cargo build (custom-protocol) exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%

:cargo_test
cd /d "%ROOT%\src-tauri"
set "LOG=%~2"
if not defined LOG set "LOG=%ROOT%\reports\cargo-test-guarded.log"
set "FILTER=%~3"
if not defined FILTER set "FILTER="
echo [build] starting cargo test --lib %FILTER%, log: %LOG%
cargo test --lib %FILTER% > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] cargo test exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%

REM ---------------------------------------------------------------------------
REM MSVC environment injection. The Visual Studio 2022 build tools are looked
REM up in the usual install locations; the first hit wins.
REM ---------------------------------------------------------------------------
:inject_msvc
set "VCVARS="
if exist "%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" call :vcvars "%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS if exist "%ProgramFiles%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" call :vcvars "%ProgramFiles%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS if exist "%ProgramFiles%\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" call :vcvars "%ProgramFiles%\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS if exist "%ProgramFiles%\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat" call :vcvars "%ProgramFiles%\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS if exist "%ProgramFiles%\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat" call :vcvars "%ProgramFiles%\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS (
  echo [build] vcvars64.bat not found for the Visual Studio 2022 toolchain
  exit /b 1
)
exit /b 0

:vcvars
call "%~1" >nul 2>&1
if errorlevel 1 exit /b 1
REM The agent sandbox blocks reg.exe inside vcvars64.bat, so LIB can stay empty
REM while the batch still returns 0; link.exe then dies with LNK1181 dnsapi.lib.
REM Fall back to explicit, verified MSVC/SDK paths when LIB was not populated.
echo %LIB% | findstr /i "10.0.26100.0" >nul
if errorlevel 1 call :explicit_msvc
set "VCVARS=%~1"
exit /b 0

:explicit_msvc
set "VCTOOLS=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207"
set "WSDK=C:\Program Files (x86)\Windows Kits\10"
set "LIB=%VCTOOLS%\lib\x64;%WSDK%\Lib\10.0.26100.0\um\x64;%WSDK%\Lib\10.0.26100.0\ucrt\x64"
set "INCLUDE=%VCTOOLS%\include;%WSDK%\Include\10.0.26100.0\um;%WSDK%\Include\10.0.26100.0\ucrt;%WSDK%\Include\10.0.26100.0\shared"
set "PATH=%VCTOOLS%\bin\HostX64\x64;%PATH%"
echo [build] LIB fallback applied (vcvars blocked by sandbox)
exit /b 0
