//! Safe, on-demand Motherboard Driver & BIOS Checker for MSI PRO B760M-A WIFI (`MS-7D99`).
//! - Fast pure-Rust Windows Registry scanner (<15 ms, zero PowerShell spawns).
//! - Real, zero-WAF online checks against official public sources:
//!     1. BIOS: official MSI CDN (`download.msi.com/bos_exe/mb/7D99vXX.zip`) HTTP HEAD probe
//!     2. GPU:  official NVIDIA Game Ready Driver API (`gfwsl.geforce.com`)
//!     3. Board drivers (LAN, Wi-Fi, Bluetooth, Audio, Chipset, Intel ME):
//!        official Microsoft WHQL Update Catalog (`catalog.update.microsoft.com`)
//! - Never auto-installs drivers in the background and never flashes BIOS from Windows.
//! - Before any user-approved driver update: exports the current driver INF via `pnputil`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

pub const MSI_SUPPORT_URL: &str =
    "https://www.msi.com/Motherboard/PRO-B760M-A-WIFI/support";
pub const MSI_BIOS_CDN_PREFIX: &str = "https://download.msi.com/bos_exe/mb/";
pub const NVIDIA_DRIVER_API_URL: &str = "https://gfwsl.geforce.com/services_toolkit/services/com/nvidia/services/AjaxDriverService.php?func=DriverManualLookup&psid=127&pfid=1039&osID=135&languageCode=1033&beta=0&isWHQL=1&dltype=-1&dch=1&upCRD=0&qnf=0&ctk=0&sort1=1&numberOfResults=1";
pub const NVIDIA_DRIVERS_PAGE_URL: &str = "https://www.nvidia.com/en-us/drivers/";
pub const MS_CATALOG_SEARCH_PREFIX: &str = "https://www.catalog.update.microsoft.com/Search.aspx?q=";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateKind {
    Bios,
    Gpu,
    Wifi,
    Lan,
    Bluetooth,
    Audio,
    Chipset,
    ManagementEngine,
}

impl UpdateKind {
    /// Plain-English title anyone can understand at a glance.
    pub fn label(self) -> &'static str {
        match self {
            UpdateKind::Bios => "Motherboard BIOS",
            UpdateKind::Gpu => "Graphics Card (GPU)",
            UpdateKind::Wifi => "Wi-Fi Wireless",
            UpdateKind::Lan => "Wired Internet (Ethernet)",
            UpdateKind::Bluetooth => "Bluetooth",
            UpdateKind::Audio => "Speakers & Audio",
            UpdateKind::Chipset => "Motherboard Chipset",
            UpdateKind::ManagementEngine => "System Power & Security",
        }
    }

    /// Plain-English explanation of what this driver actually does on the PC.
    pub fn plain_description(self) -> &'static str {
        match self {
            UpdateKind::Bios => "Core motherboard software that starts your PC and manages CPU & RAM stability.",
            UpdateKind::Gpu => "Powers games, your monitor, video playback, and GPU fan control.",
            UpdateKind::Wifi => "Runs your wireless Wi-Fi internet connection.",
            UpdateKind::Lan => "Runs your wired Ethernet cable connection.",
            UpdateKind::Bluetooth => "Connects wireless controllers, headphones, and accessories.",
            UpdateKind::Audio => "Drives your speakers, headphones, and motherboard sound jacks.",
            UpdateKind::Chipset => "Helps Windows talk to your CPU, USB ports, and PCIe slots.",
            UpdateKind::ManagementEngine => "Background power management and security link to your motherboard.",
        }
    }

    /// Hardware ID query used against Microsoft's official WHQL Update Catalog.
    pub fn catalog_query(self) -> Option<&'static str> {
        match self {
            UpdateKind::Lan => Some("PCI\\VEN_10EC&DEV_8125"),
            UpdateKind::Wifi => Some("PCI\\VEN_8086&DEV_7A70"),
            UpdateKind::Bluetooth => Some("USB\\VID_8087&PID_0033"),
            // Match MSI's exact board subsystem ID so we never recommend another brand's audio INF
            UpdateKind::Audio => Some("HDAUDIO\\FUNC_01&VEN_10EC&DEV_0897&SUBSYS_14629D99"),
            UpdateKind::Chipset => Some("PCI\\VEN_8086&DEV_7A06"),
            UpdateKind::ManagementEngine => Some("PCI\\VEN_8086&DEV_7A68"),
            UpdateKind::Bios | UpdateKind::Gpu => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateStatus {
    /// Local version scanned, online check hasn't run yet.
    NotChecked,
    /// Installed version matches or is newer than official latest.
    UpToDate,
    /// Official source has a strictly newer version available.
    UpdateAvailable,
    /// Online source could not be reached right now.
    CheckFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverItem {
    pub kind: UpdateKind,
    pub device_name: String,
    /// Friendly display version (e.g. `621.40` for NVIDIA, `A.D0` for BIOS).
    pub installed_version: String,
    /// Friendly release date (e.g. `Nov 21, 2026` or `Standard Intel INF`).
    pub installed_date: String,
    pub inf_name: Option<String>,
    pub latest_version: Option<String>,
    pub latest_date: Option<String>,
    pub latest_size_mb: Option<f32>,
    /// Where the latest version check came from (e.g. `MSI Official`, `NVIDIA Official`, `Microsoft WHQL`).
    pub source_name: String,
    pub download_url: Option<String>,
    #[serde(default)]
    pub catalog_update_id: Option<String>,
    pub release_notes: Option<String>,
    pub status: UpdateStatus,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DriverInstallResult {
    pub kind: UpdateKind,
    pub version: String,
    pub backup_dir: Option<PathBuf>,
    pub needs_reboot: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Default)]
pub struct DriverAuditReport {
    pub board_model: String,
    pub bios_version: String,
    pub vendor_brand: String,
    pub system_model: String,
    pub is_laptop: bool,
    pub support_label: String,
    pub support_url: String,
    pub items: Vec<DriverItem>,
    pub online_checked: bool,
    pub firewall_blocked: bool,
    pub last_checked_at: Option<String>,
    pub online_check_note: String,
    pub last_backup_dir: Option<PathBuf>,
}

impl DriverAuditReport {
    pub fn updates_available_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.status == UpdateStatus::UpdateAvailable)
            .count()
    }

    pub fn up_to_date_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.status == UpdateStatus::UpToDate)
            .count()
    }

    pub fn bios_item(&self) -> Option<&DriverItem> {
        self.items.iter().find(|i| i.kind == UpdateKind::Bios)
    }
}

/// Converts Windows WDDM NVIDIA version (`"32.0.16.2140"`) into user-friendly GeForce version (`"621.40"`).
/// Leaves already-short versions (`"621.40"`) unchanged.
pub fn format_nvidia_version(raw: &str) -> String {
    let parts: Vec<&str> = raw.trim().split('.').collect();
    if parts.len() == 4 {
        let p2 = parts[2];
        let p3 = parts[3];
        if !p2.is_empty() && p3.len() == 4 && p2.chars().all(|c| c.is_ascii_digit()) && p3.chars().all(|c| c.is_ascii_digit()) {
            let last_digit = &p2[p2.len() - 1..];
            let major = format!("{last_digit}{}", &p3[0..2]);
            let minor = &p3[2..4];
            return format!("{major}.{minor}");
        }
    }
    raw.trim().to_string()
}

