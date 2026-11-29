pub mod ene_ram;
pub mod msi_hid;

use crate::core::hardware::pawnio::PawnIo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RgbEffect {
    Off,
    Static,
    Breathing,
    Flashing,
    SpectrumCycle,
    RainbowWave,
    ColorWave,
    ColorShift,
    Meteor,
}

impl RgbEffect {
    pub const ALL: [RgbEffect; 9] = [
        RgbEffect::Off,
        RgbEffect::Static,
        RgbEffect::Breathing,
        RgbEffect::Flashing,
        RgbEffect::SpectrumCycle,
        RgbEffect::RainbowWave,
        RgbEffect::ColorWave,
        RgbEffect::ColorShift,
        RgbEffect::Meteor,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RgbEffect::Off => "Off",
            RgbEffect::Static => "Static",
            RgbEffect::Breathing => "Breathing",
            RgbEffect::Flashing => "Flashing",
            RgbEffect::SpectrumCycle => "Spectrum Cycle",
            RgbEffect::RainbowWave => "Rainbow Wave",
            RgbEffect::ColorWave => "Color Wave",
            RgbEffect::ColorShift => "Color Shift",
            RgbEffect::Meteor => "Meteor",
        }
    }

    pub fn uses_custom_color(self) -> bool {
        matches!(
            self,
            RgbEffect::Static | RgbEffect::Breathing | RgbEffect::Flashing | RgbEffect::ColorWave | RgbEffect::Meteor
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ZoneLightingConfig {
    pub enabled: bool,
    pub effect: RgbEffect,
    /// 0..=100 UI percentage mapped cleanly to device speed steps
    pub speed: u8,
    /// 0..=100 UI percentage mapped cleanly to device brightness steps
    pub brightness: u8,
    pub color: [u8; 3],
    pub color2: [u8; 3],
}

impl Default for ZoneLightingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            effect: RgbEffect::RainbowWave,
            speed: 75,
            brightness: 100,
            color: [34, 211, 238],
            color2: [168, 85, 247],
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RgbHardwareStatus {
    pub motherboard_detected: bool,
    pub motherboard_detail: String,
    pub ram_modules_detected: Vec<ene_ram::EneRamModule>,
    pub ram_detail: String,
    pub last_apply_message: Option<String>,
}

pub struct RgbManager {
    pub status: RgbHardwareStatus,
}

impl RgbManager {
    pub fn new(pawn: Option<&PawnIo>) -> Self {
        let mut mgr = Self {
            status: RgbHardwareStatus::default(),
        };
        mgr.probe(pawn);
        mgr
    }

    /// Safe read-only hardware probe (does not write any RGB registers).
    pub fn probe(&mut self, pawn: Option<&PawnIo>) {
        if msi_hid::is_ms7d99_present() {
            self.status.motherboard_detected = true;
            self.status.motherboard_detail =
                "MSI PRO B760M-A WIFI (VID 1462 / PID 7D99 · JRGB1, JARGB_V2_1, JARGB_V2_2)".into();
        } else {
            self.status.motherboard_detected = false;
            self.status.motherboard_detail = "MSI MS-7D99 USB HID controller not detected".into();
        }

        if let Some(p) = pawn {
            let modules = ene_ram::probe_ene_dimms(p);
            if !modules.is_empty() {
                self.status.ram_detail = format!(
                    "ENE SMBus RAM RGB ({} module(s) on Intel I801: {})",
                    modules.len(),
                    modules
                        .iter()
                        .map(|m| format!("0x{:02X} [{} · {} LEDs]", m.addr, m.device_name, m.led_count))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                self.status.ram_modules_detected = modules;
            } else {
                self.status.ram_modules_detected.clear();
                self.status.ram_detail =
                    "ENE SMBus RAM not yet detected (run as Administrator & click Re-probe if needed)".into();
            }
        } else {
            self.status.ram_modules_detected.clear();
            self.status.ram_detail = "Run as Administrator so PawnIO can access Intel I801 SMBus".into();
        }
    }

    pub fn apply_motherboard(
        &mut self,
        cfg: &ZoneLightingConfig,
        target: msi_hid::MsiHeaderTarget,
        save_to_flash: bool,
    ) -> Result<(), String> {
        msi_hid::apply_ms7d99_lighting(cfg, target, save_to_flash)?;
        self.status.last_apply_message = Some(format!(
            "Applied motherboard lighting ({}): {} ({}% brightness)",
            target.label(),
            if cfg.enabled { cfg.effect.label() } else { "Off" },
            cfg.brightness
        ));
        Ok(())
    }

    pub fn apply_ram(
        &mut self,
        pawn: Option<&PawnIo>,
        synced_cfg: &ZoneLightingConfig,
        per_stick: &[ZoneLightingConfig],
        sync_all: bool,
        save_to_dimm: bool,
    ) -> Result<(), String> {
        let p = pawn.ok_or_else(|| "Administrator + PawnIO required for Intel I801 SMBus RAM RGB".to_string())?;
        let count = ene_ram::apply_ene_ram_sticks(
            p,
            &self.status.ram_modules_detected,
            synced_cfg,
            per_stick,
            sync_all,
            save_to_dimm,
        )?;
        self.status.last_apply_message = Some(format!(
            "Applied RAM lighting to {count} stick(s) ({})",
            if sync_all { "Synced" } else { "Per-Stick" }
        ));
        Ok(())
    }
}
