@echo off
title SaifCord V2 Setup
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\setup.ps1"
if errorlevel 1 (
  echo.
  echo Setup failed. Review the error above.
) else (
  echo.
  echo Setup completed.
)
pause
