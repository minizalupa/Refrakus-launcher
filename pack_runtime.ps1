# Packs clean patched NVIDIA Larp Runtime into dist\LarpRuntime_NVIDIA.zip (dxr10)
# or clean Refrakus RTX DXR 1.1 runtime into dist\LarpRuntime_RTX_DXR11.zip (dxr11).
# Strictly excludes data/ (saves), cache/, cache-dxr11/, logs/, *.bak*, and game-dir.txt
param(
    [ValidateSet('dxr10', 'dxr11')]
    [string]$Mode = 'dxr10'
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$auraSrc = 'C:\GTA6_Emu\larp-runtime\x\Larp'
$vodkaRoot = 'C:\GTA6_Emu\vodka-src'
$stage = Join-Path $root "build\runtime_stage_$Mode"
New-Item -ItemType Directory -Force (Join-Path $root 'dist') | Out-Null

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $stage 'bin') | Out-Null

$rv = ([regex]::Match((Get-Content (Join-Path $root 'version.py') -Raw), 'APP_VERSION\s*=\s*"([^"]+)"')).Groups[1].Value

if ($Mode -eq 'dxr10') {
    $outZip = Join-Path $root 'dist\LarpRuntime_NVIDIA.zip'
    if (-not (Test-Path (Join-Path $auraSrc 'bin\refrakus.exe'))) {
        throw "Patched refrakus.exe not found at $auraSrc\bin\refrakus.exe"
    }

    $binFiles = @('refrakus.exe', 'icon.ico', 'SDL3.dll', 'SDL3-LICENSE.txt', 'LICENSE', 'bindings.ini', 'ViceHook.dll', 'vise_core.dll', 'xinput1_4.dll', 'vise-bundle.json', 'vise.ini', '.vise-install-manifest.json', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll')
    foreach ($f in $binFiles) {
        $p = Join-Path $auraSrc "bin\$f"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$f") -Force }
    }

    $binDirs = @('D3D12', 'dlss', 'dlss-int8', 'fsr', 'licenses', 'mfg', 'optiscaler', 'plugins', 'profiles', 'scripts', 'streamline', 'tools', 'xess', 'shader-replace')
    foreach ($d in $binDirs) {
        $p = Join-Path $auraSrc "bin\$d"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$d") -Recurse -Force }
    }

    $rootFiles = @('options.ini', 'controls.example.ini', 'BUILD.txt')
    foreach ($f in $rootFiles) {
        $p = Join-Path $auraSrc $f
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage $f) -Force }
    }

    Set-Content -Path (Join-Path $stage 'runtime-version.txt') -Value $rv -Encoding ASCII
} else {
    $outZip = Join-Path $root 'dist\LarpRuntime_RTX_DXR11.zip'
    $vodkaExe = Join-Path $vodkaRoot 'target\release\vodka.exe'
    if (-not (Test-Path $vodkaExe)) {
        throw "Built Vodka DXR 1.1 binary not found at $vodkaExe"
    }

    # Main rebranded DXR 1.1 executable
    Copy-Item $vodkaExe (Join-Path $stage 'bin\refrakus-rtx.exe') -Force

    # Launcher icon & license notices
    $ico = Join-Path $root 'assets\icon.ico'
    if (Test-Path $ico) { Copy-Item $ico (Join-Path $stage 'bin\icon.ico') -Force }
    foreach ($lic in @('LICENSE', 'THIRD-PARTY-NOTICES')) {
        $lp = Join-Path $vodkaRoot $lic
        if (Test-Path $lp) { Copy-Item $lp (Join-Path $stage $lic) -Force }
    }

    # Required runtime DLLs (SDL3, VC++, D3D12 Agility, DLSS, FSR) — strictly NO shader-replace-softrt, NO optiscaler, NO cache/logs/saves
    $sharedBinFiles = @('SDL3.dll', 'SDL3-LICENSE.txt', 'bindings.ini', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll')
    foreach ($f in $sharedBinFiles) {
        $p = Join-Path $auraSrc "bin\$f"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$f") -Force }
    }

    $sharedBinDirs = @('D3D12', 'dlss', 'fsr')
    foreach ($d in $sharedBinDirs) {
        $p = Join-Path $auraSrc "bin\$d"
        if (Test-Path $p) { Copy-Item $p (Join-Path $stage "bin\$d") -Recurse -Force }
    }

    # Clean Vodka shader-replace (if compiled)
    $vodkaSr = Join-Path $vodkaRoot 'target\shader-replace'
    if (Test-Path $vodkaSr) {
        Copy-Item $vodkaSr (Join-Path $stage 'bin\shader-replace') -Recurse -Force
    }

    Set-Content -Path (Join-Path $stage 'runtime-dxr11-version.txt') -Value $rv -Encoding ASCII
}

if (Test-Path $outZip) { Remove-Item $outZip -Force }
Write-Host "Compressing $outZip..." -ForegroundColor Cyan
Compress-Archive -Path "$stage\*" -DestinationPath $outZip -CompressionLevel Optimal -Force
Remove-Item $stage -Recurse -Force

$sz = [math]::Round((Get-Item $outZip).Length / 1MB, 2)
Write-Host "PACKED: $outZip ($sz MB)" -ForegroundColor Green
