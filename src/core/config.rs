use crate::core::engine::{CoolingMode, CurvePoint, HysteresisConfig};
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FanChannelConfig {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub manual_override: bool,
    pub manual_percent: f32,
    pub min_percent: f32,
    pub max_percent: f32,
    pub step_up: f32,
    pub step_down: f32,
    pub start_percent: f32,
    pub stop_percent: f32,
}

impl FanChannelConfig {
    pub fn default_for(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            enabled: true,
            manual_override: false,
            manual_percent: 45.0,
            min_percent: 20.0,
            max_percent: 100.0,
            step_up: 8.0,
            step_down: 6.0,
            start_percent: 25.0,
            stop_percent: 15.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomCurveConfig {
    pub cpu_points: Vec<CurvePoint>,
    pub gpu_points: Vec<CurvePoint>,
    pub hysteresis: HysteresisConfig,
}

impl Default for CustomCurveConfig {
    fn default() -> Self {
        Self {
            cpu_points: vec![
                CurvePoint { temp_c: 35.0, percent: 38.0 },
                CurvePoint { temp_c: 50.0, percent: 50.0 },
                CurvePoint { temp_c: 65.0, percent: 68.0 },
                CurvePoint { temp_c: 75.0, percent: 84.0 },
                CurvePoint { temp_c: 85.0, percent: 100.0 },
            ],
            gpu_points: vec![
                CurvePoint { temp_c: 40.0, percent: 30.0 },
                CurvePoint { temp_c: 58.0, percent: 50.0 },
                CurvePoint { temp_c: 72.0, percent: 72.0 },
                CurvePoint { temp_c: 82.0, percent: 95.0 },
            ],
            hysteresis: HysteresisConfig::default(),
        }
    }
}

fn default_ram_sticks() -> Vec<ZoneLightingConfig> {
    vec![
        ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::SpectrumCycle,
            speed: 60,
            brightness: 90,
            color: [34, 211, 238], // Stick 1: Cyan
            color2: [168, 85, 247],
        },
        ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::SpectrumCycle,
            speed: 60,
            brightness: 90,
            color: [168, 85, 247], // Stick 2: Purple
            color2: [236, 72, 153],
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub name: String,
    pub cooling_mode: CoolingMode,
    pub custom_curve: CustomCurveConfig,
    pub motherboard_rgb: ZoneLightingConfig,
    pub ram_rgb: ZoneLightingConfig,
    #[serde(default)]
    pub ram_sync_all: bool,
    #[serde(default = "default_ram_sticks")]
    pub ram_sticks: Vec<ZoneLightingConfig>,
}

impl Profile {
    /// Sizes `ram_sticks` to match the exact number of RAM modules reported by the motherboard
    /// (no extra phantom sticks and no missing sticks).
    pub fn sync_ram_stick_count(&mut self, detected_count: usize) {
        let target = detected_count.clamp(1, 8);
        if self.ram_sticks.len() > target {
            self.ram_sticks.truncate(target);
        }
        let palette: [[u8; 3]; 4] = [
            [34, 211, 238],  // Cyan
            [168, 85, 247],  // Purple
            [236, 72, 153],  // Pink
            [59, 130, 246],  // Blue
        ];
        while self.ram_sticks.len() < target {
            let idx = self.ram_sticks.len();
            let mut copy = self.ram_rgb.clone();
            copy.color = palette[idx % palette.len()];
            self.ram_sticks.push(copy);
        }
    }

    pub fn rgb_performance() -> Self {
        Self {
            name: "RGB Performance".to_string(),
            cooling_mode: CoolingMode::Balanced,
            custom_curve: CustomCurveConfig::default(),
            motherboard_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::RainbowWave,
                speed: 75,
                brightness: 100,
                color: [34, 211, 238],
                color2: [168, 85, 247],
            },
            ram_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::SpectrumCycle,
                speed: 60,
                brightness: 90,
                color: [168, 85, 247],
                color2: [236, 72, 153],
            },
            ram_sync_all: false,
            ram_sticks: default_ram_sticks(),
        }
    }

    pub fn quiet_night() -> Self {
        let stick = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::Static,
            speed: 30,
            brightness: 40,
            color: [99, 102, 241],
            color2: [59, 130, 246],
        };
        Self {
            name: "Quiet".to_string(),
            cooling_mode: CoolingMode::Quiet,
            custom_curve: CustomCurveConfig::default(),
            motherboard_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::Breathing,
                speed: 25,
                brightness: 40,
                color: [59, 130, 246],
                color2: [34, 211, 238],
            },
            ram_rgb: stick.clone(),
            ram_sync_all: true,
            ram_sticks: vec![stick.clone(), stick],
        }
    }

    pub fn gaming_boost() -> Self {
        let s1 = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::RainbowWave,
            speed: 80,
            brightness: 100,
            color: [34, 211, 238],
            color2: [59, 130, 246],
        };
        let s2 = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::RainbowWave,
            speed: 80,
            brightness: 100,
            color: [236, 72, 153],
            color2: [168, 85, 247],
        };
        Self {
            name: "Gaming Boost".to_string(),
            cooling_mode: CoolingMode::Performance,
            custom_curve: CustomCurveConfig::default(),
            motherboard_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::ColorWave,
                speed: 85,
                brightness: 100,
                color: [236, 72, 153],
                color2: [34, 211, 238],
            },
            ram_rgb: s2.clone(),
            ram_sync_all: false,
            ram_sticks: vec![s1, s2],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlertSettings {
    pub enabled: bool,
    pub cpu_high_temp_c: f32,
    pub gpu_high_temp_c: f32,
}

