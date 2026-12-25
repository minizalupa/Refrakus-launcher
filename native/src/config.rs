use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};

use crate::common::DEFAULT_GITHUB_REPO;

#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub name: String,
    pub vram_mb: u64,
    pub is_nvidia: bool,
    pub supports_dxr11: bool,
    pub tier_label: String,
}

fn classify_gpu(best_name: String, best_vram: u64) -> GpuInfo {
    let vram_mb = best_vram / (1024 * 1024);
    let low = best_name.to_ascii_lowercase();
    let is_nvidia = low.contains("nvidia") || low.contains("geforce") || low.contains("rtx") || low.contains("gtx");
    // RTX 20/30/40/50 & Radeon RX 6000/7000/9000 & Intel Arc support DXR 1.1 inline RayQuery
    let supports_dxr11 = low.contains("rtx")
        || low.contains("rx 6")
        || low.contains("rx 7")
        || low.contains("rx 9")
        || low.contains("arc ");

    let tier_label = if vram_mb <= 4600 {
        "Low VRAM (≤4 GB)".to_string()
    } else if vram_mb <= 6600 {
        "Mid VRAM (6 GB)".to_string()
    } else if vram_mb <= 10500 {
        "High VRAM (8 GB)".to_string()
    } else {
        "Ultra VRAM (12+ GB)".to_string()
    };

    GpuInfo {
        name: best_name,
        vram_mb,
        is_nvidia,
        supports_dxr11,
        tier_label,
    }
}

#[cfg(windows)]
pub fn detect_primary_gpu() -> GpuInfo {
    let mut best_name = String::from("Unknown GPU");
    let mut best_vram: u64 = 0;

    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut idx = 0u32;
            while let Ok(adapter) = factory.EnumAdapters1(idx) {
                idx += 1;
                if let Ok(desc) = adapter.GetDesc1() {
                    if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                        continue;
                    }
                    let vram = desc.DedicatedVideoMemory as u64;
                    let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
                    let name = String::from_utf16_lossy(&desc.Description[..len]).trim().to_string();
                    if vram > best_vram || (best_vram == 0 && !name.is_empty()) {
                        best_vram = vram;
                        best_name = name;
                    }
                }
            }
        }
    }

    classify_gpu(best_name, best_vram)
}

