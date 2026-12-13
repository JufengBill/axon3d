# Build axon3d.dll into repo-local target/ for Qt linking.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
Set-Location $root
cargo build -p axon3d-ffi --release
$rel = Join-Path $env:CARGO_TARGET_DIR 'release'
$dll = Join-Path $rel 'axon3d.dll'
$implib = Join-Path $rel 'axon3d.dll.lib'
$msvcLib = Join-Path $rel 'axon3d.lib'
if (Test-Path $implib) {
    Copy-Item -Force $implib $msvcLib
    Write-Host "Import lib: $msvcLib (from axon3d.dll.lib)"
}
Write-Host "Output: $dll"