impl Default for AlertSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cpu_high_temp_c: 88.0,
            gpu_high_temp_c: 83.0,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    pub version: u32,
    pub active_profile: String,
    pub profiles: Vec<Profile>,
    pub fan_channels: Vec<FanChannelConfig>,
    /// Safety default: false until owner explicitly enables hardware fan writes
    /// (prevents fighting FanControl.Service before cutover).
    pub enable_fan_control: bool,
    /// Safety default: false until owner explicitly enables hardware RGB writes
    /// (prevents fighting Mystic_Light_Service / LightKeeperService before cutover).
    pub enable_rgb_control: bool,
    pub apply_rgb_on_startup: bool,
    /// Turn off DDR5 RAM & Motherboard RGB right before Windows enters Sleep (S3/S0ix)
    /// and automatically restore the active profile on Wake.
    #[serde(default = "default_true")]
    pub turn_off_rgb_on_sleep: bool,
    pub restore_fans_on_exit: bool,
    pub phone_server_enabled: bool,
    pub phone_port: u16,
    pub alerts: AlertSettings,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    /// Laptop / Low-GPU Lite Mode: replaces 60 FPS rotating fans & tab transitions with crisp
    /// 1 Hz static radial gauges so older laptops stay near ~0% GPU even while the window is open.
    #[serde(default)]
    pub low_gpu_mode: bool,
    /// Processor speed switch: true = Cool (limited), false = Full speed. See `cpu_speed`.
    #[serde(default = "crate::core::cpu_speed::is_limited")]
    pub cpu_cool: bool,
    #[serde(default = "default_true")]
    pub cpu_full_in_games: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            active_profile: "RGB Performance".to_string(),
            profiles: vec![
                Profile::rgb_performance(),
                Profile::quiet_night(),
                Profile::gaming_boost(),
            ],
            fan_channels: Vec::new(),
            enable_fan_control: false,
            enable_rgb_control: false,
            apply_rgb_on_startup: true,
            turn_off_rgb_on_sleep: true,
            restore_fans_on_exit: true,
            phone_server_enabled: true,
            phone_port: crate::core::phone_server::DEFAULT_PORT,
            alerts: AlertSettings::default(),
            start_with_windows: false,
            minimize_to_tray: true,
            low_gpu_mode: false,
            cpu_cool: false,
            cpu_full_in_games: true,
        }
    }
}

impl AppConfig {
    pub fn active_profile(&self) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.name == self.active_profile)
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_profile_mut(&mut self) -> &mut Profile {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.name == self.active_profile)
            .unwrap_or(0);
        &mut self.profiles[idx]
    }

    pub fn config_path() -> PathBuf {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("TotalControl").join("config.json");
        }
        PathBuf::from("totalcontrol-config.json")
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg: Self = serde_json::from_str(&raw).unwrap_or_default();
        if cfg.profiles.is_empty() {
            cfg.profiles.push(Profile::rgb_performance());
        }
        for p in &mut cfg.profiles {
            if p.ram_sticks.is_empty() {
                p.sync_ram_stick_count(2);
            }
        }
        if !cfg.profiles.iter().any(|p| p.name == cfg.active_profile) {
            cfg.active_profile = cfg.profiles[0].name.clone();
        }
        cfg
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| format!("serialize: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|e| format!("write temp config: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("replace config: {e}"))?;
        Ok(())
    }

    pub fn load_default() -> Self {
        Self::load_from(&Self::config_path())
    }

    pub fn save_default(&self) -> Result<(), String> {
        self.save_to(&Self::config_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_safety_defaults() {
        let cfg = AppConfig::default();
        assert!(!cfg.enable_fan_control, "fan writes must default to safe read-only");
        assert!(!cfg.enable_rgb_control, "rgb writes must default to safe read-only");
        assert_eq!(cfg.phone_port, 8574);
        assert_eq!(cfg.active_profile().name, "RGB Performance");
        assert!(cfg.turn_off_rgb_on_sleep, "sleep RGB blackout should default to ON");

        let dir = std::env::temp_dir().join(format!("tc_cfg_test_{}", std::process::id()));
        let path = dir.join("config.json");
        cfg.save_to(&path).expect("save config");
        let loaded = AppConfig::load_from(&path);
        assert_eq!(cfg, loaded);
        assert_eq!(loaded.active_profile().ram_sticks.len(), 2);
        assert_ne!(
            loaded.active_profile().ram_sticks[0].color,
            loaded.active_profile().ram_sticks[1].color
        );

        // Older config.json without `turn_off_rgb_on_sleep` must default to true cleanly
        let legacy_json = fs::read_to_string(&path)
            .expect("read json")
            .lines()
            .filter(|l| !l.contains("turn_off_rgb_on_sleep"))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&path, legacy_json).expect("write legacy json");
        let migrated = AppConfig::load_from(&path);
        assert!(migrated.turn_off_rgb_on_sleep);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn per_stick_ram_config_independent_colors_and_exact_count() {
        let mut p = Profile::rgb_performance();
        p.ram_sync_all = false;
        p.sync_ram_stick_count(4);
        assert_eq!(p.ram_sticks.len(), 4);
        p.sync_ram_stick_count(2);
        assert_eq!(p.ram_sticks.len(), 2);
        p.ram_sticks[0].color = [0, 255, 255];
        p.ram_sticks[1].color = [255, 0, 128];
        assert_eq!(p.ram_sticks[0].color, [0, 255, 255]);
        assert_eq!(p.ram_sticks[1].color, [255, 0, 128]);
    }
}