#[cfg(not(windows))]
pub fn detect_primary_gpu() -> GpuInfo {
    let mut best_name = String::from("Unknown GPU");
    let mut best_vram: u64 = 0;

    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 2 {
                    let mb = parts[1].parse::<u64>().unwrap_or(0);
                    let bytes = mb * 1024 * 1024;
                    if bytes > best_vram || best_vram == 0 {
                        best_vram = bytes;
                        best_name = parts[0].to_string();
                    }
                }
            }
        }
    }

    if best_name == "Unknown GPU" {
        if let Ok(out) = std::process::Command::new("lspci").output() {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    if line.contains("VGA compatible controller") || line.contains("3D controller") {
                        if let Some(idx) = line.find(':') {
                            if let Some(desc) = line[idx + 1..].split_once(':') {
                                best_name = desc.1.trim().to_string();
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    classify_gpu(best_name, best_vram)
}

#[cfg(windows)]
pub const DEFAULT_LARP_DIR: &str = r"C:\Games\Larp";
#[cfg(windows)]
pub const DEFAULT_GAME_DIR: &str = r"C:\Games\Target";

#[cfg(not(windows))]
pub const DEFAULT_LARP_DIR: &str = "larp-runtime";
#[cfg(not(windows))]
pub const DEFAULT_GAME_DIR: &str = "target-dir";

pub const DEFAULT_BINDINGS_INI: &str = "\
# PC Keyboard & Mouse Layout (editable live in F10 -> Controls)\n\
# Live hotkeys: F5 = on-foot mode, F6 = cursor lock, F8 = auto-center, [/] = AimSensitivity\n\
Sensitivity = 0.135\n\
NativeAim = 1\n\
AimSensitivity = 0.0015\n\
InvertY = 0\n\
MenuMouse = 1\n\
Prompts = auto\n\
KeyboardDriving = 1\n\
VehicleAutoCenter = off\n\
NativeActions = 1\n\
WheelWeaponSwitch = 1\n\
Headlights = H\n\
QuickThrow = G\n\
SwitchShoulder = X\n\
Dive = LCtrl\n\
VehicleAim = Mouse2\n\
Handbrake = Space\n\
AircraftYawLeft = Q\n\
AircraftYawRight = E\n\
Focus = CapsLock, Mouse4\n\
RightStickMouse = RAlt\n\
MoveUp = W\n\
MoveDown = S\n\
MoveLeft = A\n\
MoveRight = D\n\
Sprint = LShift\n\
SprintMode = tap\n\
RT = Mouse1\n\
LT = Mouse2\n\
A = Enter\n\
B = R, Backspace\n\
X = Space\n\
Y = F\n\
LB = Tab\n\
RB = Q, Mouse5\n\
LS = LCtrl\n\
RS = C, Mouse3\n\
Menu = Esc, P\n\
View = V\n\
DpadUp = Up\n\
DpadDown = Down, LAlt, Z\n\
DpadLeft = Left, M\n\
DpadRight = E, Right\n\
LookUp = I\n\
LookDown = K\n\
LookLeft = J\n\
LookRight = L\n";

/// Heavy RT shadow & reflection shaders skipped via LARP_LEAVE_OUT in Potato / Max FPS mode.
/// Keeps ScreenProbes & IrradianceCache intact so sky-ambient fallback prevents pitch-black scenes.
pub const POTATO_LEAVE_OUT_HASHES: &str = concat!(
    "559d9f0184e15fe3,",
    "a1b20bc47e3c9597,",
    "17829ac71aab4e8d,",
    "e8c962358d862e3f,",
    "afeea48bbb9913ad,",
    "32ed072b9f845048,",
    "6d7fe7745ab9c6d8,",
    "3592426e3e9142d8,",
    "36f04a4ed0ad1d9b,",
    "0873f80dd84a3c5c"
);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    pub language: String,
    pub larp_dir: String,
    pub game_dir: String,
    pub console_profile: String,
    pub skip_intro: bool,
    pub discord_rpc: bool,
    pub rt_no_rayquery: bool,
    pub low_vram: bool,
    pub potato_mode: bool,
    pub ambient_strength: f64,
    pub dyn_lod_enabled: bool,
    pub pace_fps: u32,
    pub highlight_compress: f64,
    pub shadow_lift: f64,
    pub pipeline_wait_ms: u32,
    pub frame_rate: String,
    pub stream_budget: String,
    pub card_budget: String,
    pub resolution: String,
    pub texture_detail: String,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub frame_generation: String,
    pub frame_generator: String,
    pub reflex: String,
    pub motion_blur: String,
    #[serde(default = "default_prompts_style")]
    pub prompts_style: String,
    #[serde(default = "default_shader_heap_mb")]
    pub shader_heap_mb: u32,
    pub lighting_v2_migrated: bool,
    pub aura_xess_migrated: bool,
    #[serde(default)]
    pub gtx1660s_v20_migrated: bool,
    #[serde(default)]
    pub controls_v21_migrated: bool,
    pub github_repo: String,
    pub auto_check_updates: bool,
    #[serde(default)]
    pub auto_cleanup_old: bool,
    #[serde(default)]
    pub nvprofile_applied: bool,
    #[serde(default)]
    pub nvprofile_asked: bool,
    pub play_time_seconds: u64,
}

fn default_prompts_style() -> String {
    "auto".to_string()
}

fn default_shader_heap_mb() -> u32 {
    1024
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            larp_dir: DEFAULT_LARP_DIR.to_string(),
            game_dir: DEFAULT_GAME_DIR.to_string(),
            console_profile: "series-s".to_string(),
            skip_intro: true,
            discord_rpc: false,
            rt_no_rayquery: true,
            low_vram: true,
            potato_mode: false,
            ambient_strength: 0.80,
            dyn_lod_enabled: true,
            pace_fps: 0,
            highlight_compress: 0.85,
            shadow_lift: 0.00,
            pipeline_wait_ms: 12,
            frame_rate: "60".to_string(),
            stream_budget: "1700".to_string(),
            card_budget: "2000".to_string(),
            resolution: "1664x936".to_string(),
            texture_detail: "1 level down".to_string(),
            upscaler: "fsr".to_string(),
            upscaler_mode: "balanced".to_string(),
            frame_generation: "2x".to_string(),
            frame_generator: "xess".to_string(),
            reflex: "default".to_string(),
            motion_blur: "off".to_string(),
            prompts_style: default_prompts_style(),
            shader_heap_mb: default_shader_heap_mb(),
            lighting_v2_migrated: true,
            aura_xess_migrated: true,
            gtx1660s_v20_migrated: true,
            controls_v21_migrated: true,
            github_repo: DEFAULT_GITHUB_REPO.to_string(),
            auto_check_updates: true,
            auto_cleanup_old: false,
            nvprofile_applied: false,
            nvprofile_asked: false,
            play_time_seconds: 0,
        }
    }
}

impl LauncherConfig {
    pub fn hardware_rt(&self) -> bool {
        !self.rt_no_rayquery
    }

    pub fn runtime_dir_for(&self) -> PathBuf {
        let base = PathBuf::from(&self.larp_dir);
        if self.hardware_rt() {
            base.join("runtime-dxr11")
        } else {
            base
        }
    }

    pub fn runtime_exe_for(&self) -> PathBuf {
        let bin_dir = self.runtime_dir_for().join("bin");
        if self.hardware_rt() {
            #[cfg(windows)]
            {
                bin_dir.join("refrakus-rtx.exe")
            }
            #[cfg(not(windows))]
            {
                let native = bin_dir.join("refrakus-rtx");
                if native.is_file() { native } else { bin_dir.join("refrakus-rtx.exe") }
            }
        } else {
            #[cfg(windows)]
            {
                let custom = bin_dir.join("refrakus.exe");
                if custom.is_file() { custom } else { bin_dir.join("larp.exe") }
            }
            #[cfg(not(windows))]
            {
                let native = bin_dir.join("refrakus");
                let custom = bin_dir.join("refrakus.exe");
                let legacy = bin_dir.join("larp");
                if native.is_file() {
                    native
                } else if custom.is_file() {
                    custom
                } else if legacy.is_file() {
                    legacy
                } else {
                    bin_dir.join("larp.exe")
                }
            }
        }
    }

    pub fn apply_rtx_3050_6gb_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = false;
        self.low_vram = true;
        self.potato_mode = false;
        self.ambient_strength = 0.0;
        self.dyn_lod_enabled = false;
        self.pace_fps = 0;
        self.highlight_compress = 0.0;
        self.shadow_lift = 0.0;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "60".to_string();
        self.stream_budget = "1800".to_string();
        self.card_budget = "default".to_string();
        self.resolution = "1920x1080".to_string();
        self.texture_detail = "1 level down".to_string();
        self.upscaler = "dlss".to_string();
        self.upscaler_mode = "balanced".to_string();
        self.frame_generation = "off".to_string();
        self.frame_generator = "default".to_string();
        self.reflex = "boost".to_string();
        self.motion_blur = "off".to_string();
        self.shader_heap_mb = 1024;
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.gtx1660s_v20_migrated = true;
        self.controls_v21_migrated = true;
    }

    pub fn apply_rtx_30xx_8gb_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = false;
        self.low_vram = false;
        self.potato_mode = false;
        self.ambient_strength = 0.0;
        self.dyn_lod_enabled = false;
        self.pace_fps = 0;
        self.highlight_compress = 0.0;
        self.shadow_lift = 0.0;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "60".to_string();
        self.stream_budget = "3000".to_string();
        self.card_budget = "default".to_string();
        self.resolution = "1920x1080".to_string();
        self.texture_detail = "default".to_string();
        self.upscaler = "dlss".to_string();
        self.upscaler_mode = "quality".to_string();
        self.frame_generation = "off".to_string();
        self.frame_generator = "default".to_string();
        self.reflex = "boost".to_string();
        self.motion_blur = "off".to_string();
        self.shader_heap_mb = 1024;
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.gtx1660s_v20_migrated = true;
        self.controls_v21_migrated = true;
    }

    pub fn apply_rtx_30xx_12gb_preset(&mut self) {
        self.console_profile = "series-x".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = false;
        self.low_vram = false;
        self.potato_mode = false;
        self.ambient_strength = 0.0;
        self.dyn_lod_enabled = false;
        self.pace_fps = 0;
        self.highlight_compress = 0.0;
        self.shadow_lift = 0.0;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "60".to_string();
        self.stream_budget = "4200".to_string();
        self.card_budget = "default".to_string();
        self.resolution = "1920x1080".to_string();
        self.texture_detail = "default".to_string();
        self.upscaler = "dlss".to_string();
        self.upscaler_mode = "quality".to_string();
        self.frame_generation = "off".to_string();
        self.frame_generator = "default".to_string();
        self.reflex = "boost".to_string();
        self.motion_blur = "off".to_string();
        self.shader_heap_mb = 2048;
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.gtx1660s_v20_migrated = true;
        self.controls_v21_migrated = true;
    }

    pub fn apply_rtx3050_4gb_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = false;
        self.low_vram = true;
        self.potato_mode = false;
        self.ambient_strength = 0.0;
        self.highlight_compress = 0.0;
        self.shadow_lift = 0.0;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "30".to_string();
        self.stream_budget = "1600".to_string();
        self.card_budget = "2400".to_string();
        self.resolution = "1280x720".to_string();
        self.texture_detail = "1 level down".to_string();
        self.upscaler = "dlss".to_string();
        self.upscaler_mode = "performance".to_string();
        self.frame_generation = "2x".to_string();
        self.frame_generator = "mvfg".to_string();
        self.reflex = "boost".to_string();
        self.motion_blur = "off".to_string();
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.gtx1660s_v20_migrated = true;
        self.controls_v21_migrated = true;
    }

    pub fn apply_gtx1660s_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = true;
        self.low_vram = true;
        self.potato_mode = false;
        self.ambient_strength = 0.80;
        self.dyn_lod_enabled = true;
        self.pace_fps = 0;
        self.highlight_compress = 0.85;
        self.shadow_lift = 0.00;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "60".to_string();
        self.stream_budget = "1700".to_string();
        self.card_budget = "2000".to_string();
        self.resolution = "1664x936".to_string();
        self.texture_detail = "1 level down".to_string();
        self.upscaler = "fsr".to_string();
        self.upscaler_mode = "balanced".to_string();
        self.frame_generation = "2x".to_string();
        self.frame_generator = "xess".to_string();
        self.reflex = "default".to_string();
        self.motion_blur = "off".to_string();
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.gtx1660s_v20_migrated = true;
        self.controls_v21_migrated = true;
    }

    pub fn apply_gtx1650_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = true;
        self.low_vram = true;
        self.potato_mode = false;
        self.ambient_strength = 0.85;
        self.highlight_compress = 0.45;
        self.shadow_lift = 0.00;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "30".to_string();
        self.stream_budget = "1600".to_string();
        self.card_budget = "2200".to_string();
        self.resolution = "1280x720".to_string();
        self.texture_detail = "2 levels down".to_string();
        self.upscaler = "fsr".to_string();
        self.upscaler_mode = "performance".to_string();
        self.frame_generation = "2x".to_string();
        self.frame_generator = "mvfg".to_string();
        self.reflex = "default".to_string();
        self.motion_blur = "off".to_string();
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
    }

    pub fn apply_potato_preset(&mut self) {
        self.console_profile = "series-s".to_string();
        self.skip_intro = true;
        self.rt_no_rayquery = true;
        self.low_vram = true;
        self.potato_mode = true;
        self.ambient_strength = 0.85;
        self.highlight_compress = 0.85;
        self.shadow_lift = 0.00;
        self.pipeline_wait_ms = 12;
        self.frame_rate = "30".to_string();
        self.stream_budget = "1600".to_string();
        self.card_budget = "2200".to_string();
        self.resolution = "1280x720".to_string();
        self.texture_detail = "2 levels down".to_string();
        self.upscaler = "fsr".to_string();
        self.upscaler_mode = "performance".to_string();
        self.frame_generation = "2x".to_string();
        self.frame_generator = "mvfg".to_string();
        self.reflex = "default".to_string();
        self.motion_blur = "off".to_string();
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
    }

    pub fn apply_auto_detect(&mut self, gpu: &GpuInfo) {
        if gpu.supports_dxr11 {
            if gpu.vram_mb < 7168 {
                self.apply_rtx_3050_6gb_preset();
            } else if gpu.vram_mb < 11264 {
                self.apply_rtx_30xx_8gb_preset();
            } else {
                self.apply_rtx_30xx_12gb_preset();
            }
            if !gpu.is_nvidia {
                self.upscaler = "fsr".to_string();
                self.reflex = "default".to_string();
            }
            return;
        }
        if !gpu.supports_dxr11 && gpu.vram_mb <= 4600 {
            self.apply_gtx1650_preset();
            return;
        }
        if !gpu.supports_dxr11 && gpu.vram_mb <= 6600 {
            self.apply_gtx1660s_preset();
            return;
        }

        self.skip_intro = true;
        self.potato_mode = false;
        self.pipeline_wait_ms = 12;
        self.motion_blur = "off".to_string();
        self.reflex = if gpu.is_nvidia { "boost" } else { "default" }.to_string();
        self.rt_no_rayquery = !gpu.supports_dxr11;
        self.ambient_strength = if gpu.supports_dxr11 { 0.0 } else { 0.85 };
        self.highlight_compress = if gpu.supports_dxr11 { 0.0 } else { 0.45 };
        self.shadow_lift = 0.00;
        self.lighting_v2_migrated = true;
        self.aura_xess_migrated = true;
        self.upscaler = if gpu.is_nvidia && gpu.supports_dxr11 { "dlss" } else { "fsr" }.to_string();

        if gpu.vram_mb <= 6600 {
            // RTX 2060 / RTX 3050 6 GB
            self.console_profile = "series-s".to_string();
            self.low_vram = true;
            self.resolution = "1664x936".to_string();
            self.texture_detail = "1 level down".to_string();
            self.upscaler_mode = "balanced".to_string();
            self.frame_generation = "2x".to_string();
            self.frame_generator = "mvfg".to_string();
            self.stream_budget = "2400".to_string();
            self.card_budget = "3400".to_string();
            self.frame_rate = "30".to_string();
        } else if gpu.vram_mb <= 10500 {
            self.console_profile = "series-s".to_string();
            self.low_vram = false;
            self.resolution = "1920x1080".to_string();
            self.texture_detail = "default".to_string();
            self.upscaler_mode = "quality".to_string();
            self.frame_generation = "2x".to_string();
            self.frame_generator = "mvfg".to_string();
            self.stream_budget = "3400".to_string();
            self.card_budget = "default".to_string();
            self.frame_rate = "60".to_string();
        } else {
            self.console_profile = "series-x".to_string();
            self.low_vram = false;
            self.resolution = "default".to_string();
            self.texture_detail = "full".to_string();
            self.upscaler_mode = "quality".to_string();
            self.frame_generation = "off".to_string();
            self.frame_generator = "default".to_string();
            self.stream_budget = "5000".to_string();
            self.card_budget = "default".to_string();
            self.frame_rate = "60".to_string();
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PathsStatus {
    pub larp_ok: bool,
    pub game_ok: bool,
    pub larp_exe: String,
    pub game_exe: String,
}

pub fn config_dir_path() -> PathBuf {
    #[cfg(windows)]
    let base = env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    #[cfg(not(windows))]
    let base = env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::var("HOME")
                .map(|h| PathBuf::from(h).join(".config"))
                .unwrap_or_else(|_| PathBuf::from("."))
        });
    base.join("Refrakus-launcher")
}

