@echo off
setlocal

set "BASEDIR=%~dp0"
cd /d "%BASEDIR%"

echo Starting dev mode... Press Ctrl+C to stop.
echo.
call npm run tauri dev
pause