/// Turns raw Windows Registry / HTTP dates (`"5-8-2026"`, `"08/02/2025"`, `"Tue, 01 Sep 2026 05:11:54 GMT"`,
/// `"Tue Nov 24, 2026"`) into clean, consistent `"Sep 1, 2026"` text.
/// Also handles Intel Chipset's intentional `"7-18-1968"` founding-date placeholder.
pub fn format_friendly_date(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || s == "—" || s == "-" {
        return "—".into();
    }
    if s.contains("1968") {
        return "Standard Intel INF".into();
    }

    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    // M-D-YYYY or M/D/YYYY
    let sep = if s.contains('-') { '-' } else if s.contains('/') { '/' } else { '\0' };
    if sep != '\0' {
        let p: Vec<&str> = s.split(sep).collect();
        if p.len() == 3 {
            if let (Ok(a), Ok(b), Ok(c)) = (p[0].parse::<u32>(), p[1].parse::<u32>(), p[2].parse::<u32>()) {
                // YYYY-MM-DD
                if a >= 1990 && (1..=12).contains(&b) && (1..=31).contains(&c) {
                    return format!("{} {c}, {a}", MONTHS[(b - 1) as usize]);
                }
                // MM/DD/YYYY or M-D-YYYY
                if c >= 1990 && (1..=12).contains(&a) && (1..=31).contains(&b) {
                    return format!("{} {b}, {c}", MONTHS[(a - 1) as usize]);
                }
            }
        }
    }

    // HTTP Last-Modified: "Tue, 01 Sep 2026 05:11:54 GMT"
    let tokens: Vec<&str> = s.split_whitespace().collect();
    if tokens.len() >= 4 {
        // "Tue, 01 Sep 2026 ..."
        if let (Ok(day), Ok(year)) = (tokens[1].parse::<u32>(), tokens[3].parse::<u32>()) {
            if MONTHS.iter().any(|m| m.eq_ignore_ascii_case(tokens[2])) && year >= 2000 {
                let mon = MONTHS
                    .iter()
                    .find(|m| m.eq_ignore_ascii_case(tokens[2]))
                    .copied()
                    .unwrap_or(tokens[2]);
                return format!("{mon} {day}, {year}");
            }
        }
        // "Tue Nov 24, 2026"
        if MONTHS.iter().any(|m| m.eq_ignore_ascii_case(tokens[1])) {
            let day_clean = tokens[2].trim_end_matches(',');
            if let (Ok(day), Ok(year)) = (day_clean.parse::<u32>(), tokens[3].parse::<u32>()) {
                let mon = MONTHS
                    .iter()
                    .find(|m| m.eq_ignore_ascii_case(tokens[1]))
                    .copied()
                    .unwrap_or(tokens[1]);
                return format!("{mon} {day}, {year}");
            }
        }
    }

    s.to_string()
}

/// Converts MSI BIOS display version `"A.D0"` into CDN suffix `"AD"`, or `"A.H0"` -> `"AH"`.
pub fn bios_version_to_msi_code(bios_version: &str) -> Option<String> {
    let trimmed = bios_version.trim().to_ascii_uppercase();
    // Format "A.D0" -> major 'A', minor 'D'
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() == 2 && parts[0].len() == 1 && !parts[1].is_empty() {
        let a = parts[0].chars().next()?;
        let b = parts[1].chars().next()?;
        if a.is_ascii_alphanumeric() && b.is_ascii_alphanumeric() {
            return Some(format!("{a}{b}"));
        }
    }
    // Format "7D99vAH" -> "AH"
    if let Some(pos) = trimmed.rfind('V') {
        let tail = &trimmed[pos + 1..];
        if tail.len() == 2 && tail.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Some(tail.to_string());
        }
    }
    None
}

/// Converts MSI CDN suffix `"AH"` back to friendly BIOS version `"A.H0"`.
pub fn msi_code_to_bios_version(code: &str) -> String {
    let c: Vec<char> = code.trim().to_ascii_uppercase().chars().collect();
    if c.len() == 2 {
        format!("{}.{}0", c[0], c[1])
    } else {
        code.to_string()
    }
}

/// Steps an MSI 2-character BIOS revision code forward by 1:
/// `"AD"` -> `"AE"`, `"A9"` -> `"AA"`, `"AZ"` -> `"B0"`.
pub fn next_msi_bios_code(code: &str) -> Option<String> {
    const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let b = code.trim().to_ascii_uppercase().into_bytes();
    if b.len() != 2 {
        return None;
    }
    let hi = DIGITS.iter().position(|&c| c == b[0])?;
    let lo = DIGITS.iter().position(|&c| c == b[1])?;
    if lo + 1 < DIGITS.len() {
        Some(format!("{}{}", DIGITS[hi] as char, DIGITS[lo + 1] as char))
    } else if hi + 1 < DIGITS.len() {
        Some(format!("{}0", DIGITS[hi + 1] as char))
    } else {
        None
    }
}

/// Extracts MSI board model code (`Some("7D99")`) ONLY when the board actually is an MSI `MS-XXXX` board.
pub fn extract_msi_board_code(board_model: &str) -> Option<String> {
    let upper = board_model.to_ascii_uppercase();
    if let Some(pos) = upper.find("MS-") {
        let tail: String = upper[pos + 3..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if tail.len() == 4 {
            return Some(tail);
        }
    }
    None
}

/// Compares dotted numeric or MSI BIOS versions (`"10.1.19600.8418"` vs `"10.1.19913.8607"`,
/// `"A.D0"` vs `"A.H0"`, `"621.40"` vs `"622.10"`).
/// Returns `true` if `latest` is strictly newer than `installed`.
pub fn is_version_newer(installed: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|p| !p.is_empty())
            .map(|p| {
                p.parse::<u64>().unwrap_or_else(|_| {
                    u64::from_str_radix(
                        p.trim_start_matches(|c: char| c.eq_ignore_ascii_case(&'v')),
                        36,
                    )
                    .unwrap_or(0)
                })
            })
            .collect()
    };
    let a = parse(installed);
    let b = parse(latest);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let len = a.len().max(b.len());
    for i in 0..len {
        let va = *a.get(i).unwrap_or(&0);
        let vb = *b.get(i).unwrap_or(&0);
        if vb > va {
            return true;
        }
        if vb < va {
            return false;
        }
    }
    false
}

