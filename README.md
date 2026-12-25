# Refrakus Launcher

By **@refrakus** · [Releases](https://github.com/minizalupa/Refrakus-launcher/releases/latest)

**Native Rust + WebView2 DX12 Runtime Launcher & Config Manager by @refrakus.**

Lightweight native utility (~4 MB) for configuring and launching DX12 runtimes on NVIDIA GPUs — supporting both DXR 1.0 fallback cards (4–6 GB VRAM, e.g. `GTX 1650`, `GTX 1660 Super`) and hardware DXR 1.1 RTX cards (`RTX 3050 6 GB`, `RTX 30xx 8–10 GB`, `RTX 30xx 12+ GB`).

## Legal & Open-Source Notice

> This repository contains **only** the open-source launcher UI, configuration manager, and Windows installer.
>
> - **Does NOT host, distribute, or link to any copyrighted assets or third-party binaries.**
> - Independent open-source utility; not affiliated with NVIDIA or any third-party publisher.
> - Users must supply their own legally obtained application files and runtime.

## Presets

| Preset | Resolution / VRAM | Details |
| --- | --- | --- |
| **Potato (Max FPS)** | `1280×720`, `1600 MB` | Soft-RT fallback mode with minimal shadows, volumetrics, and reflections |
| **GTX 1650 (4 GB)** | `1280×720`, `1600 MB` | `1 level down` textures, DXR 1.0 fallback, Reflex Boost |
| **GTX 1660 Super (6 GB)** | `1664×936`, `1700 MB` | `1 level down` textures, DXR 1.0 fallback, highlight roll-off `0.85` |
| **RTX 3050 (6 GB)** | `1920×1080`, `1800 MB` | Hardware DXR 1.1, DLSS Balanced, `1 level down` textures |
| **RTX 30xx (8–10 GB)** | `1920×1080`, `3000 MB` | Hardware DXR 1.1, DLSS Quality, default textures |
| **RTX 30xx (12+ GB)** | `1920×1080`, `4200 MB` | Hardware DXR 1.1, DLSS Quality, default textures |
| **Auto-Detect PC** | Auto (DXGI) | Detects GPU model, VRAM, and DXR 1.1 support automatically |

## Features

- Native Rust binary (~4 MB); WebView2 cache and config stored in `%LOCALAPPDATA%\Refrakus-launcher\`.
- Separate **DXR 1.0 Runtime** (`RefrakusRuntime_DXR10.zip`) and **RTX DXR 1.1 Runtime** (`RefrakusRuntime_DXR11.zip`) with isolated shader caches (`cache` vs `cache-dxr11`) and shared `data\` directory.
- Optional automatic cleanup of old builds, installers, and `.bak`/`.old` files on update (or interactive confirmation modal).
- Auto-updates and version rollback via GitHub `releases.atom`.
- English / Russian UI switch.

## Install

1. Download **`RefrakusLauncher_Setup.exe`** from [Releases](https://github.com/minizalupa/Refrakus-launcher/releases/latest).
2. Run the installer (`RefrakusLauncher.exe` will be placed on your Desktop and Start Menu).
3. Pick a preset in **Graphics**, verify your folder paths, and click **PLAY**.

## Build from Source

Requires Rust (MSVC x64) and PowerShell 5.1+:

```powershell
.\build_all.ps1
```
