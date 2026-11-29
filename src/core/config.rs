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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub name: String,
    pub cooling_mode: CoolingMode,
    pub custom_curve: CustomCurveConfig,
    pub motherboard_rgb: ZoneLightingConfig,
    pub ram_rgb: ZoneLightingConfig,
}

impl Profile {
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
        }
    }

    pub fn quiet_night() -> Self {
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
            ram_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::Static,
                speed: 30,
                brightness: 40,
                color: [99, 102, 241],
                color2: [59, 130, 246],
            },
        }
    }

    pub fn gaming_boost() -> Self {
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
            ram_rgb: ZoneLightingConfig {
                enabled: true,
                effect: RgbEffect::RainbowWave,
                speed: 80,
                brightness: 100,
                color: [236, 72, 153],
                color2: [168, 85, 247],
            },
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
    pub restore_fans_on_exit: bool,
    pub phone_server_enabled: bool,
    pub phone_port: u16,
    pub alerts: AlertSettings,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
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
            fan_channels: vec![
                FanChannelConfig::default_for("nct6687d/0", "CPU Fan"),
                FanChannelConfig::default_for("nct6687d/1", "Pump Fan"),
                FanChannelConfig::default_for("nvapi/0", "GPU Fan 1"),
                FanChannelConfig::default_for("nvapi/1", "GPU Fan 2"),
            ],
            enable_fan_control: false,
            enable_rgb_control: false,
            apply_rgb_on_startup: true,
            restore_fans_on_exit: true,
            phone_server_enabled: true,
            phone_port: crate::core::phone_server::DEFAULT_PORT,
            alerts: AlertSettings::default(),
            start_with_windows: false,
            minimize_to_tray: true,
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

        let dir = std::env::temp_dir().join(format!("tc_cfg_test_{}", std::process::id()));
        let path = dir.join("config.json");
        cfg.save_to(&path).expect("save config");
        let loaded = AppConfig::load_from(&path);
        assert_eq!(cfg, loaded);
        let _ = fs::remove_dir_all(&dir);
    }
}