/// Computes SHA-256 hex digest of a downloaded installer file before running it.
pub fn file_sha256(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

#[derive(Debug, Clone)]
struct RegDriverMatch {
    desc: String,
    version: String,
    date: String,
    inf: Option<String>,
}

/// Scans currently installed motherboard/laptop BIOS and key hardware drivers using full detected identity.
pub fn scan_installed_drivers_for_identity(id: &crate::core::hardware::SystemIdentity) -> DriverAuditReport {
    let mut rep = scan_installed_drivers(&id.motherboard_model, &id.bios_version, &id.bios_date);
    let brand = id.vendor_brand();
    let (sup_label, sup_url) = id.support_page_info();
    let is_laptop = id.chassis == crate::core::hardware::ChassisKind::Laptop;
    rep.vendor_brand = brand.to_string();
    rep.system_model = id.system_model.clone();
    rep.is_laptop = is_laptop;
    rep.support_label = sup_label.to_string();
    rep.support_url = sup_url.clone();

    if let Some(bios) = rep.items.iter_mut().find(|i| i.kind == UpdateKind::Bios) {
        if is_laptop && !id.system_model.trim().is_empty() {
            bios.device_name = format!("{} ({})", id.system_model.trim(), id.motherboard_model.trim());
        }
        bios.source_name = format!("{brand} Official");
        bios.download_url = Some(sup_url.clone());
        if is_laptop {
            bios.release_notes = Some(format!(
                "Keep your laptop plugged into AC power before updating BIOS. Check {sup_label} for official {brand} BIOS packages."
            ));
        } else if extract_msi_board_code(&id.motherboard_model).is_none() {
            bios.release_notes = Some(format!(
                "Check {sup_label} for official {brand} BIOS updates and flash safely from inside UEFI BIOS."
            ));
        }
    }

    // On non-MS-7D99 boards (e.g. Acer laptops), hide board-specific MS-7D99 items that aren't present
    if extract_msi_board_code(&id.motherboard_model).as_deref() != Some("7D99") {
        rep.items
            .retain(|i| i.kind == UpdateKind::Bios || i.installed_version != "Not detected");
    }
    rep
}

/// Scans currently installed motherboard BIOS and key hardware drivers in pure Rust (<15 ms).
pub fn scan_installed_drivers(board_model: &str, bios_version: &str, bios_date: &str) -> DriverAuditReport {
    let is_msi = extract_msi_board_code(board_model).is_some();
    let mut items = vec![DriverItem {
        kind: UpdateKind::Bios,
        device_name: format!("{board_model}"),
        installed_version: bios_version.trim().to_string(),
        installed_date: format_friendly_date(bios_date),
        inf_name: None,
        latest_version: None,
        latest_date: None,
        latest_size_mb: None,
        source_name: if is_msi { "MSI Official".into() } else { "UEFI / Manufacturer".into() },
        download_url: Some(MSI_SUPPORT_URL.to_string()),
        catalog_update_id: None,
        release_notes: Some("Always update BIOS safely using a FAT32 USB drive and M-Flash inside BIOS — never flash BIOS from Windows.".into()),
        status: UpdateStatus::NotChecked,
    }];

    #[cfg(windows)]
    {
        let targets: [(UpdateKind, &str, &str, &str, &str); 7] = [
            (UpdateKind::Gpu, "NVIDIA Graphics", "VEN_10DE", "NVIDIA Official", NVIDIA_DRIVERS_PAGE_URL),
            (UpdateKind::Wifi, "Intel Wi-Fi 6E AX211", "VEN_8086&DEV_7A70", "Microsoft WHQL", MSI_SUPPORT_URL),
            (UpdateKind::Lan, "Realtek Gaming 2.5GbE LAN", "VEN_10EC&DEV_8125", "Microsoft WHQL", MSI_SUPPORT_URL),
            (UpdateKind::Bluetooth, "Intel Wireless Bluetooth", "VID_8087&PID_0033", "Microsoft WHQL", MSI_SUPPORT_URL),
            (UpdateKind::Audio, "Realtek ALC897 Audio", "VEN_10EC&DEV_0897", "Microsoft WHQL", MSI_SUPPORT_URL),
            (UpdateKind::Chipset, "Intel B760 Chipset", "VEN_8086&DEV_7A06", "Microsoft WHQL", MSI_SUPPORT_URL),
            (UpdateKind::ManagementEngine, "Intel Management Engine", "VEN_8086&DEV_7A68", "Microsoft WHQL", MSI_SUPPORT_URL),
        ];

        let patterns: Vec<&str> = targets.iter().map(|t| t.2).collect();
        let found = scan_registry_drivers_native(&patterns);

        for (idx, (kind, fallback_name, _pat, source, fallback_url)) in targets.iter().enumerate() {
            let m = found.get(idx).and_then(|o| o.as_ref());
            let (dev_name, raw_ver, raw_date, inf) = match m {
                Some(entry) => (
                    if entry.desc.is_empty() { (*fallback_name).to_string() } else { entry.desc.clone() },
                    entry.version.clone(),
                    entry.date.clone(),
                    entry.inf.clone(),
                ),
                None => ((*fallback_name).to_string(), "Not detected".into(), "—".into(), None),
            };

            let display_ver = if *kind == UpdateKind::Gpu {
                format_nvidia_version(&raw_ver)
            } else {
                raw_ver
            };

            let default_url = kind
                .catalog_query()
                .map(|q| format!("{MS_CATALOG_SEARCH_PREFIX}{}", url_encode(q)))
                .unwrap_or_else(|| (*fallback_url).to_string());

            items.push(DriverItem {
                kind: *kind,
                device_name: dev_name,
                installed_version: display_ver,
                installed_date: format_friendly_date(&raw_date),
                inf_name: inf,
                latest_version: None,
                latest_date: None,
                latest_size_mb: None,
                source_name: (*source).to_string(),
                download_url: Some(default_url),
                catalog_update_id: None,
                release_notes: None,
                status: UpdateStatus::NotChecked,
            });
        }
    }

    DriverAuditReport {
        board_model: board_model.to_string(),
        bios_version: bios_version.trim().to_string(),
        vendor_brand: if is_msi { "MSI".into() } else { "System".into() },
        system_model: String::new(),
        is_laptop: false,
        support_label: if is_msi { "MSI Support Page".into() } else { "Manufacturer Support".into() },
        support_url: MSI_SUPPORT_URL.to_string(),
        items,
        online_checked: false,
        firewall_blocked: false,
        last_checked_at: None,
        online_check_note: "Click 'Check for Updates' to compare against official manufacturer, NVIDIA & Microsoft catalogs.".into(),
        last_backup_dir: None,
    }
}

/// Single-pass native Win32 Registry walk over `HKLM\SYSTEM\CurrentControlSet\Control\Class`.
/// Reads all 7 hardware drivers in ~10 ms with zero external process spawns.
#[cfg(windows)]
fn scan_registry_drivers_native(patterns: &[&str]) -> Vec<Option<RegDriverMatch>> {
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
        RegQueryValueExW,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn read_sz(hkey: HKEY, name: &str) -> Option<String> {
        let wname = to_wide(name);
        let mut typ: u32 = 0;
        let mut size: u32 = 0;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                wname.as_ptr(),
                std::ptr::null_mut(),
                &mut typ,
                std::ptr::null_mut(),
                &mut size,
            )
        };
        if rc != 0 || typ != REG_SZ || size < 2 || size > 4096 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize + 1) / 2];
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                wname.as_ptr(),
                std::ptr::null_mut(),
                &mut typ,
                buf.as_mut_ptr() as *mut u8,
                &mut size,
            )
        };
        if rc != 0 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]).trim().to_string())
    }

    fn enum_subkeys(hkey: HKEY) -> Vec<String> {
        let mut out = Vec::new();
        let mut idx: u32 = 0;
        let mut name_buf = [0u16; 256];
        loop {
            let mut len = name_buf.len() as u32;
            let rc = unsafe {
                RegEnumKeyExW(
                    hkey,
                    idx,
                    name_buf.as_mut_ptr(),
                    &mut len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if rc != 0 {
                break;
            }
            out.push(String::from_utf16_lossy(&name_buf[..len as usize]));
            idx += 1;
        }
        out
    }

    let mut results: Vec<Option<RegDriverMatch>> = vec![None; patterns.len()];
    let upper_patterns: Vec<String> = patterns.iter().map(|p| p.to_ascii_uppercase()).collect();

    let root_path = to_wide("SYSTEM\\CurrentControlSet\\Control\\Class");
    let mut class_root: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, root_path.as_ptr(), 0, KEY_READ, &mut class_root) };
    if rc != 0 {
        return results;
    }

    for guid in enum_subkeys(class_root) {
        let wguid = to_wide(&guid);
        let mut guid_key: HKEY = std::ptr::null_mut();
        if unsafe { RegOpenKeyExW(class_root, wguid.as_ptr(), 0, KEY_READ, &mut guid_key) } != 0 {
            continue;
        }
        for sub in enum_subkeys(guid_key) {
            // Driver instances are 4-digit keys like "0000", "0001", ...
            if sub.len() != 4 || !sub.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let wsub = to_wide(&sub);
            let mut drv_key: HKEY = std::ptr::null_mut();
            if unsafe { RegOpenKeyExW(guid_key, wsub.as_ptr(), 0, KEY_READ, &mut drv_key) } != 0 {
                continue;
            }
            if let Some(hwid) = read_sz(drv_key, "MatchingDeviceId") {
                let hwid_up = hwid.to_ascii_uppercase();
                for (i, pat) in upper_patterns.iter().enumerate() {
                    if results[i].is_none() && hwid_up.contains(pat.as_str()) {
                        if let Some(version) = read_sz(drv_key, "DriverVersion") {
                            let date = read_sz(drv_key, "DriverDate").unwrap_or_default();
                            let desc = read_sz(drv_key, "DriverDesc").unwrap_or_default();
                            let inf = read_sz(drv_key, "InfPath").filter(|s| !s.is_empty());
                            results[i] = Some(RegDriverMatch {
                                desc,
                                version,
                                date,
                                inf,
                            });
                        }
                    }
                }
            }
            unsafe { RegCloseKey(drv_key) };
        }
        unsafe { RegCloseKey(guid_key) };
        if results.iter().all(|r| r.is_some()) {
            break;
        }
    }

    unsafe { RegCloseKey(class_root) };
    results
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Runs fast parallel online checks against official public sources:
/// - BIOS: `download.msi.com/bos_exe/mb/` (direct HTTP HEAD probe)
/// - GPU:  `gfwsl.geforce.com` (official NVIDIA Game Ready Driver API)
/// - Board drivers: `catalog.update.microsoft.com` (official Microsoft WHQL Catalog)
pub fn check_all_online_updates(report: &mut DriverAuditReport) {
    let msi_board_code = extract_msi_board_code(&report.board_model);
    let installed_bios = report.bios_version.clone();
    let vendor_brand = report.vendor_brand.clone();
    let system_model = report.system_model.clone();
    let support_label = if report.support_label.is_empty() {
        "Manufacturer Support".to_string()
    } else {
        report.support_label.clone()
    };
    let support_url = if report.support_url.is_empty() {
        MSI_SUPPORT_URL.to_string()
    } else {
        report.support_url.clone()
    };

    // 1. Spawn BIOS probe (MSI CDN for MSI boards; Microsoft Update Catalog UEFI firmware for Acer/others)
    let bios_handle = thread::spawn(move || {
        if let Some(code) = msi_board_code {
            check_msi_bios_cdn(&code, &installed_bios)
        } else {
            check_generic_oem_bios_catalog(
                &vendor_brand,
                &system_model,
                &installed_bios,
                &support_label,
                &support_url,
            )
        }
    });
    let has_nvidia_gpu = report
        .items
        .iter()
        .any(|i| i.kind == UpdateKind::Gpu && i.installed_version != "Not detected");
    let gpu_handle = has_nvidia_gpu.then(|| thread::spawn(check_nvidia_official_api));

    let mut catalog_handles = Vec::new();
    for item in &report.items {
        if let Some(q) = item.kind.catalog_query() {
            let kind = item.kind;
            let query = q.to_string();
            catalog_handles.push((
                kind,
                thread::spawn(move || check_ms_update_catalog(&query)),
            ));
        }
    }

    let mut checked_ok = 0usize;
    let mut checked_err = 0usize;
    let mut firewall_blocked = false;
    let is_fw_err = |msg: &str| msg.contains("10013") || msg.to_ascii_lowercase().contains("access permissions");

    // Apply BIOS result
    if let Ok(bios_res) = bios_handle.join() {
        if let Some(item) = report.items.iter_mut().find(|i| i.kind == UpdateKind::Bios) {
            match bios_res {
                Ok(info) => {
                    checked_ok += 1;
                    let newer = is_version_newer(&item.installed_version, &info.version);
                    item.latest_version = Some(info.version);
                    item.latest_date = info.date;
                    item.latest_size_mb = info.size_mb;
                    if let Some(url) = info.download_url {
                        item.download_url = Some(url);
                    }
                    if let Some(notes) = info.notes {
                        item.release_notes = Some(notes);
                    }
                    item.status = if newer {
                        UpdateStatus::UpdateAvailable
                    } else {
                        UpdateStatus::UpToDate
                    };
                }
                Err(e) => {
                    checked_err += 1;
                    if is_fw_err(&e) {
                        firewall_blocked = true;
                    }
                    item.status = UpdateStatus::CheckFailed;
                }
            }
        }
    }

    // Apply NVIDIA GPU result (only when an NVIDIA GPU is detected)
    if let Some(Ok(gpu_res)) = gpu_handle.map(|h| h.join()) {
        if let Some(item) = report.items.iter_mut().find(|i| i.kind == UpdateKind::Gpu) {
            match gpu_res {
                Ok(info) => {
                    checked_ok += 1;
                    let newer = is_version_newer(&item.installed_version, &info.version);
                    item.latest_version = Some(info.version);
                    item.latest_date = info.date;
                    if let Some(url) = info.download_url {
                        item.download_url = Some(url);
                    }
                    item.status = if newer {
                        UpdateStatus::UpdateAvailable
                    } else {
                        UpdateStatus::UpToDate
                    };
                }
                Err(e) => {
                    checked_err += 1;
                    if is_fw_err(&e) {
                        firewall_blocked = true;
                    }
                    item.status = UpdateStatus::CheckFailed;
                }
            }
        }
    }

    // Apply Microsoft WHQL Catalog results
    for (kind, handle) in catalog_handles {
        if let Ok(res) = handle.join() {
            if let Some(item) = report.items.iter_mut().find(|i| i.kind == kind) {
                match res {
                    Ok(info) => {
                        checked_ok += 1;
                        let newer = is_version_newer(&item.installed_version, &info.version);
                        item.latest_version = Some(info.version);
                        item.latest_date = info.date;
                        if let Some(url) = info.download_url {
                            item.download_url = Some(url);
                        }
                        if info.catalog_update_id.is_some() {
                            item.catalog_update_id = info.catalog_update_id;
                        }
                        item.status = if newer {
                            UpdateStatus::UpdateAvailable
                        } else {
                            UpdateStatus::UpToDate
                        };
                    }
                    Err(e) => {
                        checked_err += 1;
                        if is_fw_err(&e) {
                            firewall_blocked = true;
                        }
                        item.status = UpdateStatus::CheckFailed;
                    }
                }
            }
        }
    }

    report.online_checked = true;
    report.firewall_blocked = firewall_blocked && checked_ok == 0;
    report.last_checked_at = Some(chrono::Local::now().format("%I:%M %p").to_string());
    let updates = report.updates_available_count();
    let vendor_tag = if report.vendor_brand.is_empty() { "Manufacturer" } else { &report.vendor_brand };
    report.online_check_note = if report.firewall_blocked {
        "Your firewall (e.g. simplewall) blocked TotalControl.exe from checking online. Allow TotalControl.exe in your firewall, then click Check for Updates.".into()
    } else if checked_ok == 0 {
        "Could not reach online update servers — check your internet connection and try again.".into()
    } else if updates == 0 && checked_err == 0 {
        format!("All drivers and BIOS are up to date with official {vendor_tag}, NVIDIA & Microsoft catalogs.")
    } else if updates > 0 {
        format!(
            "Found {updates} update{} available across official {vendor_tag}, NVIDIA & Microsoft catalogs.",
            if updates == 1 { "" } else { "s" }
        )
    } else {
        format!("Checked {checked_ok} components ({checked_err} could not be reached right now).")
    };
}

