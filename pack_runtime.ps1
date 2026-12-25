# Packs clean DXR 1.0 runtime into dist\RefrakusRuntime_DXR10.zip (dxr10)
# or clean RTX DXR 1.1 runtime into dist\RefrakusRuntime_DXR11.zip (dxr11).
# Strictly excludes data/ (saves), cache/, cache-dxr11/, runtime-dxr11/, logs/, *.bak*, game-dir.txt, and Aura Launcher.exe
param(
    [ValidateSet('dxr10', 'dxr11')]
    [string]$Mode = 'dxr10'
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$dxr10Src = 'C:\GTA6_Emu\larp-runtime\x\Larp'
$dxr11Root = 'C:\GTA6_Emu\vodka-src'
$stage = Join-Path $root "build\runtime_stage_$Mode"
New-Item -ItemType Directory -Force (Join-Path $root 'dist') | Out-Null

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $stage 'bin') | Out-Null

$rv = ([regex]::Match((Get-Content (Join-Path $root 'version.py') -Raw), 'APP_VERSION\s*=\s*"([^"]+)"')).Groups[1].Value

if ($Mode -eq 'dxr10') {
    $outZip = Join-Path $root 'dist\RefrakusRuntime_DXR10.zip'
    if (-not (Test-Path (Join-Path $dxr10Src 'bin\refrakus.exe'))) {
        throw "Patched refrakus.exe not found at $dxr10Src\bin\refrakus.exe"
    }

    $binFiles = @('refrakus.exe', 'icon.ico', 'SDL3.dll', 'SDL3-LICENSE.txt', 'LICENSE', 'bindings.ini', 'ViceHook.dll', 'vise_core.dll', 'xinput1_4.dll', 'vise-bundle.json', 'vise.ini', '.vise-install-manifest.json', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll')
    foreach ($f in $binFiles) {
        $p = Join-Path $dxr10Src "bin\$f"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$f") -Force }
    }

    $binDirs = @('D3D12', 'fsr', 'licenses', 'mfg', 'plugins', 'profiles', 'scripts', 'streamline', 'tools', 'xess', 'shader-replace')
    foreach ($d in $binDirs) {
        $p = Join-Path $dxr10Src "bin\$d"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$d") -Recurse -Force }
    }

    $rootFiles = @('options.ini', 'controls.example.ini', 'BUILD.txt')
    foreach ($f in $rootFiles) {
        $p = Join-Path $dxr10Src $f
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage $f) -Force }
    }

    Set-Content -Path (Join-Path $stage 'runtime-version.txt') -Value $rv -Encoding ASCII
} else {
    $outZip = Join-Path $root 'dist\RefrakusRuntime_DXR11.zip'
    $rtxExe = Join-Path $dxr11Root 'target\release\vodka.exe'
    if (-not (Test-Path $rtxExe)) {
        throw "Built DXR 1.1 binary not found at $rtxExe"
    }

    Copy-Item $rtxExe (Join-Path $stage 'bin\refrakus-rtx.exe') -Force

    $ico = Join-Path $root 'assets\icon.ico'
    if (Test-Path $ico) { Copy-Item $ico (Join-Path $stage 'bin\icon.ico') -Force }
    foreach ($lic in @('LICENSE', 'THIRD-PARTY-NOTICES')) {
        $lp = Join-Path $dxr11Root $lic
        if (Test-Path $lp) { Copy-Item $lp (Join-Path $stage $lic) -Force }
    }

    $sharedBinFiles = @('SDL3.dll', 'SDL3-LICENSE.txt', 'bindings.ini', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll')
    foreach ($f in $sharedBinFiles) {
        $p = Join-Path $dxr10Src "bin\$f"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$f") -Force }
    }

    $sharedBinDirs = @('D3D12', 'dlss', 'fsr')
    foreach ($d in $sharedBinDirs) {
        $p = Join-Path $dxr10Src "bin\$d"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$d") -Recurse -Force }
    }

    $rtxSr = Join-Path $dxr11Root 'target\shader-replace'
    if (Test-Path $rtxSr) {
        Copy-Item $rtxSr (Join-Path $stage 'bin\shader-replace') -Recurse -Force
    }

    Set-Content -Path (Join-Path $stage 'runtime-dxr11-version.txt') -Value $rv -Encoding ASCII
}

if (Test-Path $outZip) { Remove-Item $outZip -Force }
Write-Host "Compressing $outZip..." -ForegroundColor Cyan
Compress-Archive -Path "$stage\*" -DestinationPath $outZip -CompressionLevel Optimal -Force
Remove-Item $stage -Recurse -Force

$sz = [math]::Round((Get-Item $outZip).Length / 1MB, 2)
Write-Host "PACKED: $outZip ($sz MB)" -ForegroundColor Green
