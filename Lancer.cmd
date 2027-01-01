@echo off
REM SPDX-License-Identifier: GPL-3.0-or-later
REM Copyright (C) 2026 Mr-Aurevo-X
setlocal
cd /d "%~dp0"

REM Zip de release : l'exe est a cote de ce fichier.
if exist "localdock.exe" (
  start "" "localdock.exe"
  exit /b 0
)

if exist "target\release\localdock.exe" (
  start "" "target\release\localdock.exe"
  exit /b 0
)
if exist "target\debug\localdock.exe" (
  start "" "target\debug\localdock.exe"
  exit /b 0
)

where cargo >nul 2>&1
if errorlevel 1 (
  echo cargo introuvable. Installe Rust, ou compile PC Command Dev d'abord.
  pause
  exit /b 1
)

cargo run -p localdock
exit /b %ERRORLEVEL%