pub fn config_file_path() -> PathBuf {
    config_dir_path().join("config.json")
}

fn maybe_migrate_legacy_config() {
    let new_dir = config_dir_path();
    let new_cfg = new_dir.join("config.json");
    if new_cfg.is_file() {
        return;
    }
    #[cfg(windows)]
    let old_dir = env::var("LOCALAPPDATA")
        .map(|b| PathBuf::from(b).join("GTA6-Launcher"))
        .ok();
    #[cfg(not(windows))]
    let old_dir = env::var("XDG_CONFIG_HOME")
        .map(|b| PathBuf::from(b).join("GTA6-Launcher"))
        .ok()
        .or_else(|| env::var("HOME").map(|h| PathBuf::from(h).join(".config").join("GTA6-Launcher")).ok());

    if let Some(old) = old_dir {
        let old_cfg = old.join("config.json");
        if old_cfg.is_file() {
            let _ = fs::create_dir_all(&new_dir);
            let _ = fs::copy(&old_cfg, &new_cfg);
        }
        let old_pt = old.join("playtime.txt");
        let new_pt = new_dir.join("playtime.txt");
        if old_pt.is_file() && !new_pt.is_file() {
            let _ = fs::create_dir_all(&new_dir);
            let _ = fs::copy(&old_pt, &new_pt);
        }
    }
}

