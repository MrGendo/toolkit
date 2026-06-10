@echo off
setlocal enabledelayedexpansion

set "BASEDIR=%~dp0"
set "EXE=%BASEDIR%src-tauri\target\release\lightweight-toolkit.exe"

if exist "%EXE%" goto :run

echo ============================================================
echo  First run - building release binary...
echo  This may take 2-3 minutes. Please wait.
echo ============================================================
echo.

echo [1/2] Installing frontend dependencies...
cd /d "%BASEDIR%"
call npm install
if !errorlevel! neq 0 (
    echo ERROR: npm install failed.
    pause
    exit /b 1
)

echo.
echo [2/2] Building application (frontend + Rust backend)...
cd /d "%BASEDIR%"
call npx tauri build
if !errorlevel! neq 0 (
    echo ERROR: Build failed.
    pause
    exit /b 1
)

echo.
echo Build complete!

:run
echo Starting Lightweight Toolkit...
start "" "%EXE%"
echo Done. You can close this window.
timeout /t 2 /nobreak >NUL
