# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
<#
.SYNOPSIS
  Dot-source before a release build so no personal path ends up in localdock.exe.

.DESCRIPTION
  rustc writes the source paths of every crate into the binary (panic locations),
  and the MSVC linker writes the full path of the .pdb. On Windows those paths
  contain the user name (C:\Users\<name>\.cargo\registry\...). This remaps the
  user profile, Cargo and rustup homes and the checkout to neutral prefixes, and
  keeps only the .pdb file name.

  CARGO_ENCODED_RUSTFLAGS (flags separated by 0x1F) is used instead of RUSTFLAGS
  so that paths containing spaces still work.

.EXAMPLE
  . .\scripts\release-rustflags.ps1
  cargo build --release -p localdock
#>

$checkout = Split-Path -Parent $PSScriptRoot
$remaps = [System.Collections.Generic.List[string]]::new()
# rustc applies the last matching prefix, so the most specific paths come last.
if ($env:USERPROFILE) { $remaps.Add("$($env:USERPROFILE)=~") }
if ($env:CARGO_HOME) { $remaps.Add("$($env:CARGO_HOME)=cargo-home") }
if ($env:RUSTUP_HOME) { $remaps.Add("$($env:RUSTUP_HOME)=rustup-home") }
$remaps.Add("$checkout=LocalDock")

$flags = [System.Collections.Generic.List[string]]::new()
if ($env:CARGO_ENCODED_RUSTFLAGS) {
  $flags.AddRange([string[]]$env:CARGO_ENCODED_RUSTFLAGS.Split([char]0x1F))
} elseif ($env:RUSTFLAGS) {
  $flags.AddRange([string[]]($env:RUSTFLAGS -split '\s+' | Where-Object { $_ }))
}
foreach ($remap in $remaps) {
  $flag = "--remap-path-prefix=$remap"
  if (-not $flags.Contains($flag)) { $flags.Add($flag) }
}
$pdbFlag = "-Clink-arg=/PDBALTPATH:%_PDB%"
if (-not $flags.Contains($pdbFlag)) { $flags.Add($pdbFlag) }

$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1F
Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
Write-Host "== release build: source paths remapped ($($remaps.Count) prefixes) =="