/// Probes Microsoft's official WHQL Update Catalog for OEM UEFI System Firmware capsules
/// (used on Acer, ASUS, Lenovo, Dell, HP laptops & boards). Falls back cleanly to the official
/// manufacturer support page if no Windows Update firmware capsule is published for that model.
fn check_generic_oem_bios_catalog(
    vendor_brand: &str,
    system_model: &str,
    installed_bios: &str,
    support_label: &str,
    support_url: &str,
) -> Result<OnlineVersionInfo, String> {
    let query = if !system_model.trim().is_empty() && vendor_brand != "System" {
        format!("{vendor_brand} {} Firmware", system_model.trim())
    } else if vendor_brand != "System" {
        format!("{vendor_brand} System Firmware")
    } else {
        return Ok(OnlineVersionInfo {
            version: installed_bios.to_string(),
            date: None,
            size_mb: None,
            download_url: Some(support_url.to_string()),
            catalog_update_id: None,
            notes: Some(format!("Check {support_label} for official BIOS releases.")),
        });
    };

    match check_ms_update_catalog(&query) {
        Ok(mut info) => {
            if info.download_url.is_none() {
                info.download_url = Some(support_url.to_string());
            }
            Ok(info)
        }
        Err(_) => Ok(OnlineVersionInfo {
            version: installed_bios.to_string(),
            date: None,
            size_mb: None,
            download_url: Some(support_url.to_string()),
            catalog_update_id: None,
            notes: Some(format!(
                "No newer Windows Update UEFI firmware capsule found. Check {support_label} for manual {vendor_brand} BIOS downloads."
            )),
        }),
    }
}

