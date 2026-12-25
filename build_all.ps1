# Native Rust build for RefrakusLauncher.exe and RefrakusLauncher_Setup.exe (zero PyInstaller!)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$nativeDir = Join-Path $root 'native'
$distDir = Join-Path $root 'dist'
$payload = Join-Path $root 'payload.zip'

Set-Location $root
New-Item -ItemType Directory -Force $distDir | Out-Null

Stop-Process -Name 'RefrakusLauncher', 'RefrakusLauncher_Setup' -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400

# Ensure payload.zip exists as placeholder before building RefrakusLauncher (required by include_bytes! in setup_main.rs)
if (-not (Test-Path $payload)) {
    Compress-Archive -Path (Join-Path $root 'assets\icon.ico') -DestinationPath $payload -Force
}

Write-Host "=== [1/3] Compiling native Rust RefrakusLauncher.exe ===" -ForegroundColor Cyan
Push-Location $nativeDir
cargo build --release --bin RefrakusLauncher
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Failed to build RefrakusLauncher.exe" }
Pop-Location

Copy-Item (Join-Path $nativeDir 'target\release\RefrakusLauncher.exe') (Join-Path $distDir 'RefrakusLauncher.exe') -Force
$desktopExe = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RefrakusLauncher.exe'
if (Test-Path $desktopExe) {
    Copy-Item (Join-Path $distDir 'RefrakusLauncher.exe') $desktopExe -Force
    Write-Host "Synced Desktop copy: $desktopExe" -ForegroundColor DarkGreen
}

Write-Host "=== [2/3] Packing payload.zip ===" -ForegroundColor Cyan
if (Test-Path $payload) { Remove-Item $payload -Force }
Compress-Archive -Path @(
    (Join-Path $distDir 'RefrakusLauncher.exe'),
    (Join-Path $root 'assets\icon.ico')
) -DestinationPath $payload -CompressionLevel Optimal -Force

Write-Host "=== [3/3] Compiling native Rust RefrakusLauncher_Setup.exe ===" -ForegroundColor Cyan
Push-Location $nativeDir
cargo build --release --bin RefrakusLauncher_Setup
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Failed to build RefrakusLauncher_Setup.exe" }
Pop-Location

Copy-Item (Join-Path $nativeDir 'target\release\RefrakusLauncher_Setup.exe') (Join-Path $distDir 'RefrakusLauncher_Setup.exe') -Force

Write-Host ""
Write-Host "DONE (Native Rust)!" -ForegroundColor Green
Get-ChildItem "$distDir\*.exe" | Select-Object Name, @{N='SizeMB';E={[math]::Round($_.Length/1MB, 2)}}, LastWriteTime
