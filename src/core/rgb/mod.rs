pub mod ene_ram;
pub mod msi_hid;

use crate::core::hardware::pawnio::PawnIo;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

/// Returns a blackout `ZoneLightingConfig` (`Off`, zero brightness, `[0, 0, 0]`) used during Windows Sleep.
pub fn blackout_zone_config() -> ZoneLightingConfig {
    ZoneLightingConfig {
        enabled: false,
        effect: RgbEffect::Off,
        speed: 0,
        brightness: 0,
        color: [0, 0, 0],
        color2: [0, 0, 0],
    }
}

/// Live snapshot of the active RGB profile & detected hardware shared with the Win32 power-event thread.
#[derive(Debug, Clone, Default)]
pub struct SleepRgbSnapshot {
    pub enable_rgb_control: bool,
    pub turn_off_rgb_on_sleep: bool,
    pub has_rgb_conflict: bool,
    pub motherboard_detected: bool,
    pub motherboard_rgb: ZoneLightingConfig,
    pub ram_modules: Vec<ene_ram::EneRamModule>,
    pub ram_rgb: ZoneLightingConfig,
    pub ram_sticks: Vec<ZoneLightingConfig>,
    pub ram_sync_all: bool,
}

impl SleepRgbSnapshot {
    pub fn can_write_hardware(&self) -> bool {
        self.enable_rgb_control && !self.has_rgb_conflict
    }

    pub fn should_blackout_on_sleep(&self) -> bool {
        self.can_write_hardware() && self.turn_off_rgb_on_sleep
    }
}

/// Thread-safe Sleep/Wake RGB controller invoked directly from the Win32 `WM_POWERBROADCAST` handler.
///
/// - On `PBT_APMSUSPEND`: runs **synchronously** (~30–60 ms) before Windows enters S3/S0ix sleep
///   so DDR5 RAM & Motherboard LEDs turn off reliably before power cuts, without wearing DIMM flash.
/// - On `PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`: deduplicates rapid duplicate wake messages,
///   waits ~1.2 s for Intel I801 SMBus & USB HID to wake up, and restores the exact active profile.
pub struct SleepRgbController {
    pawn: Option<Arc<PawnIo>>,
    state: Mutex<SleepRgbSnapshot>,
    last_resume_at: Mutex<Option<Instant>>,
}

impl SleepRgbController {
    pub fn new(pawn: Option<Arc<PawnIo>>, initial: SleepRgbSnapshot) -> Self {
        Self {
            pawn,
            state: Mutex::new(initial),
            last_resume_at: Mutex::new(None),
        }
    }

    pub fn update_snapshot(&self, snapshot: SleepRgbSnapshot) {
        if let Ok(mut guard) = self.state.lock() {
            *guard = snapshot;
        }
    }

    fn current_snapshot(&self) -> Option<SleepRgbSnapshot> {
        self.state.lock().ok().map(|g| g.clone())
    }

    /// Synchronously turns off DDR5 RAM & Motherboard RGB right before sleep (volatile writes only, no flash wear).
    pub fn on_suspend_sync(&self) -> bool {
        let Some(snap) = self.current_snapshot() else {
            return false;
        };
        if !snap.should_blackout_on_sleep() {
            return false;
        }

        // Clear any prior wake debounce so the upcoming wake always triggers a fresh restore.
        if let Ok(mut last) = self.last_resume_at.lock() {
            *last = None;
        }

        let off = blackout_zone_config();
        let mut did_any = false;

        if let Some(pawn) = self.pawn.as_deref() {
            if !snap.ram_modules.is_empty() {
                if ene_ram::apply_ene_ram_sticks(pawn, &snap.ram_modules, &off, &[], true, false).is_ok() {
                    did_any = true;
                }
            }
        }
        if snap.motherboard_detected {
            if msi_hid::apply_ms7d99_lighting(&off, msi_hid::MsiHeaderTarget::AllHeaders, false).is_ok() {
                did_any = true;
            }
        }
        did_any
    }

    /// Returns `true` if this wake event should trigger a restore (deduplicates `PBT_APMRESUMEAUTOMATIC`
    /// + `PBT_APMRESUMESUSPEND` firing within 3 seconds of each other).
    fn claim_resume_window(&self, now: Instant) -> bool {
        if let Ok(mut last) = self.last_resume_at.lock() {
            if let Some(prev) = *last {
                if now.duration_since(prev) < Duration::from_secs(3) {
                    return false;
                }
            }
            *last = Some(now);
            true
        } else {
            false
        }
    }

