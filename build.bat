@echo off
setlocal EnableDelayedExpansion
title DankEFT - Release Build

:: Ensure working directory is the project root
cd /d "%~dp0"

:: Ensure cargo is in PATH when launched by double-clicking in Explorer
if exist "%USERPROFILE%\.cargo\bin" (
    set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
)

echo ============================================================
echo   DankEFT Release Builder (x86_64-pc-windows-msvc)
echo ============================================================
echo.

where cargo >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo [ERROR] cargo.exe was not found in PATH or %%USERPROFILE%%\.cargo\bin
    echo.
    pause
    exit /b 1
)

echo [INFO] Compiling release DLL...
echo.
cargo build --release

if %ERRORLEVEL% neq 0 (
    echo.
    echo ============================================================
    echo   [FAILED] Build failed with error code %ERRORLEVEL%
    echo ============================================================
    echo.
    pause
    exit /b %ERRORLEVEL%
)

set "DLL_PATH="
if exist "target\x86_64-pc-windows-msvc\release\dank_eft.dll" (
    set "DLL_PATH=target\x86_64-pc-windows-msvc\release\dank_eft.dll"
) else if exist "target\release\dank_eft.dll" (
    set "DLL_PATH=target\release\dank_eft.dll"
)

echo.
echo ============================================================
echo   [SUCCESS] Build completed!
if defined DLL_PATH (
    copy /Y "!DLL_PATH!" "dank_eft.dll" >nul
    echo   Output : %~dp0!DLL_PATH!
    echo   Copied : %~dp0dank_eft.dll
)
echo ============================================================
echo.
pause