pub fn playtime_file_path() -> PathBuf {
    config_dir_path().join("playtime.txt")
}

pub fn load_persistent_playtime() -> u64 {
    fs::read_to_string(playtime_file_path())
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

pub fn save_persistent_playtime(secs: u64) {
    let best = secs.max(load_persistent_playtime());
    let path = playtime_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, best.to_string());
}

fn detect_game_dir(larp_dir: &str) -> String {
    let p = Path::new(larp_dir).join("game-dir.txt");
    if let Ok(txt) = fs::read_to_string(p) {
        if let Some(first) = txt.lines().next() {
            let trimmed = first.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    DEFAULT_GAME_DIR.to_string()
}

pub fn load_config() -> LauncherConfig {
    maybe_migrate_legacy_config();
    let path = config_file_path();
    if let Ok(txt) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<LauncherConfig>(&txt) {
            if cfg.github_repo.trim().is_empty() {
                cfg.github_repo = DEFAULT_GITHUB_REPO.to_string();
            }
            if !cfg.lighting_v2_migrated {
                if cfg.rt_no_rayquery && cfg.ambient_strength >= 0.70 {
                    cfg.ambient_strength = 0.85;
                }
                if cfg.frame_generator.eq_ignore_ascii_case("default")
                    && !cfg.frame_generation.eq_ignore_ascii_case("off")
                {
                    cfg.frame_generator = "xess".to_string();
                }
                if cfg.upscaler_mode.eq_ignore_ascii_case("ultra performance") {
                    cfg.upscaler_mode = "performance".to_string();
                }
                cfg.lighting_v2_migrated = true;
                save_config(&cfg);
                sync_larp_files(&cfg);
            }
            if !cfg.aura_xess_migrated {
                if cfg.upscaler.eq_ignore_ascii_case("xess") {
                    cfg.upscaler = "fsr".to_string();
                }
                if cfg.frame_generator.eq_ignore_ascii_case("xess")
                    && cfg.reflex.eq_ignore_ascii_case("boost")
                {
                    cfg.reflex = "default".to_string();
                }
                if cfg.rt_no_rayquery && cfg.ambient_strength < 0.50 {
                    cfg.ambient_strength = 0.85;
                }
                cfg.aura_xess_migrated = true;
                save_config(&cfg);
                sync_larp_files(&cfg);
            }
            if !cfg.gtx1660s_v20_migrated {
                let gpu = detect_primary_gpu();
                if !gpu.supports_dxr11 && gpu.vram_mb > 4600 && gpu.vram_mb <= 6600 {
                    cfg.apply_gtx1660s_preset();
                    save_config(&cfg);
                    sync_larp_files(&cfg);
                    apply_gtx1660s_ini_preset(&cfg);
                } else {
                    cfg.gtx1660s_v20_migrated = true;
                    save_config(&cfg);
                }
            }
            if !cfg.controls_v21_migrated {
                let bin_dir = Path::new(&cfg.larp_dir).join("bin");
                if bin_dir.is_dir() {
                    let _ = fs::write(bin_dir.join("bindings.ini"), DEFAULT_BINDINGS_INI);
                }
                cfg.controls_v21_migrated = true;
                save_config(&cfg);
            }
            cfg.play_time_seconds = cfg.play_time_seconds.max(load_persistent_playtime());
            save_persistent_playtime(cfg.play_time_seconds);
            return cfg;
        }
    }
    let mut cfg = LauncherConfig::default();
    cfg.game_dir = detect_game_dir(&cfg.larp_dir);
    let gpu = detect_primary_gpu();
    if gpu.vram_mb > 0 {
        cfg.apply_auto_detect(&gpu);
    }
    cfg.play_time_seconds = cfg.play_time_seconds.max(load_persistent_playtime());
    save_persistent_playtime(cfg.play_time_seconds);
    cfg
}

pub fn save_config(cfg: &LauncherConfig) {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let best_time = cfg.play_time_seconds.max(load_persistent_playtime());
    save_persistent_playtime(best_time);
    let mut to_save = cfg.clone();
    to_save.play_time_seconds = best_time;
    if let Ok(json) = serde_json::to_string_pretty(&to_save) {
        let _ = fs::write(path, json);
    }
}

pub fn validate_paths(cfg: &LauncherConfig) -> PathsStatus {
    let larp_exe = cfg.runtime_exe_for();
    let game_exe = Path::new(&cfg.game_dir).join("game_scarlett_master.exe");
    PathsStatus {
        larp_ok: larp_exe.is_file(),
        game_ok: game_exe.is_file(),
        larp_exe: larp_exe.to_string_lossy().to_string(),
        game_exe: game_exe.to_string_lossy().to_string(),
    }
}

fn upsert_ini_key(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut in_section = section.is_empty();
    let mut found_section = section.is_empty();
    let mut replaced = false;
    let key_low = key.to_ascii_lowercase();
    let sec_low = section.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len() + 64);

    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section && !replaced {
                out.push_str(&format!("{key} = {value}\r\n"));
                replaced = true;
            }
            let name = trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
            in_section = name == sec_low;
            if in_section {
                found_section = true;
            }
            out.push_str(line);
            continue;
        }
        if in_section && !replaced && !trimmed.starts_with(';') && !trimmed.starts_with('#') {
            if let Some(eq_idx) = line.find('=') {
                let lhs = line[..eq_idx].trim().to_ascii_lowercase();
                if lhs == key_low {
                    let eol = if line.ends_with("\r\n") {
                        "\r\n"
                    } else if line.ends_with('\n') {
                        "\n"
                    } else {
                        ""
                    };
                    out.push_str(&format!("{key} = {value}{eol}"));
                    replaced = true;
                    continue;
                }
            }
        }
        out.push_str(line);
    }

    if !replaced {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str("\r\n");
        }
        if !found_section && !section.is_empty() {
            out.push_str(&format!("[{section}]\r\n"));
        }
        out.push_str(&format!("{key} = {value}\r\n"));
    }
    out
}

