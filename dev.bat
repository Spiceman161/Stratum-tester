@echo off
REM Quick launch script for StratumTester development

echo Initializing Visual Studio 2022 environment...
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"

echo.
echo Starting StratumTester in development mode...
cd /d "%~dp0src-tauri"
cargo tauri dev

pause