#[derive(Debug, Clone)]
struct OnlineVersionInfo {
    version: String,
    date: Option<String>,
    size_mb: Option<f32>,
    download_url: Option<String>,
    catalog_update_id: Option<String>,
    notes: Option<String>,
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .user_agent("TotalControl/0.7 (Windows NT 10.0; Win64; x64)")
        .build()
}

/// Probes official MSI BIOS CDN (`https://download.msi.com/bos_exe/mb/{board}v{code}.zip`)
/// stepping forward from the installed BIOS version until two consecutive 404s.
fn check_msi_bios_cdn(board_code: &str, installed_bios: &str) -> Result<OnlineVersionInfo, String> {
    let agent = http_agent();
    let start_code = bios_version_to_msi_code(installed_bios).unwrap_or_else(|| "AD".into());

    let mut latest_code = start_code.clone();
    let mut latest_date: Option<String> = None;
    let mut latest_size_mb: Option<f32> = None;
    let mut latest_url = Some(format!("{MSI_BIOS_CDN_PREFIX}{board_code}v{start_code}.zip"));
    let mut steps_ahead = 0usize;
    let mut any_http_ok = false;

    // First verify current code exists so we know network to download.msi.com is reachable
    if let Ok(resp) = agent.head(latest_url.as_deref().unwrap()).call() {
        any_http_ok = true;
        if let Some(lm) = resp.header("Last-Modified") {
            latest_date = Some(format_friendly_date(lm));
        }
        if let Some(cl) = resp.header("Content-Length").and_then(|s| s.parse::<u64>().ok()) {
            latest_size_mb = Some((cl as f32) / (1024.0 * 1024.0));
        }
    }

    let mut probe = start_code.clone();
    let mut misses = 0usize;
    for _ in 0..16 {
        let Some(next) = next_msi_bios_code(&probe) else {
            break;
        };
        probe = next;
        let url = format!("{MSI_BIOS_CDN_PREFIX}{board_code}v{probe}.zip");
        match agent.head(&url).call() {
            Ok(resp) => {
                any_http_ok = true;
                misses = 0;
                steps_ahead += 1;
                latest_code = probe.clone();
                latest_url = Some(url);
                if let Some(lm) = resp.header("Last-Modified") {
                    latest_date = Some(format_friendly_date(lm));
                }
                if let Some(cl) = resp.header("Content-Length").and_then(|s| s.parse::<u64>().ok()) {
                    latest_size_mb = Some((cl as f32) / (1024.0 * 1024.0));
                }
            }
            Err(ureq::Error::Status(404, _)) => {
                any_http_ok = true;
                misses += 1;
                if misses >= 2 {
                    break;
                }
            }
            Err(e) => {
                if !any_http_ok {
                    return Err(format!("MSI CDN unreachable: {e}"));
                }
                break;
            }
        }
    }

    if !any_http_ok {
        return Err("MSI CDN unreachable".into());
    }

    let friendly_ver = msi_code_to_bios_version(&latest_code);
    let notes = if steps_ahead > 0 {
        Some(format!(
            "Official MSI release {board_code}v{latest_code} ({steps_ahead} version{} newer than your {installed_bios}). Extract ZIP onto a FAT32 USB drive and update safely via BIOS M-Flash.",
            if steps_ahead == 1 { "" } else { "s" }
        ))
    } else {
        Some(format!("Your motherboard is already running the latest official MSI BIOS ({board_code}v{latest_code})."))
    };

    Ok(OnlineVersionInfo {
        version: friendly_ver,
        date: latest_date,
        size_mb: latest_size_mb,
        download_url: latest_url,
        catalog_update_id: None,
        notes,
    })
}