fn ini_key_is_default_or_missing(text: &str, section: &str, key: &str) -> bool {
    let mut in_section = section.is_empty();
    let key_low = key.to_ascii_lowercase();
    let sec_low = section.to_ascii_lowercase();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let name = trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
            in_section = name == sec_low;
            continue;
        }
        if in_section && !trimmed.starts_with(';') && !trimmed.starts_with('#') {
            if let Some((lhs, rhs)) = trimmed.split_once('=') {
                if lhs.trim().to_ascii_lowercase() == key_low {
                    let val = rhs.split(';').next().unwrap_or(rhs).trim();
                    return val.is_empty() || val.eq_ignore_ascii_case("default");
                }
            }
        }
    }
    true
}

const AURA_DXR10_DEFAULTS: &[(&str, &str, &str)] = &[
    ("picture", "exposure", "-0.25"),
    ("picture", "taa", "2"),
    ("picture", "motion_blur_limit", "4"),
    ("untested", "texture_quality", "low"),
    ("untested", "texture_upgrades_a_frame", "20"),
    ("untested", "object_detail_distance", "0.5"),
    ("untested", "grass_lod", "0.25"),
    ("untested", "small_cull_threshold", "4"),
    ("untested", "tree_quality", "low"),
    ("untested", "imposter_quality", "low"),
    ("untested", "vehicle_hd_count", "1"),
    ("untested", "global_illumination_quality", "low"),
    ("untested", "lighting_quality", "low"),
    ("untested", "bvh_quality", "low"),
    ("untested", "rt_directional_shadows", "low"),
    ("untested", "rt_local_shadows", "low"),
    ("untested", "rt_lod_light_shadows", "off"),
    ("untested", "rt_dynamic_shadows", "off"),
    ("untested", "directional_shadow_quality", "medium"),
    ("untested", "directional_screen_space_shadow_quality", "0"),
    ("untested", "local_shadow_quality", "low"),
    ("untested", "shadow_soft_shadows", "low"),
    ("untested", "shadow_grass_shadows", "low"),
    ("untested", "shadow_particle_shadows", "off"),
    ("untested", "shadow_long_shadows", "off"),
    ("untested", "reflection_quality", "low"),
    ("untested", "mirror_quality", "low"),
    ("untested", "ssro_sample_count", "2"),
    ("untested", "volumetrics_quality", "low"),
    ("untested", "volumetrics_lighting_quality", "low"),
    ("untested", "water_quality", "low"),
    ("untested", "water_lighting_quality", "low"),
    ("untested", "water_simulation_quality", "low"),
    ("untested", "subsurface_scatter_quality", "low"),
    ("untested", "particle_quality", "low"),
    ("untested", "decal_quality", "low"),
];

