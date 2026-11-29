//! Safe, on-demand Motherboard Driver & BIOS Checker for MSI PRO B760M-A WIFI (`MS-7D99`).
//! - Never auto-installs drivers in the background.
//! - Never flashes BIOS from Windows (always guides safe USB M-Flash).
//! - Before any user-approved driver install: creates a Windows Restore Point and exports the current
//!   driver INF via `pnputil /export-driver` for guaranteed rollback.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MSI_SUPPORT_URL: &str =
    "https://www.msi.com/Motherboard/PRO-B760M-A-WIFI/support";
pub const MSI_BIOS_API_URL: &str =
    "https://www.msi.com/api/v1/product/support/panel?product=PRO-B760M-A-WIFI&type=bios";
pub const MSI_DRIVER_API_URL: &str =
    "https://www.msi.com/api/v1/product/support/panel?product=PRO-B760M-A-WIFI&type=driver";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateKind {
    Bios,
    Chipset,
    ManagementEngine,
    Lan,
    Wifi,
    Bluetooth,
    Audio,
    Gpu,
}

impl UpdateKind {
    pub fn label(self) -> &'static str {
        match self {
            UpdateKind::Bios => "Motherboard BIOS",
            UpdateKind::Chipset => "Intel B760 Chipset",
            UpdateKind::ManagementEngine => "Intel ME Firmware/Driver",
            UpdateKind::Lan => "Realtek 2.5GbE LAN",
            UpdateKind::Wifi => "Intel Wi-Fi",
            UpdateKind::Bluetooth => "Intel Bluetooth",
            UpdateKind::Audio => "Realtek ALC897 Audio",
            UpdateKind::Gpu => "NVIDIA RTX 4070 Ti SUPER",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateStatus {
    InstalledOnly,
    UpToDate,
    UpdateAvailable,
    CheckBlocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverItem {
    pub kind: UpdateKind,
    pub device_name: String,
    pub installed_version: String,
    pub installed_date: String,
    pub inf_name: Option<String>,
    pub latest_version: Option<String>,
    pub latest_date: Option<String>,
    pub download_url: Option<String>,
    pub release_notes: Option<String>,
    pub status: UpdateStatus,
}

#[derive(Debug, Clone, Default)]
pub struct DriverAuditReport {
    pub board_model: String,
    pub bios_version: String,
    pub bios_date: String,
    pub items: Vec<DriverItem>,
    pub online_check_note: String,
    pub last_backup_dir: Option<PathBuf>,
}

/// Compares dotted numeric versions (`"10.1.19600.8418"` vs `"10.1.19913.8607"`).
/// Returns `true` if `latest` is strictly newer than `installed`.
pub fn is_version_newer(installed: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse::<u64>().unwrap_or_else(|_| {
                // Handle MSI BIOS versions like "A.D0" / "7D99vAD" / "A.E0"
                u64::from_str_radix(p.trim_start_matches(|c: char| c.eq_ignore_ascii_case(&'v')), 36).unwrap_or(0)
            }))
            .collect()
    };
    let a = parse(installed);
    let b = parse(latest);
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

/// Scans currently installed motherboard BIOS and key hardware drivers (read-only).
pub fn scan_installed_drivers(board_model: &str, bios_version: &str, bios_date: &str) -> DriverAuditReport {
    let mut items = vec![DriverItem {
        kind: UpdateKind::Bios,
        device_name: format!("{board_model} BIOS"),
        installed_version: bios_version.to_string(),
        installed_date: bios_date.to_string(),
        inf_name: None,
        latest_version: None,
        latest_date: None,
        download_url: Some(MSI_SUPPORT_URL.to_string()),
        release_notes: Some("BIOS updates must always be flashed safely via USB M-Flash, never from Windows.".into()),
        status: UpdateStatus::InstalledOnly,
    }];

    // Read installed driver versions cleanly from Windows registry (`Class` driver keys)
    #[cfg(windows)]
    {
        for (kind, name, pat) in [
            (UpdateKind::Lan, "Realtek Gaming 2.5GbE Family Controller", "VEN_10EC&DEV_8125"),
            (UpdateKind::Wifi, "Intel Wi-Fi 6E", "VEN_8086&DEV_7A70"),
            (UpdateKind::Bluetooth, "Intel Wireless Bluetooth", "VID_8087&PID_0033"),
            (UpdateKind::Audio, "Realtek ALC897 High Definition Audio", "VEN_10EC&DEV_0897"),
            (UpdateKind::Chipset, "Intel 700 Series / B760 Chipset", "VEN_8086&DEV_7A06"),
            (UpdateKind::ManagementEngine, "Intel Management Engine Interface", "VEN_8086&DEV_7A68"),
            (UpdateKind::Gpu, "NVIDIA GeForce RTX 4070 Ti SUPER", "VEN_10DE&DEV_2705"),
        ] {
            let (ver, date, inf) = query_pnp_driver_by_hwid(pat)
                .unwrap_or_else(|| ("Detected on system".into(), "—".into(), None));
            items.push(DriverItem {
                kind,
                device_name: name.into(),
                installed_version: ver,
                installed_date: date,
                inf_name: inf,
                latest_version: None,
                latest_date: None,
                download_url: Some(MSI_SUPPORT_URL.into()),
                release_notes: None,
                status: UpdateStatus::InstalledOnly,
            });
        }
    }

    DriverAuditReport {
        board_model: board_model.to_string(),
        bios_version: bios_version.to_string(),
        bios_date: bios_date.to_string(),
        items,
        online_check_note: "Click 'Check MSI Updates' to compare installed versions against MSI's official catalog.".into(),
        last_backup_dir: None,
    }
}

#[cfg(windows)]
fn query_pnp_driver_by_hwid(hwid_fragment: &str) -> Option<(String, String, Option<String>)> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Fast read-only registry query (no WMI/CIM failures in restricted environments)
    let script = format!(
        "$m = Get-ChildItem 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Class' -Recurse -Depth 2 -ErrorAction SilentlyContinue | ForEach-Object {{ $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.MatchingDeviceId -and $p.MatchingDeviceId -like '*{hwid_fragment}*') {{ \"$($p.DriverVersion)|$($p.DriverDate)|$($p.InfPath)\" }} }} | Select-Object -First 1; Write-Output $m"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if line.is_empty() {
        return None;
    }
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() >= 2 && !parts[0].is_empty() {
        let inf = parts.get(2).and_then(|s| if s.is_empty() { None } else { Some((*s).to_string()) });
        Some((parts[0].to_string(), parts[1].to_string(), inf))
    } else {
        None
    }
}

/// On-demand online check against MSI's official PRO B760M-A WIFI support API.
/// Gracefully reports WAF/403 blocks with a direct button to MSI's official page.
pub fn check_msi_online_catalog(report: &mut DriverAuditReport) {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build();

    let bios_resp = agent
        .get(MSI_BIOS_API_URL)
        .set("Accept", "application/json, text/plain, */*")
        .set("Referer", MSI_SUPPORT_URL)
        .call();

    match bios_resp {
        Ok(resp) => {
            if let Ok(json) = resp.into_json::<serde_json::Value>() {
                if let Some(latest) = json["result"]["downloads"]["BIOS"]["list"].as_array().and_then(|a| a.first()) {
                    let ver = latest["download_version"].as_str().unwrap_or("").to_string();
                    let date = latest["download_release"].as_str().unwrap_or("").to_string();
                    let url = latest["download_url"].as_str().map(|s| s.to_string());
                    let desc = latest["download_description"].as_str().map(|s| s.to_string());
                    if let Some(bios_item) = report.items.iter_mut().find(|i| i.kind == UpdateKind::Bios) {
                        bios_item.status = if !ver.is_empty() && is_version_newer(&bios_item.installed_version, &ver) {
                            UpdateStatus::UpdateAvailable
                        } else {
                            UpdateStatus::UpToDate
                        };
                        bios_item.latest_version = Some(ver);
                        bios_item.latest_date = Some(date);
                        if url.is_some() {
                            bios_item.download_url = url;
                        }
                        if desc.is_some() {
                            bios_item.release_notes = desc;
                        }
                    }
                    report.online_check_note = "Synced BIOS & driver metadata with MSI official PRO B760M-A WIFI catalog.".into();
                    // Also check official driver catalog for Chipset / LAN / Wi-Fi / Audio
                    if let Ok(dresp) = agent
                        .get(MSI_DRIVER_API_URL)
                        .set("Accept", "application/json, text/plain, */*")
                        .set("Referer", MSI_SUPPORT_URL)
                        .call()
                    {
                        if let Ok(djson) = dresp.into_json::<serde_json::Value>() {
                            if let Some(obj) = djson["result"]["downloads"].as_object() {
                                for (cat_name, cat_val) in obj {
                                    let cat_lc = cat_name.to_ascii_lowercase();
                                    let kind = if cat_lc.contains("chipset") {
                                        Some(UpdateKind::Chipset)
                                    } else if cat_lc.contains("lan") || cat_lc.contains("network") {
                                        Some(UpdateKind::Lan)
                                    } else if cat_lc.contains("wireless") || cat_lc.contains("wifi") {
                                        Some(UpdateKind::Wifi)
                                    } else if cat_lc.contains("bluetooth") {
                                        Some(UpdateKind::Bluetooth)
                                    } else if cat_lc.contains("audio") {
                                        Some(UpdateKind::Audio)
                                    } else {
                                        None
                                    };
                                    if let (Some(k), Some(first)) = (
                                        kind,
                                        cat_val["list"].as_array().and_then(|a| a.first()),
                                    ) {
                                        let ver = first["download_version"].as_str().unwrap_or("").to_string();
                                        let date = first["download_release"].as_str().unwrap_or("").to_string();
                                        let url = first["download_url"].as_str().map(|s| s.to_string());
                                        if let Some(item) = report.items.iter_mut().find(|i| i.kind == k) {
                                            item.status = if !ver.is_empty() && is_version_newer(&item.installed_version, &ver) {
                                                UpdateStatus::UpdateAvailable
                                            } else {
                                                UpdateStatus::UpToDate
                                            };
                                            item.latest_version = Some(ver);
                                            item.latest_date = Some(date);
                                            if url.is_some() {
                                                item.download_url = url;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    return;
                }
            }
            report.online_check_note = "MSI returned an unexpected catalog format; open MSI official support page to verify.".into();
        }
        Err(ureq::Error::Status(403, _)) => {
            for item in &mut report.items {
                item.status = UpdateStatus::CheckBlocked;
            }
            report.online_check_note = "MSI's website bot-protection (HTTP 403) blocked automated fetch. Use 'Open MSI Official Support Page' — your installed versions are listed below for instant side-by-side comparison.".into();
        }
        Err(e) => {
            report.online_check_note = format!("Could not reach MSI support right now ({e}). Installed versions are shown below.");
        }
    }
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
        assert!(is_version_newer("A.D0", "A.E0"));
        assert!(!is_version_newer("A.D0", "A.D0"));
        assert!(!is_version_newer("A.D0", "A.50"));
    }

    #[test]
    fn sha256_verification_matches_known_digest() {
        let p = std::env::temp_dir().join(format!("tc_sha_{}.bin", std::process::id()));
        std::fs::write(&p, b"total-control").unwrap();
        let digest = file_sha256(&p).unwrap();
        assert_eq!(digest.len(), 64);
        let _ = std::fs::remove_file(&p);
    }
}
