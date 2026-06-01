@echo off
setlocal enabledelayedexpansion

echo ============================================
echo Nexus V2 EV Code Signing Script
echo ============================================

set "BUILD_DIR=.\src-tauri\target\release"
set "EXE=%BUILD_DIR%\nexus.exe"
set "TIMESTAMP_URL=http://timestamp.digicert.com"

:: Check for signtool
where signtool >nul 2>nul
if errorlevel 1 (
    echo ERROR: signtool.exe not found in PATH.
    echo Please install Windows SDK or add signtool to PATH.
    exit /b 1
)

:: Check for executable
if not exist "%EXE%" (
    echo ERROR: Release binary not found at %EXE%
    echo Run 'cargo tauri build --release' first.
    exit /b 1
)

echo Signing: %EXE%

:: Sign with SHA256
signtool sign ^
    /fd SHA256 ^
    /a ^
    /tr %TIMESTAMP_URL% ^
    /td SHA256 ^
    /v ^
    "%EXE%"

if errorlevel 1 (
    echo ERROR: Signing failed.
    exit /b 1
)

echo.
echo ============================================
echo Verification
echo ============================================

signtool verify /pa /v "%EXE%"

if errorlevel 1 (
    echo ERROR: Signature verification failed.
    exit /b 1
)

echo.
echo ============================================
echo SUCCESS: Binary signed and verified.
echo ============================================

:: Optional: Submit to Riot whitelist
echo.
echo To submit to Riot's 3rd-party tool whitelist, visit:
echo https://support-riotgames.com/hc/en-us/requests/new?ticket_form_id=694150

endlocal
pause