pub fn apply_gtx1660s_ini_preset(cfg: &LauncherConfig) {
    let larp_dir = Path::new(&cfg.larp_dir);
    if !larp_dir.is_dir() {
        return;
    }
    let settings_dir = larp_dir.join("data").join("7952987A");
    let _ = fs::create_dir_all(&settings_dir);
    let settings_path = settings_dir.join("settings.ini");
    let mut txt = fs::read_to_string(&settings_path).unwrap_or_else(|_| "[picture]\r\n".to_string());
    for &(sec, k, val) in AURA_DXR10_DEFAULTS {
        txt = upsert_ini_key(&txt, sec, k, val);
    }
    let _ = fs::write(&settings_path, txt);
    let menu_style_path = settings_dir.join("menu_style.ini");
    let _ = fs::write(&menu_style_path, "display_mode = borderless\r\n");
}

pub fn rt_cache_dir(larp_dir: &Path, hardware_rt: bool) -> PathBuf {
    if hardware_rt {
        larp_dir.join("cache-dxr11")
    } else {
        larp_dir.join("cache")
    }
}

/// Ensures DXR 1.0 (GTX 16xx) and DXR 1.1 (RTX) never share compiled pipeline caches.
pub fn prepare_rt_cache(larp_dir: &Path, hardware_rt: bool) -> PathBuf {
    let data_dir = larp_dir.join("data");
    let _ = fs::create_dir_all(&data_dir);
    let marker = data_dir.join("last-rt-mode.txt");
    let mode_str = if hardware_rt { "dxr11" } else { "dxr10" };
    let target_cache = rt_cache_dir(larp_dir, hardware_rt);
    let _ = fs::write(&marker, mode_str);
    let _ = fs::create_dir_all(&target_cache);
    target_cache
}