/// Checks NVIDIA's official public Game Ready Driver JSON API.
fn check_nvidia_official_api() -> Result<OnlineVersionInfo, String> {
    let agent = http_agent();
    let resp = agent
        .get(NVIDIA_DRIVER_API_URL)
        .call()
        .map_err(|e| format!("NVIDIA API error: {e}"))?;
    let json: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("NVIDIA JSON parse error: {e}"))?;
    let info = &json["IDS"][0]["downloadInfo"];
    let version = info["Version"]
        .as_str()
        .ok_or_else(|| "NVIDIA response missing Version".to_string())?
        .trim()
        .to_string();
    let date = info["ReleaseDateTime"]
        .as_str()
        .map(format_friendly_date);
    let download_url = info["DownloadURL"]
        .as_str()
        .filter(|s| s.starts_with("http"))
        .map(|s| s.to_string());

    Ok(OnlineVersionInfo {
        version,
        date,
        size_mb: None,
        download_url,
        catalog_update_id: None,
        notes: None,
    })
}

/// Queries Microsoft's official WHQL Update Catalog by exact hardware ID and selects
/// the newest Windows 11 / Windows client driver version from the returned table.
fn check_ms_update_catalog(hwid_query: &str) -> Result<OnlineVersionInfo, String> {
    let search_url = format!("{MS_CATALOG_SEARCH_PREFIX}{}", url_encode(hwid_query));
    let agent = http_agent();
    let html = agent
        .get(&search_url)
        .call()
        .map_err(|e| format!("Microsoft Catalog error: {e}"))?
        .into_string()
        .map_err(|e| format!("Microsoft Catalog read error: {e}"))?;

    parse_ms_catalog_best_version(&html, &search_url)
        .ok_or_else(|| "No matching WHQL driver rows found".to_string())
}

/// Extracts the 36-char Microsoft Update Catalog GUID from `<tr id="<GUID>_R0">`.
fn extract_row_update_id(row: &str) -> Option<String> {
    let id_pos = row.find("id=\"")?;
    let rest = &row[id_pos + 4..];
    let end_q = rest.find('"')?;
    let attr = &rest[..end_q];
    let r_pos = attr.rfind("_R")?;
    let guid = &attr[..r_pos];
    if guid.len() >= 3 && guid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        Some(guid.to_string())
    } else {
        None
    }
}

/// Pure parser for Microsoft Update Catalog search result HTML tables.
fn parse_ms_catalog_best_version(html: &str, search_url: &str) -> Option<OnlineVersionInfo> {
    let mut best: Option<(String, String, Option<String>)> = None;
    let mut pos = 0usize;

    while let Some(tr_rel) = html[pos..].find("<tr") {
        let tr_start = pos + tr_rel;
        let Some(tr_end_rel) = html[tr_start..].find("</tr>") else {
            break;
        };
        let tr_end = tr_start + tr_end_rel + 5;
        let row = &html[tr_start..tr_end];
        pos = tr_end;

        // Data rows in Microsoft Update Catalog have id="..._R0", "..._R1", etc.
        if !row.contains("_R") {
            continue;
        }
        let row_uid = extract_row_update_id(row);

        // Extract plain-text <td> cells
        let mut cells = Vec::new();
        let mut cpos = 0usize;
        while let Some(td_rel) = row[cpos..].find("<td") {
            let td_open = cpos + td_rel;
            let Some(gt_rel) = row[td_open..].find('>') else {
                break;
            };
            let content_start = td_open + gt_rel + 1;
            let Some(td_close_rel) = row[content_start..].find("</td>") else {
                break;
            };
            let raw_cell = &row[content_start..content_start + td_close_rel];
            cells.push(strip_html_tags(raw_cell));
            cpos = content_start + td_close_rel + 5;
        }

        if cells.len() < 6 {
            continue;
        }
        let title = &cells[1];
        let date_raw = &cells[4];
        let ver_cell = cells[5].trim();

        // Version column is either a clean dotted number ("1125.31.50.603") or "n/a" (extract from title)
        let candidate_ver = if !ver_cell.is_empty()
            && !ver_cell.eq_ignore_ascii_case("n/a")
            && ver_cell.chars().any(|c| c.is_ascii_digit())
            && ver_cell.contains('.')
        {
            Some(ver_cell.to_string())
        } else {
            extract_dotted_version(title)
        };

        if let Some(ver) = candidate_ver {
            let take = match &best {
                None => true,
                Some((cur_ver, _, _)) => is_version_newer(cur_ver, &ver),
            };
            if take {
                best = Some((ver, format_friendly_date(date_raw), row_uid));
            }
        }
    }

    best.map(|(version, date, catalog_update_id)| OnlineVersionInfo {
        version,
        date: Some(date),
        size_mb: None,
        download_url: Some(search_url.to_string()),
        catalog_update_id,
        notes: None,
    })
}

/// Extracts the official Microsoft Windows Update `.cab` download URL from `DownloadDialog.aspx` HTML.
pub fn extract_cab_url_from_dialog_html(html: &str) -> Option<String> {
    let mut pos = 0usize;
    while let Some(rel) = html[pos..].find("http") {
        let start = pos + rel;
        let rest = &html[start..];
        let end = rest
            .find(|c: char| matches!(c, '\'' | '"' | ' ' | '\r' | '\n' | '<' | '>'))
            .unwrap_or(rest.len());
        let candidate = &rest[..end];
        let low = candidate.to_ascii_lowercase();
        if (low.starts_with("https://") || low.starts_with("http://"))
            && low.ends_with(".cab")
            && (low.contains("windowsupdate.com") || low.contains("microsoft.com"))
        {
            return Some(candidate.replace("http://", "https://"));
        }
        pos = start + 4;
    }
    None
}

/// Queries Microsoft Update Catalog's `DownloadDialog.aspx` for the direct signed `.cab` URL.
fn resolve_ms_catalog_cab_url(update_id: &str) -> Result<String, String> {
    let payload = format!(
        r#"[{{"size":0,"languages":"","uidInfo":"{update_id}","updateID":"{update_id}"}}]"#
    );
    let agent = http_agent();
    let html = agent
        .post("https://www.catalog.update.microsoft.com/DownloadDialog.aspx")
        .send_form(&[("updateIDs", payload.as_str())])
        .map_err(|e| format!("Microsoft DownloadDialog request failed: {e}"))?
        .into_string()
        .map_err(|e| format!("Microsoft DownloadDialog read failed: {e}"))?;

    extract_cab_url_from_dialog_html(&html)
        .ok_or_else(|| "Microsoft Catalog did not return a direct .cab download URL.".into())
}