    /// Restores the active profile's RGB lighting immediately (volatile writes only).
    /// Returns `true` if every enabled target succeeded (used to decide whether to retry after S3 wake).
    pub fn apply_active_now(&self) -> bool {
        let Some(snap) = self.current_snapshot() else {
            return true;
        };
        if !snap.can_write_hardware() {
            return true;
        }
        let mut all_ok = true;
        if snap.motherboard_detected {
            if msi_hid::apply_ms7d99_lighting(
                &snap.motherboard_rgb,
                msi_hid::MsiHeaderTarget::AllHeaders,
                false,
            )
            .is_err()
            {
                all_ok = false;
            }
        }
        if let Some(pawn) = self.pawn.as_deref() {
            if !snap.ram_modules.is_empty() {
                if ene_ram::apply_ene_ram_sticks(
                    pawn,
                    &snap.ram_modules,
                    &snap.ram_rgb,
                    &snap.ram_sticks,
                    snap.ram_sync_all,
                    false,
                )
                .is_err()
                {
                    all_ok = false;
                }
            }
        }
        all_ok
    }

    /// Spawns a tiny one-shot background thread to restore RGB lighting ~1.2 s after Windows wakes
    /// (with one automatic retry if Intel I801 SMBus / USB HID is still waking up).
    pub fn on_resume_async(self: &Arc<Self>) {
        let should_run = self
            .current_snapshot()
            .map(|s| s.should_blackout_on_sleep())
            .unwrap_or(false);
        if !should_run {
            return;
        }
        if !self.claim_resume_window(Instant::now()) {
            return;
        }
        let ctrl = Arc::clone(self);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            if !ctrl.apply_active_now() {
                // Bus still settling after S3 wake — retry once cleanly.
                std::thread::sleep(Duration::from_millis(1400));
                let _ = ctrl.apply_active_now();
            }
        });
    }

    /// Applies the saved RGB profile asynchronously on startup so the UI window opens with zero delay.
    pub fn apply_startup_async(self: &Arc<Self>) {
        let can_run = self
            .current_snapshot()
            .map(|s| s.can_write_hardware())
            .unwrap_or(false);
        if !can_run {
            return;
        }
        let ctrl = Arc::clone(self);
        std::thread::spawn(move || {
            let _ = ctrl.apply_active_now();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blackout_config_turns_off_both_ene_and_msi_without_flash_write() {
        let off = blackout_zone_config();
        assert!(!off.enabled);
        assert_eq!(off.effect, RgbEffect::Off);
        assert_eq!(off.brightness, 0);
        assert_eq!(off.color, [0, 0, 0]);
        assert_eq!(ene_ram::effect_to_ene_mode(off.effect), 0);
        let msi_zone = msi_hid::encode_zone_data(&off);
        assert_eq!(msi_zone[0], 0); // MSI_MODE_DISABLE
        assert_eq!(msi_zone[4] >> 2, 0); // brightness 0
    }

    #[test]
    fn sleep_rgb_controller_respects_safety_guards_and_deduplicates_wake() {
        let mut snap = SleepRgbSnapshot::default();
        assert!(!snap.should_blackout_on_sleep());

        snap.enable_rgb_control = true;
        snap.turn_off_rgb_on_sleep = true;
        assert!(snap.should_blackout_on_sleep());

        snap.has_rgb_conflict = true;
        assert!(!snap.should_blackout_on_sleep(), "must never write RGB when Mystic Light conflicts");

        snap.has_rgb_conflict = false;
        snap.turn_off_rgb_on_sleep = false;
        assert!(!snap.should_blackout_on_sleep(), "must respect user disabling sleep blackout");

        let ctrl = SleepRgbController::new(None, snap);
        let t0 = Instant::now();
        assert!(ctrl.claim_resume_window(t0), "first wake event claims restore");
        assert!(
            !ctrl.claim_resume_window(t0 + Duration::from_millis(250)),
            "duplicate PBT_APMRESUMESUSPEND right after PBT_APMRESUMEAUTOMATIC must be ignored"
        );
        assert!(
            ctrl.claim_resume_window(t0 + Duration::from_secs(4)),
            "a later independent wake cycle must claim restore again"
        );
    }
}