pub fn sync_larp_files(cfg: &LauncherConfig) {
    let larp_dir = Path::new(&cfg.larp_dir);
    if !larp_dir.is_dir() {
        return;
    }

    // 1. game-dir.txt
    if !cfg.game_dir.trim().is_empty() {
        let _ = fs::write(larp_dir.join("game-dir.txt"), format!("{}\n", cfg.game_dir.trim()));
    }

    // 2. options.ini (only keys actually supported by options.ini)
    let options_path = larp_dir.join("options.ini");
    if let Ok(mut txt) = fs::read_to_string(&options_path) {
        txt = upsert_ini_key(&txt, "", "frame_rate", &cfg.frame_rate);
        txt = upsert_ini_key(&txt, "", "stream_budget", &cfg.stream_budget);
        if cfg.hardware_rt() {
            txt = upsert_ini_key(&txt, "", "voxel_grid", "off");
            txt = upsert_ini_key(&txt, "", "texture_hold", "off");
            txt = upsert_ini_key(&txt, "", "unmap_evict", "off");
            txt = upsert_ini_key(&txt, "", "copy_budget", "off");
        }
        let _ = fs::write(&options_path, txt);
    }

    // 3. data\7952987A\settings.ini — sync full safe [picture] section so F10 menu matches launcher
    let settings_dir = larp_dir.join("data").join("7952987A");
    let _ = fs::create_dir_all(&settings_dir);
    let settings_path = settings_dir.join("settings.ini");
    let mut txt = fs::read_to_string(&settings_path).unwrap_or_else(|_| "[picture]\r\n".to_string());
    let lang_val = if cfg.language == "ru" { "ru" } else { "en" };
    txt = upsert_ini_key(&txt, "picture", "language", lang_val);
    if !cfg.hardware_rt() {
        txt = upsert_ini_key(&txt, "picture", "resolution", &cfg.resolution);
    }
    txt = upsert_ini_key(&txt, "picture", "frame_rate", &cfg.frame_rate);
    txt = upsert_ini_key(&txt, "picture", "upscaler", &cfg.upscaler);
    txt = upsert_ini_key(&txt, "picture", "upscaler_mode", &cfg.upscaler_mode);
    txt = upsert_ini_key(&txt, "picture", "frame_generation", &cfg.frame_generation);
    txt = upsert_ini_key(&txt, "picture", "frame_generator", &cfg.frame_generator);
    txt = upsert_ini_key(&txt, "picture", "reflex", &cfg.reflex);
    txt = upsert_ini_key(&txt, "picture", "texture_detail", &cfg.texture_detail);
    txt = upsert_ini_key(&txt, "picture", "motion_blur", &cfg.motion_blur);
    if cfg.rt_no_rayquery {
        for &(sec, k, val) in AURA_DXR10_DEFAULTS {
            if ini_key_is_default_or_missing(&txt, sec, k) {
                txt = upsert_ini_key(&txt, sec, k, val);
            }
        }
    }
    let _ = fs::write(&settings_path, txt);

    // 4. data\7952987A\menu_style.ini — ensure borderless DirectFlip mode for XeSS/FG when missing or empty
    let menu_style_path = settings_dir.join("menu_style.ini");
    let need_menu_style = fs::read_to_string(&menu_style_path)
        .map(|s| s.trim().is_empty())
        .unwrap_or(true);
    if need_menu_style {
        let _ = fs::write(&menu_style_path, "display_mode = borderless\r\n");
    }

    // 5. bin\bindings.ini — ensure PC KB+M layout exists
    let bindings_path = larp_dir.join("bin").join("bindings.ini");
    if !bindings_path.exists() {
        if let Some(parent) = bindings_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&bindings_path, DEFAULT_BINDINGS_INI);
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct F10Setting {
    pub section: String,
    pub key: String,
    pub value: String,
    pub label: String,
    pub description: String,
    pub choices: Vec<String>,
}

fn parse_values_comment(comment: &str) -> Vec<String> {
    let Some(idx) = comment.find("Values:") else {
        return Vec::new();
    };
    let rest = &comment[idx + 7..];
    let slice = rest.split('.').next().unwrap_or(rest).trim();
    let mut out = Vec::new();
    for part in slice.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        // Expand integer ranges like "0 to 30" or "0 to 4"
        if let Some((a, b)) = p.split_once(" to ") {
            if let (Ok(start), Ok(end)) = (a.trim().parse::<i32>(), b.trim().parse::<i32>()) {
                if start <= end && (end - start) <= 64 {
                    for n in start..=end {
                        out.push(n.to_string());
                    }
                    continue;
                }
            }
        }
        // Strip parenthetical hints like "default (by the card)"
        let clean = if let Some(par) = p.find('(') {
            p[..par].trim()
        } else {
            p
        };
        if !clean.is_empty() && !out.iter().any(|x| x == clean) {
            out.push(clean.to_string());
        }
    }
    out
}