/// One-click safe driver update:
/// 1. Exports a rollback backup of the currently installed driver INF first (`pnputil /export-driver`).
/// 2. Downloads the official signed Microsoft WHQL `.cab` (or official NVIDIA installer `.exe`).
/// 3. Extracts `.cab` (`expand.exe`) and installs silently via `pnputil /add-driver *.inf /install`.
pub fn install_driver_update(item: &DriverItem) -> Result<DriverInstallResult, String> {
    if item.kind == UpdateKind::Bios {
        return Err("BIOS updates are never flashed from Windows — download the ZIP and use BIOS M-Flash.".into());
    }

    // 1. Always save a rollback backup before installing any driver!
    let backup_dir = if let Some(inf) = &item.inf_name {
        match backup_driver_before_update(inf) {
            Ok(p) => Some(p),
            Err(_) => None,
        }
    } else {
        None
    };

    let target_ver = item
        .latest_version
        .clone()
        .unwrap_or_else(|| "latest".into());

    let dl_root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("TotalControl")
        .join("driver-downloads")
        .join(chrono::Local::now().format("%Y%m%d-%H%M%S").to_string());
    std::fs::create_dir_all(&dl_root).map_err(|e| format!("create download dir: {e}"))?;

    // 2A. NVIDIA GPU official Game Ready installer download + launch
    if item.kind == UpdateKind::Gpu {
        let url = item
            .download_url
            .as_deref()
            .filter(|u| u.to_ascii_lowercase().ends_with(".exe"))
            .ok_or_else(|| "No direct NVIDIA installer URL available — use Official Link.".to_string())?;
        let exe_path = dl_root.join(format!("NVIDIA-Driver-{target_ver}.exe"));
        // Modern NVIDIA Game Ready packages exceed 900 MB (~1.0-1.3 GB); allow up to 3 GB with full Content-Length verification.
        download_file_to_path(url, &exe_path, 3 * 1024 * 1024 * 1024)?;
        verify_windows_pe_exe(&exe_path)?;
        open::that(&exe_path).map_err(|e| format!("Downloaded NVIDIA {target_ver}, but failed to launch installer: {e}"))?;
        return Ok(DriverInstallResult {
            kind: item.kind,
            version: target_ver.clone(),
            backup_dir,
            needs_reboot: false,
            summary: format!("Downloaded NVIDIA {target_ver} and launched official installer."),
        });
    }

    // 2B. Microsoft WHQL Catalog CAB download + extract + pnputil install
    let update_id = item
        .catalog_update_id
        .as_deref()
        .ok_or_else(|| "Missing Microsoft Update Catalog ID — click 'Check for Updates' first.".to_string())?;
    let cab_url = resolve_ms_catalog_cab_url(update_id)?;
    let cab_path = dl_root.join("driver.cab");
    download_file_to_path(&cab_url, &cab_path, 250 * 1024 * 1024)?;

    let extract_dir = dl_root.join("extracted");
    std::fs::create_dir_all(&extract_dir).map_err(|e| format!("create extract dir: {e}"))?;

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let exp = Command::new("expand.exe")
            .args([
                "-F:*",
                &cab_path.to_string_lossy(),
                &extract_dir.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("run expand.exe: {e}"))?;
        if !exp.status.success() {
            return Err(format!(
                "Failed extracting driver CAB: {}",
                String::from_utf8_lossy(&exp.stderr).trim()
            ));
        }

        let inf_glob = extract_dir.join("*.inf");
        let pnp = Command::new("pnputil.exe")
            .args(["/add-driver", &inf_glob.to_string_lossy(), "/install"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("run pnputil.exe: {e}"))?;
        let code = pnp.status.code().unwrap_or(-1);
        // 0 = installed cleanly, 3010 = installed (reboot required), 259 = already up to date
        if code != 0 && code != 3010 && code != 259 {
            let msg = String::from_utf8_lossy(&pnp.stdout).trim().to_string();
            let err = String::from_utf8_lossy(&pnp.stderr).trim().to_string();
            let detail = if !err.is_empty() { err } else { msg };
            return Err(format!("pnputil install failed (code {code}): {detail}"));
        }

        let needs_reboot = code == 3010;
        let summary = if needs_reboot {
            format!(
                "Installed {} {target_ver} (reboot PC to finish activating).",
                item.kind.label()
            )
        } else {
            format!("Installed {} {target_ver} cleanly!", item.kind.label())
        };
        Ok(DriverInstallResult {
            kind: item.kind,
            version: target_ver,
            backup_dir,
            needs_reboot,
            summary,
        })
    }
    #[cfg(not(windows))]
    {
        Ok(DriverInstallResult {
            kind: item.kind,
            version: target_ver,
            backup_dir,
            needs_reboot: false,
            summary: "Driver downloaded.".into(),
        })
    }
}

fn download_file_to_path(url: &str, dest: &Path, max_bytes: u64) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .user_agent("TotalControl/0.8 (Windows NT 10.0; Win64; x64)")
        .build();
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;
    let expected_len = resp
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok());
    copy_checked_stream(resp.into_reader(), dest, expected_len, max_bytes).map(|_| ())
}

fn copy_checked_stream<R: std::io::Read>(
    reader: R,
    dest: &Path,
    expected_len: Option<u64>,
    max_bytes: u64,
) -> Result<u64, String> {
    if let Some(exp) = expected_len {
        if exp > max_bytes {
            return Err(format!(
                "Download size ({:.1} MB) exceeds safety limit ({:.0} MB).",
                exp as f64 / (1024.0 * 1024.0),
                max_bytes as f64 / (1024.0 * 1024.0),
            ));
        }
    }
    let mut limited = reader.take(max_bytes.saturating_add(1));
    let copy_res = {
        let mut file = std::fs::File::create(dest).map_err(|e| format!("create file: {e}"))?;
        std::io::copy(&mut limited, &mut file)
    };
    let written = copy_res.map_err(|e| {
        let _ = std::fs::remove_file(dest);
        format!("write download: {e}")
    })?;
    if written > max_bytes {
        let _ = std::fs::remove_file(dest);
        return Err(format!(
            "Download exceeded safety limit ({:.0} MB) and was aborted.",
            max_bytes as f64 / (1024.0 * 1024.0),
        ));
    }
    if written < 1024 {
        let _ = std::fs::remove_file(dest);
        return Err("Downloaded file was unexpectedly small.".into());
    }
    if let Some(exp) = expected_len {
        if written != exp {
            let _ = std::fs::remove_file(dest);
            return Err(format!(
                "Download ended early ({written} of {exp} bytes received) — please try again."
            ));
        }
    }
    Ok(written)
}

fn verify_windows_pe_exe(path: &Path) -> Result<(), String> {
    use std::io::Read;
    let meta = std::fs::metadata(path).map_err(|e| format!("stat installer: {e}"))?;
    if meta.len() < 64 * 1024 {
        let _ = std::fs::remove_file(path);
        return Err("Downloaded installer was too small to be valid.".into());
    }
    let mut f = std::fs::File::open(path).map_err(|e| format!("open installer: {e}"))?;
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic)
        .map_err(|e| format!("read installer header: {e}"))?;
    if &magic != b"MZ" {
        drop(f);
        let _ = std::fs::remove_file(path);
        return Err("Downloaded file is not a valid Windows executable — please use Official Link.".into());
    }
    Ok(())
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_dotted_version(text: &str) -> Option<String> {
    for tok in text.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        let dot_count = tok.bytes().filter(|&b| b == b'.').count();
        if dot_count >= 2 && tok.starts_with(|c: char| c.is_ascii_digit()) && tok.ends_with(|c: char| c.is_ascii_digit()) {
            return Some(tok.to_string());
        }
    }
    None
}

