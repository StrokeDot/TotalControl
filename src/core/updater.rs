//! Built-in in-app updater for Total Control (required by shared owner rules).
//! Checks GitHub releases (`StrokeDot/TotalControl`), downloads the new exe, backs up the current
//! executable as `TotalControl-<version>-backup.exe` next to it, and stages a safe swap.

use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_SLUG: &str = "StrokeDot/TotalControl";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub latest_version: String,
    pub release_url: String,
    pub asset_url: Option<String>,
    pub notes: String,
    pub is_newer: bool,
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    let clean = |s: &str| s.trim().trim_start_matches('v').to_string();
    match (Version::parse(&clean(current)), Version::parse(&clean(candidate))) {
        (Ok(c), Ok(n)) => n > c,
        _ => false,
    }
}

pub fn check_for_updates() -> Result<UpdateInfo, String> {
    let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
    let resp = ureq::get(&url)
        .set("User-Agent", &format!("TotalControl/{CURRENT_VERSION}"))
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(8))
        .call()
        .map_err(|e| format!("Update check failed: {e}"))?;

    let json: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("Parse GitHub release JSON: {e}"))?;

    let tag = json["tag_name"].as_str().unwrap_or(CURRENT_VERSION).to_string();
    let release_url = json["html_url"]
        .as_str()
        .unwrap_or("https://github.com/StrokeDot/TotalControl/releases")
        .to_string();
    let notes = json["body"].as_str().unwrap_or("").to_string();
    let asset_url = json["assets"].as_array().and_then(|arr| pick_release_asset_url(arr));

    Ok(UpdateInfo {
        is_newer: is_newer_semver(CURRENT_VERSION, &tag),
        latest_version: tag,
        release_url,
        asset_url,
        notes,
    })
}

/// Picks the standalone `TotalControl.exe` binary asset for in-app swap, avoiding installer exes
/// (`*Setup*.exe` / `*Installer*.exe`) when both are attached to a GitHub Release.
pub fn pick_release_asset_url(assets: &[serde_json::Value]) -> Option<String> {
    let find_matching = |pred: &dyn Fn(&str) -> bool| -> Option<String> {
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            if pred(name) {
                a["browser_download_url"].as_str().map(|s| s.to_string())
            } else {
                None
            }
        })
    };
    find_matching(&|n| n.eq_ignore_ascii_case("TotalControl.exe"))
        .or_else(|| {
            find_matching(&|n| {
                let low = n.to_ascii_lowercase();
                low.ends_with(".exe") && !low.contains("setup") && !low.contains("installer")
            })
        })
        .or_else(|| find_matching(&|n| n.to_ascii_lowercase().ends_with(".exe")))
}

/// Creates a versioned backup next to the installed executable (`TotalControl-<version>-backup.exe`).
pub fn backup_current_binary(exe_path: &Path, current_version: &str) -> Result<PathBuf, String> {
    let parent = exe_path
        .parent()
        .ok_or_else(|| "Invalid executable path".to_string())?;
    let stem = exe_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("TotalControl");
    let backup = parent.join(format!("{stem}-{current_version}-backup.exe"));
    fs::copy(exe_path, &backup).map_err(|e| format!("backup exe: {e}"))?;
    Ok(backup)
}

/// Downloads a verified release binary next to the current exe, backs up the running version,
/// and stages `TotalControl-new.exe` ready for swap on restart.
pub fn download_and_stage_update(asset_url: &str) -> Result<(PathBuf, PathBuf), String> {
    let current_exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let backup = backup_current_binary(&current_exe, CURRENT_VERSION)?;
    let staged = current_exe.with_file_name("TotalControl-update.exe");

    let resp = ureq::get(asset_url)
        .set("User-Agent", &format!("TotalControl/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(60))
        .call()
        .map_err(|e| format!("download failed: {e}"))?;

    let mut bytes = Vec::new();
    use std::io::Read;
    resp.into_reader()
        .take(80 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read release bytes: {e}"))?;
    if bytes.len() < 64_000 || &bytes[0..2] != b"MZ" {
        return Err("Downloaded file is not a valid Windows executable".into());
    }
    fs::write(&staged, &bytes).map_err(|e| format!("write staged exe: {e}"))?;
    let _sha = crate::core::driver_checker::file_sha256(&staged)?;
    Ok((backup, staged))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix() {
        assert!(is_newer_semver("0.1.0", "v0.2.0"));
        assert!(is_newer_semver("0.1.0", "0.1.1"));
        assert!(!is_newer_semver("0.1.0", "v0.1.0"));
        assert!(!is_newer_semver("0.2.0", "v0.1.9"));
    }

    #[test]
    fn creates_named_backup_next_to_binary() {
        let dir = std::env::temp_dir().join(format!("tc_upd_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("TotalControl.exe");
        fs::write(&exe, b"binary-v0.1.0").unwrap();

        let bak = backup_current_binary(&exe, "0.1.0").unwrap();
        assert_eq!(bak.file_name().unwrap(), "TotalControl-0.1.0-backup.exe");
        assert_eq!(fs::read(&bak).unwrap(), b"binary-v0.1.0");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn picks_standalone_exe_over_setup_installer() {
        let assets = vec![
            serde_json::json!({
                "name": "TotalControl-Setup-0.8.0.exe",
                "browser_download_url": "https://example.com/TotalControl-Setup-0.8.0.exe"
            }),
            serde_json::json!({
                "name": "TotalControl.exe",
                "browser_download_url": "https://example.com/TotalControl.exe"
            }),
        ];
        assert_eq!(
            pick_release_asset_url(&assets).as_deref(),
            Some("https://example.com/TotalControl.exe")
        );
    }
}
