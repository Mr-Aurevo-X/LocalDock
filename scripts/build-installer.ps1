#Requires -Version 5.1
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
<#
.SYNOPSIS
  Build the NSIS installer (cargo tauri build) without personal paths in the binary.

.EXAMPLE
  .\scripts\build-installer.ps1
#>

$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "release-rustflags.ps1")
Push-Location -LiteralPath (Join-Path (Split-Path -Parent $PSScriptRoot) "src-tauri")
try {
  & cargo tauri build
  if ($LASTEXITCODE -ne 0) {
    throw "cargo tauri build failed"
  }
} finally {
  Pop-Location
}