pub fn read_f10_settings(larp_dir: &str) -> Vec<F10Setting> {
    let settings_path = Path::new(larp_dir).join("data").join("7952987A").join("settings.ini");
    let Ok(txt) = fs::read_to_string(&settings_path) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    let mut section = String::new();
    let mut comments: Vec<String> = Vec::new();

    for raw in txt.lines() {
        let line = raw.trim();
        if line.is_empty() {
            comments.clear();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            comments.clear();
            continue;
        }
        if let Some(c) = line.strip_prefix(';').or_else(|| line.strip_prefix('#')) {
            comments.push(c.trim().to_string());
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let value = v.split(';').next().unwrap_or(v).trim().to_string();
            if key.is_empty() {
                comments.clear();
                continue;
            }
            let mut label = key.clone();
            let mut description = String::new();
            let mut choices = Vec::new();
            for (i, c) in comments.iter().enumerate() {
                if c.contains("Values:") {
                    choices = parse_values_comment(c);
                } else if i == 0 {
                    if let Some((lbl, desc)) = c.split_once('.') {
                        label = lbl.trim().to_string();
                        description = desc.trim().to_string();
                    } else {
                        label = c.clone();
                    }
                } else if description.is_empty() {
                    description = c.clone();
                } else {
                    description.push(' ');
                    description.push_str(c);
                }
            }
            if !choices.is_empty() && !choices.iter().any(|x| x.eq_ignore_ascii_case(&value)) {
                choices.push(value.clone());
            }
            items.push(F10Setting {
                section: section.clone(),
                key,
                value,
                label,
                description,
                choices,
            });
            comments.clear();
        }
    }
    items
}

pub fn set_f10_setting(larp_dir: &str, section: &str, key: &str, value: &str) -> Result<(), String> {
    let settings_dir = Path::new(larp_dir).join("data").join("7952987A");
    fs::create_dir_all(&settings_dir).map_err(|e| e.to_string())?;
    let settings_path = settings_dir.join("settings.ini");
    let txt = fs::read_to_string(&settings_path).unwrap_or_else(|_| format!("[{section}]\r\n"));
    let updated = upsert_ini_key(&txt, section, key, value.trim());
    fs::write(&settings_path, updated).map_err(|e| e.to_string())
}

pub fn reset_f10_settings(larp_dir: &str, section_filter: Option<&str>) -> Result<(), String> {
    let items = read_f10_settings(larp_dir);
    let settings_path = Path::new(larp_dir).join("data").join("7952987A").join("settings.ini");
    let mut txt = fs::read_to_string(&settings_path).map_err(|e| e.to_string())?;
    for it in items {
        if let Some(sec) = section_filter {
            if !sec.is_empty() && !it.section.eq_ignore_ascii_case(sec) {
                continue;
            }
        }
        txt = upsert_ini_key(&txt, &it.section, &it.key, "default");
    }
    fs::write(&settings_path, txt).map_err(|e| e.to_string())
}

impl LauncherConfig {
    pub fn sync_from_f10_settings(&mut self) {
        for it in read_f10_settings(&self.larp_dir) {
            if !it.section.eq_ignore_ascii_case("picture") {
                continue;
            }
            match it.key.as_str() {
                "resolution" => self.resolution = it.value,
                "frame_rate" => {
                    if matches!(it.value.as_str(), "30" | "40" | "60") {
                        self.frame_rate = it.value;
                    }
                }
                "upscaler" => self.upscaler = it.value,
                "upscaler_mode" => self.upscaler_mode = it.value,
                "frame_generation" => self.frame_generation = it.value,
                "frame_generator" => self.frame_generator = it.value,
                "reflex" => self.reflex = it.value,
                "texture_detail" => self.texture_detail = it.value,
                "motion_blur" => self.motion_blur = it.value,
                _ => {}
            }
        }
    }
}

/// Applies the NVIDIA driver shader-heap setting (`0x001abc0f = 0x40000000`) via `<runtime>.exe nvprofile`.
/// Tries non-elevated first; if elevation is needed on Windows, triggers a single UAC prompt.
pub fn apply_nvprofile(exe_path: &Path) -> Result<(), String> {
    if !exe_path.is_file() {
        return Err(format!("Runtime executable not found: {}", exe_path.display()));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        // Try direct call first (succeeds immediately if already set or already running elevated)
        if let Ok(st) = std::process::Command::new(exe_path)
            .arg("nvprofile")
            .creation_flags(CREATE_NO_WINDOW)
            .status()
        {
            if st.success() {
                return Ok(());
            }
        }

        // Request UAC elevation cleanly via PowerShell Start-Process
        let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "try {{ $p = Start-Process -FilePath '{exe_escaped}' -ArgumentList 'nvprofile' -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode }} catch {{ exit 1223 }}"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to start elevation helper: {e}"))?;

        match out.status.code() {
            Some(0) => Ok(()),
            Some(1223) => Err("Administrator permission was declined (UAC cancelled).".to_string()),
            code => Err(format!("nvprofile exited with code {:?}.", code)),
        }
    }

    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}
