# Build axon3d.dll into repo-local target/ for Qt linking.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
Set-Location $root
cargo build -p axon3d-ffi --release
Write-Host "Output: $env:CARGO_TARGET_DIR\release\axon3d.dll"