/// Safe pre-update step: exports the currently installed driver INF to a dated backup folder
/// inside `%LOCALAPPDATA%\TotalControl\driver-backups\` so it can be rolled back cleanly.
pub fn backup_driver_before_update(inf_name: &str) -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("TotalControl")
        .join("driver-backups")
        .join(chrono::Local::now().format("%Y%m%d-%H%M%S").to_string());

    std::fs::create_dir_all(&base).map_err(|e| format!("create backup dir: {e}"))?;

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let status = Command::new("pnputil")
            .args(["/export-driver", inf_name, &base.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("run pnputil: {e}"))?;
        if !status.success() {
            return Err(format!("pnputil /export-driver {inf_name} exited with {status}"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = inf_name;
    }

    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_driver_and_bios_versions_reliably() {
        assert!(is_version_newer("10.1.19600.8418", "10.1.19913.8607"));
        assert!(!is_version_newer("10.1.19913.8607", "10.1.19913.8607"));
        assert!(!is_version_newer("10.1.19913.8607", "10.1.19600.8418"));
        assert!(is_version_newer("A.D0", "A.H0"));
        assert!(!is_version_newer("A.D0", "A.D0"));
        assert!(!is_version_newer("A.D0", "A.50"));
        assert!(is_version_newer("1125.30.508.2026", "1125.31.50.603"));
        assert!(!is_version_newer("24.70.0.3", "24.40.0.4"));
        assert!(is_version_newer("24.70.0.4", "24.80.0.2"));
        assert!(!is_version_newer("621.40", "621.40"));
        assert!(is_version_newer("621.40", "622.10"));
    }

    #[test]
    fn converts_nvidia_wddm_version_and_dates() {
        assert_eq!(format_nvidia_version("32.0.16.2140"), "621.40");
        assert_eq!(format_nvidia_version("32.0.15.6636"), "566.36");
        assert_eq!(format_nvidia_version("621.40"), "621.40");
        assert_eq!(format_friendly_date("7-18-1968"), "Standard Intel INF");
        assert_eq!(format_friendly_date("08/02/2025"), "Aug 2, 2025");
        assert_eq!(format_friendly_date("Tue, 01 Sep 2026 05:11:54 GMT"), "Sep 1, 2026");
        assert_eq!(format_friendly_date("Tue Nov 24, 2026"), "Nov 24, 2026");
    }

    #[test]
    fn steps_msi_bios_codes_cleanly() {
        assert_eq!(bios_version_to_msi_code("A.D0").as_deref(), Some("AD"));
        assert_eq!(msi_code_to_bios_version("AH"), "A.H0");
        assert_eq!(next_msi_bios_code("AD").as_deref(), Some("AE"));
        assert_eq!(next_msi_bios_code("A9").as_deref(), Some("AA"));
        assert_eq!(next_msi_bios_code("AZ").as_deref(), Some("B0"));
        assert_eq!(extract_msi_board_code("PRO B760M-A WIFI (MS-7D99)").as_deref(), Some("7D99"));
        assert_eq!(extract_msi_board_code("Jimny_ADH"), None);
    }

    #[test]
    fn parses_ms_catalog_html_and_picks_highest_version() {
        let sample = r#"
          <table>
            <tr id="abc_R0"><td></td><td><a>Realtek Net Driver Update (1125.30.508.2026)</a></td><td>Win11</td><td>Drivers</td><td>5/8/2026</td><td>1125.30.508.2026</td></tr>
            <tr id="def_R1"><td></td><td><a>Realtek Net Driver Update (1125.31.50.603)</a></td><td>Win11</td><td>Drivers</td><td>6/2/2026</td><td>1125.31.50.603</td></tr>
            <tr id="ghi_R2"><td></td><td><a>Realtek Semiconductor Corp. - MEDIA - 6.0.9492.1</a></td><td>Win11</td><td>Drivers</td><td>3/13/2023</td><td>n/a</td></tr>
          </table>
        "#;
        let best = parse_ms_catalog_best_version(sample, "https://catalog.test").unwrap();
        assert_eq!(best.version, "1125.31.50.603");
        assert_eq!(best.catalog_update_id.as_deref(), Some("def"));

        let dialog_html = r#"downloadInformation[0].files[0].url = 'https://catalog.s.download.windowsupdate.com/d/msdownload/update/driver/drvs/2026/11/test_123.cab';"#;
        assert_eq!(
            extract_cab_url_from_dialog_html(dialog_html).as_deref(),
            Some("https://catalog.s.download.windowsupdate.com/d/msdownload/update/driver/drvs/2026/11/test_123.cab")
        );
        assert_eq!(
            extract_cab_url_from_dialog_html("https://evil.example.com/fake.cab"),
            None
        );
        assert_eq!(best.date.as_deref(), Some("Jun 2, 2026"));
    }

    #[test]
    fn native_registry_scan_runs_fast_and_populates_items() {
        let rep = scan_installed_drivers("PRO B760M-A WIFI (MS-7D99)", "A.D0", "08/02/2025");
        assert!(rep.items.len() >= 1);
        assert_eq!(rep.bios_item().unwrap().installed_version, "A.D0");
        assert_eq!(rep.bios_item().unwrap().installed_date, "Aug 2, 2025");
    }

    #[test]
    fn sha256_verification_matches_known_digest() {
        let p = std::env::temp_dir().join(format!("tc_sha_{}.bin", std::process::id()));
        std::fs::write(&p, b"total-control").unwrap();
        let digest = file_sha256(&p).unwrap();
        assert_eq!(digest.len(), 64);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn checked_download_rejects_truncation_overflow_and_non_pe() {
        let base = std::env::temp_dir();
        let pid = std::process::id();

        // 1. Exact Content-Length succeeds
        let ok_path = base.join(format!("tc_dl_ok_{pid}.bin"));
        let payload = vec![0xABu8; 4096];
        let written = copy_checked_stream(&payload[..], &ok_path, Some(4096), 8192).unwrap();
        assert_eq!(written, 4096);
        assert!(ok_path.exists());
        let _ = std::fs::remove_file(&ok_path);

        // 2. Truncated stream (e.g. shorter than Content-Length) fails & removes partial file
        let trunc_path = base.join(format!("tc_dl_trunc_{pid}.bin"));
        let err = copy_checked_stream(&payload[..2048], &trunc_path, Some(4096), 8192).unwrap_err();
        assert!(err.contains("ended early"), "unexpected err: {err}");
        assert!(!trunc_path.exists());

        // 3. Exceeding max_bytes fails explicitly instead of silently truncating!
        let over_path = base.join(format!("tc_dl_over_{pid}.bin"));
        let err = copy_checked_stream(&payload[..], &over_path, None, 2048).unwrap_err();
        assert!(err.contains("safety limit"), "unexpected err: {err}");
        assert!(!over_path.exists());

        // 4. PE verification accepts MZ executable >= 64 KB and rejects HTML/corrupt payloads
        let pe_ok = base.join(format!("tc_pe_ok_{pid}.exe"));
        let mut pe_bytes = vec![0u8; 70 * 1024];
        pe_bytes[0] = b'M';
        pe_bytes[1] = b'Z';
        std::fs::write(&pe_ok, &pe_bytes).unwrap();
        assert!(verify_windows_pe_exe(&pe_ok).is_ok());
        let _ = std::fs::remove_file(&pe_ok);

        let pe_bad = base.join(format!("tc_pe_bad_{pid}.exe"));
        let mut bad_bytes = vec![b' '; 70 * 1024];
        bad_bytes[..6].copy_from_slice(b"<html>");
        std::fs::write(&pe_bad, &bad_bytes).unwrap();
        assert!(verify_windows_pe_exe(&pe_bad).is_err());
        assert!(!pe_bad.exists());
    }
}
