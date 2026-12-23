pub mod nct6687d;
pub mod nvidia;
pub mod pawnio;
pub mod win_sys;

use crate::core::config::AppConfig;
use crate::core::engine::SmartCoolingEngine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanReading {
    pub id: String,
    pub label: String,
    pub rpm: u32,
    pub current_percent: f32,
    pub target_percent: f32,
    pub is_gpu: bool,
    pub controllable: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceConflicts {
    pub fancontrol_running: bool,
    pub mystic_light_running: bool,
    pub lightkeeper_running: bool,
    pub msi_center_running: bool,
}

impl ServiceConflicts {
    pub fn has_rgb_conflict(&self) -> bool {
        self.mystic_light_running || self.lightkeeper_running
    }

    pub fn summary(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.fancontrol_running {
            out.push("FanControl.Service is running — stop or uninstall FanControl before enabling fan takeover.".into());
        }
        if self.mystic_light_running || self.lightkeeper_running {
            out.push("MSI Mystic Light / LightKeeperService is running — disable them before enabling RGB takeover.".into());
        }
        if self.msi_center_running {
            out.push("MSI Center Service is running.".into());
        }
        out
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ChassisKind {
    #[default]
    DesktopTower,
    Laptop,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CpuVendor {
    Intel,
    Amd,
    Other,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RamFormFactor {
    Dimm,
    SoDimm,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DetectedRamStick {
    pub slot_name: String,
    pub raw_locator: String,
    pub manufacturer: String,
    pub part_number: String,
    pub memory_type: String,
    pub capacity_gb: u32,
    pub speed_mts: u32,
    #[serde(default)]
    pub is_sodimm: bool,
}

impl DetectedRamStick {
    pub fn display_model(&self) -> String {
        let mfr = self.manufacturer.trim();
        let part = self.part_number.trim();
        match (mfr.is_empty(), part.is_empty()) {
            (false, false) => format!("{mfr} {part}"),
            (false, true) => mfr.to_string(),
            (true, false) => part.to_string(),
            (true, true) => format!("{} Module", self.memory_type),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemIdentity {
    pub computer_name: String,
    #[serde(default)]
    pub os_version: String,
    #[serde(default)]
    pub chassis: ChassisKind,
    #[serde(default)]
    pub system_vendor: String,
    #[serde(default)]
    pub system_model: String,
    pub motherboard_vendor: String,
    pub motherboard_model: String,
    pub motherboard_rev: String,
    pub bios_version: String,
    pub bios_date: String,
    pub cpu_name: String,
    pub gpu_name: String,
    #[serde(default)]
    pub ram_sticks: Vec<DetectedRamStick>,
}

impl SystemIdentity {
    pub fn cpu_vendor(&self) -> CpuVendor {
        let up = self.cpu_name.to_ascii_uppercase();
        if up.contains("INTEL") || up.contains("CORE") || up.contains("PENTIUM") || up.contains("CELERON") || up.contains("XEON") {
            CpuVendor::Intel
        } else if up.contains("AMD") || up.contains("RYZEN") || up.contains("ATHLON") || up.contains("THREADRIPPER") {
            CpuVendor::Amd
        } else {
            CpuVendor::Other
        }
    }

    pub fn gpu_vendor_from(&self, live_gpu_name: Option<&str>) -> GpuVendor {
        let name = live_gpu_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.gpu_name);
        let up = name.to_ascii_uppercase();
        if up.contains("NVIDIA") || up.contains("GEFORCE") || up.contains("RTX") || up.contains("GTX") || up.contains("QUADRO") {
            GpuVendor::Nvidia
        } else if up.contains("AMD") || up.contains("RADEON") {
            GpuVendor::Amd
        } else if up.contains("INTEL") || up.contains("ARC") || up.contains("IRIS") || up.contains("UHD") {
            GpuVendor::Intel
        } else {
            GpuVendor::Other
        }
    }

    #[allow(dead_code)]
    pub fn ram_form_factor(&self) -> RamFormFactor {
        if self.ram_sticks.iter().any(|s| s.is_sodimm) {
            RamFormFactor::SoDimm
        } else if self.chassis == ChassisKind::Laptop && self.ram_sticks.is_empty() {
            RamFormFactor::SoDimm
        } else if self.chassis == ChassisKind::Laptop
            && self
                .ram_sticks
                .iter()
                .any(|s| s.memory_type.starts_with("LP") || s.raw_locator.to_ascii_uppercase().contains("SODIMM"))
        {
            RamFormFactor::SoDimm
        } else {
            RamFormFactor::Dimm
        }
    }

    pub fn vendor_brand(&self) -> &'static str {
        let combined = format!(
            "{} {} {} {}",
            self.system_vendor, self.motherboard_vendor, self.system_model, self.motherboard_model
        )
        .to_ascii_uppercase();
        if combined.contains("MICRO-STAR") || combined.contains("MSI") || combined.contains("MS-7") {
            "MSI"
        } else if combined.contains("ACER") {
            "Acer"
        } else if combined.contains("ASUSTEK") || combined.contains("ASUS") || combined.contains("ROG") {
            "ASUS"
        } else if combined.contains("GIGABYTE") || combined.contains("AORUS") {
            "Gigabyte"
        } else if combined.contains("LENOVO") || combined.contains("THINKPAD") {
            "Lenovo"
        } else if combined.contains("DELL") || combined.contains("ALIENWARE") {
            "Dell"
        } else if combined.contains("HP") || combined.contains("HEWLETT") || combined.contains("OMEN") {
            "HP"
        } else if combined.contains("ASROCK") {
            "ASRock"
        } else {
            "System"
        }
    }

    pub fn support_page_info(&self) -> (&'static str, String) {
        match self.vendor_brand() {
            "MSI" => {
                if self.motherboard_model.to_ascii_uppercase().contains("7D99") {
                    (
                        "MSI Support Page",
                        "https://www.msi.com/Motherboard/PRO-B760M-A-WIFI/support".into(),
                    )
                } else {
                    ("MSI Support Page", "https://www.msi.com/support".into())
                }
            }
            "Acer" => (
                "Acer Support Page",
                "https://www.acer.com/us-en/support/drivers-and-manuals".into(),
            ),
            "ASUS" => ("ASUS Support Page", "https://www.asus.com/support/download-center/".into()),
            "Gigabyte" => ("Gigabyte Support Page", "https://www.gigabyte.com/Support".into()),
            "Lenovo" => ("Lenovo Support Page", "https://pcsupport.lenovo.com/".into()),
            "Dell" => ("Dell Support Page", "https://www.dell.com/support/home/".into()),
            "HP" => ("HP Support Page", "https://support.hp.com/drivers".into()),
            "ASRock" => ("ASRock Support Page", "https://www.asrock.com/support/index.asp".into()),
            _ => ("Manufacturer Support", "https://www.catalog.update.microsoft.com/".into()),
        }
    }

    /// Short compact CPU name for the top strip (e.g. `"i7-14700KF"`, `"Ryzen 7 7800X3D"`, `"i7-12700H"`).
    #[allow(dead_code)]
    pub fn short_cpu_label(&self) -> String {
        let cleaned = self
            .cpu_name
            .replace("(R)", "")
            .replace("(TM)", "")
            .replace("Intel", "")
            .replace("AMD", "")
            .replace("Processor", "")
            .replace("CPU", "");
        let compact: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
        let trimmed = compact.split('@').next().unwrap_or(&compact).trim();
        // Strip leading "12th Gen " / "13th Gen " / "14th Gen " prefix
        let trimmed = if let Some(idx) = trimmed.find(" Gen ") {
            trimmed[idx + 5..].trim()
        } else {
            trimmed
        };
        let trimmed = trimmed.strip_prefix("Core ").unwrap_or(trimmed).trim();
        if trimmed.is_empty() {
            "CPU".into()
        } else if trimmed.len() > 22 {
            format!("{}…", &trimmed[..21])
        } else {
            trimmed.to_string()
        }
    }

    /// Short board or laptop model label (e.g. `"MS-7D99"` on PANDORA or `"Acer Nitro AN515"` on a laptop).
    pub fn short_board_label(&self) -> String {
        // On MSI boards with `(MS-XXXX)`, extract the crisp model code
        let up = self.motherboard_model.to_ascii_uppercase();
        if let Some(idx) = up.find("MS-") {
            let code: String = self.motherboard_model[idx..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            if code.len() >= 6 {
                return code;
            }
        }
        // On laptops, prefer the friendly system model (e.g. "Nitro AN515-58" or "Aspire A515")
        let candidate = if self.chassis == ChassisKind::Laptop
            && !self.system_model.trim().is_empty()
            && !self.system_model.eq_ignore_ascii_case("System Product Name")
            && !self.system_model.eq_ignore_ascii_case("To be filled by O.E.M.")
        {
            let brand = self.vendor_brand();
            if self.system_model.to_ascii_uppercase().contains(&brand.to_ascii_uppercase()) || brand == "System" {
                self.system_model.trim().to_string()
            } else {
                format!("{brand} {}", self.system_model.trim())
            }
        } else if !self.motherboard_model.trim().is_empty() {
            self.motherboard_model.trim().to_string()
        } else {
            self.vendor_brand().to_string()
        };
        if candidate.len() > 18 {
            format!("{}…", &candidate[..17])
        } else {
            candidate
        }
    }

    #[allow(dead_code)]
    pub fn short_hardware_subtitle(&self) -> String {
        format!("{} · {}", self.short_board_label(), self.short_cpu_label())
    }

    /// Clean banner-friendly RAM kit description (e.g. `"64 GB (2 x 32 GB) DDR5-6000"`).
    pub fn ram_kit_banner_lines(&self) -> (String, String) {
        if self.ram_sticks.is_empty() {
            return ("System Memory".into(), "DDR5".into());
        }
        let n = self.ram_sticks.len();
        let first = &self.ram_sticks[0];
        let total: u32 = self.ram_sticks.iter().map(|s| s.capacity_gb).sum();
        let uniform = self.ram_sticks.iter().all(|s| s.capacity_gb == first.capacity_gb);
        let line1 = if uniform && first.capacity_gb > 0 {
            format!("{total} GB ({n} x {} GB)", first.capacity_gb)
        } else if total > 0 {
            format!("{total} GB ({n} Sticks)")
        } else {
            format!("{n} Memory Modules")
        };
        let line2 = if first.speed_mts > 0 {
            format!("{}-{}", first.memory_type, first.speed_mts)
        } else {
            first.memory_type.clone()
        };
        (line1, line2)
    }

    /// Clean short CPU display name for the top banner (e.g. `"Intel Core i7-14700KF"`).
    pub fn clean_cpu_name(&self) -> String {
        let mut s = self.cpu_name.trim().to_string();
        for tok in ["(R)", "(TM)", " CPU", " Processor"] {
            s = s.replace(tok, "");
        }
        // Collapse repeated spaces & trim "@ X.XXGHz"
        if let Some(at) = s.find('@') {
            s.truncate(at);
        }
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Clean board/laptop model display line for the top banner (e.g. `"MSI PRO B760M-A WIFI"`).
    pub fn clean_board_display(&self) -> String {
        if self.chassis == ChassisKind::Laptop && !self.system_model.trim().is_empty() {
            let brand = self.vendor_brand();
            let model = self.system_model.trim();
            if model.to_ascii_uppercase().contains(&brand.to_ascii_uppercase()) || brand == "System" {
                return model.to_string();
            }
            return format!("{brand} {model}");
        }
        // Strip trailing `(MS-7D99)` duplicate code for sleeker banner text
        let raw = self.motherboard_model.trim();
        let cleaned = if let Some(paren) = raw.find(" (MS-") {
            raw[..paren].trim()
        } else {
            raw
        };
        let brand = self.vendor_brand();
        if brand != "System" && !cleaned.to_ascii_uppercase().contains(&brand.to_ascii_uppercase()) {
            format!("{brand} {cleaned}")
        } else {
            cleaned.to_string()
        }
    }

    /// Short summary string built directly from the motherboard's SMBIOS memory table.
    pub fn ram_kit_summary(&self) -> String {
        if self.ram_sticks.is_empty() {
            return "DDR5 Memory".into();
        }
        let n = self.ram_sticks.len();
        let first = &self.ram_sticks[0];
        let uniform_cap = self.ram_sticks.iter().all(|s| s.capacity_gb == first.capacity_gb);
        let cap_part = if uniform_cap && first.capacity_gb > 0 {
            format!("{n}x{} GB {}", first.capacity_gb, first.memory_type)
        } else {
            let total: u32 = self.ram_sticks.iter().map(|s| s.capacity_gb).sum();
            format!("{n} Sticks ({total} GB {})", first.memory_type)
        };
        let speed_part = if first.speed_mts > 0 {
            format!("-{}", first.speed_mts)
        } else {
            String::new()
        };
        format!("{cap_part}{speed_part}")
    }

    pub fn ram_brand_summary(&self) -> String {
        if let Some(first) = self.ram_sticks.first() {
            let model = first.display_model();
            if !model.is_empty() {
                return model;
            }
        }
        "DDR5 RAM".into()
    }
}

impl Default for SystemIdentity {
    fn default() -> Self {
        Self {
            computer_name: "My PC".into(),
            os_version: "Windows".into(),
            chassis: ChassisKind::DesktopTower,
            system_vendor: String::new(),
            system_model: String::new(),
            motherboard_vendor: String::new(),
            motherboard_model: "Motherboard".into(),
            motherboard_rev: String::new(),
            bios_version: "Unknown".into(),
            bios_date: String::new(),
            cpu_name: "Processor".into(),
            gpu_name: String::new(),
            ram_sticks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPoint {
    pub cpu_pct: f32,
    pub gpu_pct: f32,
    pub ram_pct: f32,
    pub vram_pct: f32,
    pub cpu_temp_c: f32,
    pub gpu_temp_c: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub timestamp: DateTime<Utc>,
    pub identity: SystemIdentity,
    pub cpu_usage_pct: f32,
    pub cpu_temp_c: Option<f32>,
    #[serde(default)]
    pub cpu_temp_source: String,
    pub motherboard_temp_c: Option<f32>,
    pub vrm_temp_c: Option<f32>,
    pub pch_temp_c: Option<f32>,
    pub ram_usage_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub gpu_name: Option<String>,
    pub gpu_usage_pct: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub gpu_power_w: Option<f32>,
    pub vram_used_mb: Option<f32>,
    pub vram_total_mb: Option<f32>,
    pub net_down_mbs: f32,
    pub net_up_mbs: f32,
    pub fans: Vec<FanReading>,
    pub conflicts: ServiceConflicts,
    pub pawnio_available: bool,
    pub pawnio_version: u32,
    pub nct6687d_available: bool,
    pub nvml_available: bool,
    pub is_elevated: bool,
    pub emergency_cooling: bool,
    pub active_alerts: Vec<String>,
    #[serde(default)]
    pub last_fan_error: Option<String>,
}

impl Default for HardwareSnapshot {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            identity: SystemIdentity::default(),
            cpu_usage_pct: 0.0,
            cpu_temp_c: None,
            cpu_temp_source: "Unavailable".into(),
            motherboard_temp_c: None,
            vrm_temp_c: None,
            pch_temp_c: None,
            ram_usage_pct: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 32.0,
            gpu_name: None,
            gpu_usage_pct: None,
            gpu_temp_c: None,
            gpu_power_w: None,
            vram_used_mb: None,
            vram_total_mb: None,
            net_down_mbs: 0.0,
            net_up_mbs: 0.0,
            fans: Vec::new(),
            conflicts: ServiceConflicts::default(),
            pawnio_available: false,
            pawnio_version: 0,
            nct6687d_available: false,
            nvml_available: false,
            is_elevated: false,
            emergency_cooling: false,
            active_alerts: Vec::new(),
            last_fan_error: None,
        }
    }
}

impl HardwareSnapshot {
    pub fn vram_usage_pct(&self) -> f32 {
        match (self.vram_used_mb, self.vram_total_mb) {
            (Some(u), Some(t)) if t > 0.0 => ((u / t) * 100.0).clamp(0.0, 100.0),
            _ => 0.0,
        }
    }
}

/// Multi-resolution ring buffer storing 1-second samples up to 1 hour (3600 points).
#[derive(Debug, Clone)]
pub struct TelemetryHistory {
    samples: VecDeque<TelemetryPoint>,
    capacity: usize,
    /// How many were ever added; gives every sample a fixed number.
    pushed: u64,
}

impl TelemetryHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity),
            capacity,
            pushed: 0,
        }
    }

    pub fn push(&mut self, point: TelemetryPoint) {
        if self.samples.len() >= self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(point);
        self.pushed += 1;
    }

    pub fn pushed(&self) -> u64 {
        self.pushed
    }

    /// The trailing `window_secs` (and a few seconds more, which slide out of the graph) as (seconds ago, values), oldest first, ending with the newest
    /// sample at 0. Longer windows are averaged in blocks of whole seconds; the blocks stay in place
    /// while time moves on, so the line slides instead of trembling.
    pub fn window(&self, window_secs: usize, max_points: usize) -> Vec<(f32, TelemetryPoint)> {
        let len = self.samples.len();
        if len == 0 || max_points == 0 {
            return Vec::new();
        }
        let block = window_secs.max(1).div_ceil(max_points) as u64;
        let take = len.min(window_secs.max(1) + 4 * block as usize);
        let first = self.pushed - take as u64;
        let mut out: Vec<(f32, TelemetryPoint)> = Vec::with_capacity(take / block as usize + 2);
        let mut at = first;
        while at < self.pushed {
            let end = ((at / block + 1) * block).min(self.pushed);
            let part = (at..end).map(|n| &self.samples[len - (self.pushed - n) as usize]);
            let mean = |of: fn(&TelemetryPoint) -> f32| part.clone().map(of).sum::<f32>() / (end - at) as f32;
            let middle = (at + end - 1) as f32 / 2.0 - first as f32;
            out.push((
                (take - 1) as f32 - middle,
                TelemetryPoint {
                    cpu_pct: mean(|p| p.cpu_pct),
                    gpu_pct: mean(|p| p.gpu_pct),
                    ram_pct: mean(|p| p.ram_pct),
                    vram_pct: mean(|p| p.vram_pct),
                    cpu_temp_c: mean(|p| p.cpu_temp_c),
                    gpu_temp_c: mean(|p| p.gpu_temp_c),
                },
            ));
            at = end;
        }
        if let Some(now) = self.samples.back().filter(|_| out.last().is_some_and(|l| l.0 > 0.0)) {
            out.push((0.0, now.clone()));
        }
        out
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.samples.len()
    }
}

/// Gives every fan back to the motherboard and the graphics card, without having been the one that
/// took them. Used when the app was cut off. Returns what was done, for the log.
pub fn hand_fans_back() -> Result<String, String> {
    if win_sys::check_service_conflicts().fancontrol_running {
        return Ok("Another fan program is in charge, fans left alone".into());
    }
    if let Ok(card) = nvidia::NvidiaMonitor::open() {
        card.restore_all_defaults();
    }
    let pawn = pawnio::PawnIo::open().map_err(|e| format!("{e:?}"))?;
    let mut chip = nct6687d::Nct6687d::probe(&pawn).map_err(|e| format!("{e:?}"))?;
    let (before, after) = chip.hand_back(&pawn)?;
    if after != 0 {
        return Err(format!("the motherboard kept manual fans (before {before:08b}, after {after:08b})"));
    }
    Ok(format!("Fans handed back to the motherboard ({} were manual)", before.count_ones()))
}

pub struct HardwareManager {
    win_sampler: win_sys::WindowsSystemSampler,
    pawn: Option<Arc<pawnio::PawnIo>>,
    nct: Option<nct6687d::Nct6687d>,
    nvml: Option<nvidia::NvidiaMonitor>,
    identity: SystemIdentity,
    cooling: SmartCoolingEngine,
    pub last_snapshot: HardwareSnapshot,
    pub history: TelemetryHistory,
    tick_counter: u64,
    cached_conflicts: ServiceConflicts,
}

impl HardwareManager {
    pub fn new() -> Self {
        let identity = win_sys::read_system_identity();
        let pawn = pawnio::PawnIo::open().ok().map(Arc::new);
        let nct = pawn
            .as_deref()
            .and_then(|p| nct6687d::Nct6687d::probe(p).ok());
        let nvml = nvidia::NvidiaMonitor::open().ok();
        let conflicts = win_sys::check_service_conflicts();

        let mut mgr = Self {
            win_sampler: win_sys::WindowsSystemSampler::new(),
            pawn,
            nct,
            nvml,
            identity,
            cooling: SmartCoolingEngine::new(),
            last_snapshot: HardwareSnapshot::default(),
            history: TelemetryHistory::new(3600),
            tick_counter: 0,
            cached_conflicts: conflicts,
        };
        mgr.last_snapshot.identity = mgr.identity.clone();
        mgr.last_snapshot.pawnio_available = mgr.pawn.is_some();
        mgr.last_snapshot.nct6687d_available = mgr.nct.is_some();
        mgr.last_snapshot.nvml_available = mgr.nvml.is_some();
        mgr.last_snapshot.conflicts = mgr.cached_conflicts.clone();
        mgr
    }

    pub fn pawnio(&self) -> Option<&pawnio::PawnIo> {
        self.pawn.as_deref()
    }

    pub fn pawnio_arc(&self) -> Option<Arc<pawnio::PawnIo>> {
        self.pawn.clone()
    }

    pub fn poll_and_apply(&mut self, cfg: &AppConfig) -> HardwareSnapshot {
        self.tick_counter += 1;
        if self.tick_counter % 10 == 1 {
            self.cached_conflicts = win_sys::check_service_conflicts();
        }

        let sys = self.win_sampler.sample();
        let msr_cpu = self
            .pawn
            .as_ref()
            .and_then(|p| p.read_intel_package_temp_c().ok());

        let (ec_cpu_temp, mb_temp, vrm_temp, pch_temp, nct_fans) = match (&self.pawn, &self.nct) {
            (Some(p), Some(nct)) => {
                let readings = nct.read_sensors(p);
                (
                    readings.ec_cpu_temp_c,
                    readings.system_temp_c,
                    readings.vrm_temp_c,
                    readings.pch_temp_c,
                    readings.fans,
                )
            }
            _ => (None, None, None, None, Vec::new()),
        };
        let (cpu_temp, cpu_temp_source) = if let Some((t, src)) = msr_cpu {
            (Some(t), src.to_string())
        } else if let Some(t) = ec_cpu_temp {
            (Some(t), "NCT6687D EC Fallback".to_string())
        } else {
            (None, "Unavailable (run as Administrator)".to_string())
        };

        let gpu = self.nvml.as_ref().and_then(|n| n.sample().ok());
        if let Some(ref g) = gpu {
            if !g.name.is_empty() {
                self.identity.gpu_name = g.name.clone();
            }
        }

        let profile = cfg.active_profile();
        self.cooling.clear_emergency_flag();

        let mut fans = Vec::new();
        let mut last_fan_error: Option<String> = None;

        // Motherboard fans (NCT6687D): detect ONLY actually connected/spinning headers automatically
        if !nct_fans.is_empty() {
            for f in &nct_fans {
                // Only display physically detected headers (spinning RPM > 0, or CPU/Pump if PWM > 0)
                if f.rpm == 0 && (f.index >= 2 || f.duty_percent <= 0.1) {
                    continue;
                }
                let id = format!("nct6687d/{}", f.index);
                // Header 0 (`CPU_FAN1`) drives the AIO liquid cooler pump (stalls <36%, max 4,000 RPM)
                let is_pump = f.index == 0;
                let chan_cfg = cfg.fan_channels.iter().find(|c| c.id == id);
                let label = chan_cfg
                    .map(|c| c.label.clone())
                    .unwrap_or_else(|| f.default_name.to_string());
                let (manual, manual_pct, mut min_p, max_p, su, sd, start_p, stop_p) = chan_cfg
                    .map(|c| {
                        (
                            c.manual_override,
                            c.manual_percent,
                            c.min_percent,
                            c.max_percent,
                            c.step_up,
                            c.step_down,
                            c.start_percent,
                            c.stop_percent,
                        )
                    })
                    .unwrap_or(if is_pump {
                        (false, 75.0, 65.0, 100.0, 8.0, 6.0, 70.0, 0.0)
                    } else {
                        (false, 45.0, 25.0, 100.0, 8.0, 6.0, 30.0, 0.0)
                    });
                if is_pump {
                    // Hard safety floor so the AIO liquid pump can NEVER stall below 65%
                    min_p = min_p.max(65.0);
                }

                let target = self.cooling.compute_channel(
                    &id,
                    false,
                    is_pump,
                    profile.cooling_mode,
                    &profile.custom_curve.cpu_points,
                    &profile.custom_curve.gpu_points,
                    &profile.custom_curve.hysteresis,
                    manual,
                    manual_pct,
                    cpu_temp,
                    gpu.as_ref().and_then(|g| g.temp_c),
                    Some(f.rpm),
                    min_p,
                    max_p,
                    su,
                    sd,
                    start_p,
                    stop_p,
                );

                // Write to hardware ONLY if user explicitly enabled fan control AND FanControl.Service is not conflicting
                if f.controllable && cfg.enable_fan_control && !self.cached_conflicts.fancontrol_running {
                    if let (Some(p), Some(nct)) = (&self.pawn, &mut self.nct) {
                        nct.note_readback(f.index, f.duty_percent);
                        if let Err(e) = nct.set_fan_duty(p, f.index, target) {
                            last_fan_error = Some(format!("{label}: {e}"));
                        }
                    }
                }

                fans.push(FanReading {
                    id,
                    label,
                    rpm: f.rpm,
                    current_percent: f.duty_percent,
                    target_percent: target,
                    is_gpu: false,
                    controllable: f.controllable,
                    connected: f.rpm > 0,
                });
            }
        }

        // GPU fans (NVML)
        if let Some(ref g) = gpu {
            for (idx, gf) in g.fans.iter().enumerate() {
                let id = format!("nvapi/{idx}");
                let chan_cfg = cfg.fan_channels.iter().find(|c| c.id == id);
                let label = chan_cfg
                    .map(|c| c.label.clone())
                    .unwrap_or_else(|| format!("GPU Fan {}", idx + 1));
                let (manual, manual_pct, min_p, max_p, su, sd, start_p, stop_p) = chan_cfg
                    .map(|c| {
                        (
                            c.manual_override,
                            c.manual_percent,
                            c.min_percent,
                            c.max_percent,
                            c.step_up,
                            c.step_down,
                            c.start_percent,
                            c.stop_percent,
                        )
                    })
                    .unwrap_or((false, 40.0, 0.0, 100.0, 8.0, 8.0, 30.0, 20.0));

                let target = self.cooling.compute_channel(
                    &id,
                    true,
                    false,
                    profile.cooling_mode,
                    &profile.custom_curve.cpu_points,
                    &profile.custom_curve.gpu_points,
                    &profile.custom_curve.hysteresis,
                    manual,
                    manual_pct,
                    cpu_temp,
                    g.temp_c,
                    gf.rpm,
                    min_p,
                    max_p,
                    su,
                    sd,
                    start_p,
                    stop_p,
                );

                if cfg.enable_fan_control && !self.cached_conflicts.fancontrol_running {
                    if let Some(nv) = &self.nvml {
                        if let Err(e) = nv.set_fan_duty(idx as u32, target.round() as u32) {
                            last_fan_error = Some(format!("{label}: {e}"));
                        }
                    }
                }

                fans.push(FanReading {
                    id,
                    label,
                    rpm: gf.rpm.unwrap_or(0),
                    current_percent: gf.duty_percent as f32,
                    target_percent: target,
                    is_gpu: true,
                    controllable: true,
                    connected: true,
                });
            }
        }

        let mut active_alerts = Vec::new();
        if cfg.alerts.enabled {
            if let Some(ct) = cpu_temp {
                if ct >= cfg.alerts.cpu_high_temp_c {
                    active_alerts.push(format!(
                        "High CPU temperature: {:.0}°C (limit {:.0}°C)",
                        ct, cfg.alerts.cpu_high_temp_c
                    ));
                }
            }
            if let Some(gt) = gpu.as_ref().and_then(|g| g.temp_c) {
                if gt >= cfg.alerts.gpu_high_temp_c {
                    active_alerts.push(format!(
                        "High GPU temperature: {:.0}°C (limit {:.0}°C)",
                        gt, cfg.alerts.gpu_high_temp_c
                    ));
                }
            }
        }

        let snap = HardwareSnapshot {
            timestamp: Utc::now(),
            identity: self.identity.clone(),
            cpu_usage_pct: sys.cpu_usage_pct,
            cpu_temp_c: cpu_temp,
            cpu_temp_source,
            motherboard_temp_c: mb_temp,
            vrm_temp_c: vrm_temp,
            pch_temp_c: pch_temp,
            ram_usage_pct: sys.ram_usage_pct,
            ram_used_gb: sys.ram_used_gb,
            ram_total_gb: sys.ram_total_gb,
            gpu_name: gpu.as_ref().map(|g| g.name.clone()),
            gpu_usage_pct: gpu.as_ref().and_then(|g| g.usage_pct),
            gpu_temp_c: gpu.as_ref().and_then(|g| g.temp_c),
            gpu_power_w: gpu.as_ref().and_then(|g| g.power_w),
            vram_used_mb: gpu.as_ref().and_then(|g| g.vram_used_mb),
            vram_total_mb: gpu.as_ref().and_then(|g| g.vram_total_mb),
            net_down_mbs: sys.net_down_mbs,
            net_up_mbs: sys.net_up_mbs,
            fans,
            conflicts: self.cached_conflicts.clone(),
            pawnio_available: self.pawn.is_some(),
            pawnio_version: self.pawn.as_ref().map(|p| p.version).unwrap_or(0),
            nct6687d_available: self.nct.is_some(),
            nvml_available: self.nvml.is_some(),
            is_elevated: win_sys::is_elevated(),
            emergency_cooling: self.cooling.emergency_active,
            active_alerts,
            last_fan_error,
        };

        self.history.push(TelemetryPoint {
            cpu_pct: snap.cpu_usage_pct,
            gpu_pct: snap.gpu_usage_pct.unwrap_or(0.0),
            ram_pct: snap.ram_usage_pct,
            vram_pct: snap.vram_usage_pct(),
            cpu_temp_c: snap.cpu_temp_c.unwrap_or(0.0),
            gpu_temp_c: snap.gpu_temp_c.unwrap_or(0.0),
        });

        self.last_snapshot = snap.clone();
        snap
    }

    /// Force immediate smooth transition when the user clicks a new Cooling Mode or Profile.
    pub fn notify_cooling_mode_changed(&mut self) {
        self.cooling.on_mode_changed();
    }

    /// After Sleep/Hibernate the board firmware owns the fans again: forget cached writes so the
    /// next poll re-applies the active cooling mode immediately.
    pub fn notify_system_resumed(&mut self) {
        if let Some(nct) = &mut self.nct {
            nct.invalidate_write_cache();
        }
        self.cooling.on_mode_changed();
    }

    /// Restore motherboard and GPU fans back to automatic BIOS/driver defaults on clean exit.
    pub fn restore_fans_to_default(&mut self) {
        if let (Some(p), Some(nct)) = (&self.pawn, &mut self.nct) {
            nct.restore_all_defaults(p);
        }
        if let Some(nv) = &self.nvml {
            nv.restore_all_defaults();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_history_ring_buffer_and_downsampling() {
        let mut h = TelemetryHistory::new(100);
        for i in 0..150 {
            h.push(TelemetryPoint {
                cpu_pct: i as f32,
                gpu_pct: 50.0,
                ram_pct: 40.0,
                vram_pct: 30.0,
                cpu_temp_c: 45.0,
                gpu_temp_c: 55.0,
            });
        }
        assert_eq!(h.len(), 100);
        let w = h.window(60, 20);
        assert_eq!(w.len(), 25);
        assert_eq!((w[4].0, w[4].1.cpu_pct), (58.0, 91.0), "average of 90, 91 and 92");
        assert_eq!((w[24].0, w[24].1.cpu_pct), (0.0, 149.0), "ends with the newest sample");
        // Not running for long yet: only as far back as there is data
        let mut h = TelemetryHistory::new(100);
        (0..10).for_each(|_| h.push(w[0].1.clone()));
        let w = h.window(60, 60);
        assert_eq!((w.len(), w[0].0, w[9].0), (10, 9.0, 0.0));
    }
}
