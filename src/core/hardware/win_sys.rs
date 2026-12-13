use crate::core::hardware::{ChassisKind, DetectedRamStick, ServiceConflicts, SystemIdentity};
use std::time::Instant;

#[derive(Debug, Clone, Default)]
pub struct WinSysSample {
    pub cpu_usage_pct: f32,
    pub ram_usage_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub net_down_mbs: f32,
    pub net_up_mbs: f32,
}

pub struct WindowsSystemSampler {
    prev_idle: u64,
    prev_total: u64,
    prev_rx: u64,
    prev_tx: u64,
    prev_net_time: Option<Instant>,
}

impl WindowsSystemSampler {
    pub fn new() -> Self {
        Self {
            prev_idle: 0,
            prev_total: 0,
            prev_rx: 0,
            prev_tx: 0,
            prev_net_time: None,
        }
    }

    pub fn sample(&mut self) -> WinSysSample {
        let mut out = WinSysSample::default();
        #[cfg(windows)]
        {
            out.cpu_usage_pct = self.read_cpu_pct();
            let (pct, used, total) = read_ram_gb();
            out.ram_usage_pct = pct;
            out.ram_used_gb = used;
            out.ram_total_gb = total;
            let (down, up) = self.read_network_mbs();
            out.net_down_mbs = down;
            out.net_up_mbs = up;
        }
        out
    }

    #[cfg(windows)]
    fn read_cpu_pct(&mut self) -> f32 {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::GetSystemTimes;

        let mut idle = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let mut kernel = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let mut user = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };

        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        if ok == 0 {
            return 0.0;
        }
        let idle_v = ((idle.dwHighDateTime as u64) << 32) | idle.dwLowDateTime as u64;
        let kernel_v = ((kernel.dwHighDateTime as u64) << 32) | kernel.dwLowDateTime as u64;
        let user_v = ((user.dwHighDateTime as u64) << 32) | user.dwLowDateTime as u64;
        let total = kernel_v.saturating_add(user_v);

        let pct = if self.prev_total > 0 && total > self.prev_total && idle_v >= self.prev_idle {
            let dt_total = (total - self.prev_total) as f64;
            let dt_idle = (idle_v - self.prev_idle) as f64;
            (100.0 * (1.0 - dt_idle / dt_total)).clamp(0.0, 100.0) as f32
        } else {
            0.0
        };
        self.prev_idle = idle_v;
        self.prev_total = total;
        (pct * 10.0).round() / 10.0
    }

    #[cfg(windows)]
    fn read_network_mbs(&mut self) -> (f32, f32) {
        use windows_sys::Win32::NetworkManagement::IpHelper::{
            FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
        };

        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let status = unsafe { GetIfTable2(&mut table_ptr) };
        if status != 0 || table_ptr.is_null() {
            return (0.0, 0.0);
        }

        let mut rx: u64 = 0;
        let mut tx: u64 = 0;
        unsafe {
            let count = (*table_ptr).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table_ptr).Table.as_ptr(), count);
            for row in rows {
                // IF_TYPE_ETHERNET_CSMACD (6) or IF_TYPE_IEEE80211 (71), OperStatus Up (1)
                if row.OperStatus == 1
                    && (row.Type == 6 || row.Type == 71)
                    && row.InterfaceAndOperStatusFlags._bitfield & 0x01 != 0
                {
                    let r: &MIB_IF_ROW2 = row;
                    rx = rx.saturating_add(r.InOctets);
                    tx = tx.saturating_add(r.OutOctets);
                }
            }
            FreeMibTable(table_ptr as *const _);
        }

        let now = Instant::now();
        let (down, up) = if let Some(prev) = self.prev_net_time {
            let dt = now.duration_since(prev).as_secs_f64();
            if dt > 0.25 && self.prev_rx > 0 && rx >= self.prev_rx && tx >= self.prev_tx {
                let d = ((rx - self.prev_rx) as f64 / dt / 1_048_576.0) as f32;
                let u = ((tx - self.prev_tx) as f64 / dt / 1_048_576.0) as f32;
                ((d * 100.0).round() / 100.0, (u * 100.0).round() / 100.0)
            } else {
                (0.0, 0.0)
            }
        } else {
            (0.0, 0.0)
        };

        self.prev_rx = rx;
        self.prev_tx = tx;
        self.prev_net_time = Some(now);
        (down, up)
    }
}

#[cfg(windows)]
fn read_ram_gb() -> (f32, f32, f32) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut st: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    st.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut st) } == 0 || st.ullTotalPhys == 0 {
        return (0.0, 0.0, 0.0);
    }
    let total = st.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
    let used = (st.ullTotalPhys.saturating_sub(st.ullAvailPhys)) as f64 / (1024.0 * 1024.0 * 1024.0);
    let pct = (100.0 * used / total).clamp(0.0, 100.0);
    (
        (pct * 10.0).round() as f32 / 10.0,
        (used * 100.0).round() as f32 / 100.0,
        (total * 100.0).round() as f32 / 100.0,
    )
}

#[cfg(windows)]
pub fn read_reg_string(subkey: &str, value_name: &str) -> Option<String> {
    read_reg_string_in(windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE, subkey, value_name)
}

#[cfg(windows)]
pub fn read_reg_string_in(root: windows_sys::Win32::System::Registry::HKEY, subkey: &str, value_name: &str) -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    let sub_w: Vec<u16> = OsStr::new(subkey).encode_wide().chain(Some(0)).collect();
    let val_w: Vec<u16> = OsStr::new(value_name).encode_wide().chain(Some(0)).collect();
    let mut size: u32 = 0;
    let status = unsafe {
        RegGetValueW(
            root,
            sub_w.as_ptr(),
            val_w.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if status != 0 || size < 2 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize / 2) + 1];
    let status = unsafe {
        RegGetValueW(
            root,
            sub_w.as_ptr(),
            val_w.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut _,
            &mut size,
        )
    };
    if status != 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]).trim().to_string())
}

pub fn read_system_identity() -> SystemIdentity {
    let mut id = SystemIdentity::default();
    if let Ok(name) = std::env::var("COMPUTERNAME") {
        if !name.is_empty() {
            id.computer_name = name;
        }
    }
    #[cfg(windows)]
    {
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "SystemManufacturer") {
            if !v.is_empty() {
                id.system_vendor = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "SystemProductName") {
            if !v.is_empty() {
                id.system_model = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardManufacturer") {
            if !v.is_empty() {
                id.motherboard_vendor = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardProduct") {
            if !v.is_empty() {
                id.motherboard_model = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardVersion") {
            if !v.is_empty() {
                id.motherboard_rev = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BIOSVersion") {
            if !v.is_empty() {
                id.bios_version = v;
            }
        }
        if let Some(v) = read_reg_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BIOSReleaseDate") {
            if !v.is_empty() {
                id.bios_date = v;
            }
        }
        if let Some(v) = read_reg_string(
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
        ) {
            if !v.is_empty() {
                id.cpu_name = v;
            }
        }
        if let Some(v) = detect_primary_gpu_name() {
            id.gpu_name = v;
        }
        id.os_version = detect_windows_version_label();
        let (chassis, sticks) = detect_smbios_hardware();
        id.chassis = chassis;
        id.ram_sticks = sticks;
    }
    id
}

#[cfg(windows)]
fn detect_windows_version_label() -> String {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build: u32 = read_reg_string(key, "CurrentBuildNumber")
        .or_else(|| read_reg_string(key, "CurrentBuild"))
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let major_name = if build >= 22000 {
        "Windows 11"
    } else if build > 0 {
        "Windows 10"
    } else {
        "Windows"
    };
    let display_ver = read_reg_string(key, "DisplayVersion")
        .filter(|s| !s.trim().is_empty())
        .or_else(|| read_reg_string(key, "ReleaseId").filter(|s| !s.trim().is_empty()));
    match display_ver {
        Some(ver) => format!("{major_name} {}", ver.trim()),
        None => major_name.to_string(),
    }
}

/// Cleans SMBIOS device locator strings such as `"Controller0-DIMMA2"` -> `"DIMMA2"`.
fn clean_slot_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(idx) = trimmed.rfind('-') {
        let tail = trimmed[idx + 1..].trim();
        if !tail.is_empty() {
            return tail.to_string();
        }
    }
    if trimmed.is_empty() {
        "DIMM".to_string()
    } else {
        trimmed.to_string()
    }
}

fn smbios_memory_type_name(code: u8) -> &'static str {
    match code {
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x22 => "DDR5",
        0x1E => "LPDDR4",
        0x23 => "LPDDR5",
        _ => "DDR",
    }
}

fn read_smbios_string(strings_block: &[u8], idx: u8) -> String {
    if idx == 0 {
        return String::new();
    }
    let mut cur = 1u8;
    let mut start = 0usize;
    while start < strings_block.len() {
        let rel_end = strings_block[start..]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(strings_block.len() - start);
        let slice = &strings_block[start..start + rel_end];
        if cur == idx {
            return String::from_utf8_lossy(slice).trim().to_string();
        }
        start += rel_end + 1;
        if start < strings_block.len() && strings_block[start] == 0 {
            break;
        }
        cur = cur.saturating_add(1);
    }
    String::new()
}

/// Parses SMBIOS Type 17 (Memory Device) entries directly from the raw `RSMB` table
/// returned by Windows `GetSystemFirmwareTable`, returning ONLY physically populated RAM sticks.
pub fn parse_smbios_ram_sticks(raw_rsmb: &[u8]) -> Vec<DetectedRamStick> {
    if raw_rsmb.len() < 8 {
        return Vec::new();
    }
    let table_len = u32::from_le_bytes([raw_rsmb[4], raw_rsmb[5], raw_rsmb[6], raw_rsmb[7]]) as usize;
    let table_end = (8 + table_len).min(raw_rsmb.len());
    let mut pos = 8usize;
    let mut sticks = Vec::new();

    while pos + 4 <= table_end {
        let stype = raw_rsmb[pos];
        let slen = raw_rsmb[pos + 1] as usize;
        if slen < 4 || pos + slen > table_end {
            break;
        }
        let formatted = &raw_rsmb[pos..pos + slen];
        let str_start = pos + slen;

        // Advance past the null-terminated string area (terminated by \0\0)
        let mut next_pos = str_start;
        while next_pos + 1 < table_end {
            if raw_rsmb[next_pos] == 0 && raw_rsmb[next_pos + 1] == 0 {
                next_pos += 2;
                break;
            }
            next_pos += 1;
        }
        let strings_block = if next_pos <= table_end {
            &raw_rsmb[str_start..next_pos]
        } else {
            &raw_rsmb[str_start..table_end]
        };

        // Type 17 = Memory Device
        if stype == 17 && slen >= 0x15 {
            let size_raw = u16::from_le_bytes([formatted[0x0C], formatted[0x0D]]);
            let size_mb: u32 = if size_raw == 0 || size_raw == 0xFFFF {
                0
            } else if size_raw == 0x7FFF && slen >= 0x20 {
                u32::from_le_bytes([
                    formatted[0x1C],
                    formatted[0x1D],
                    formatted[0x1E],
                    formatted[0x1F],
                ]) & 0x7FFF_FFFF
            } else if (size_raw & 0x8000) == 0 {
                size_raw as u32
            } else {
                ((size_raw & 0x7FFF) as u32) / 1024
            };

            if size_mb > 0 {
                let raw_locator = read_smbios_string(strings_block, formatted[0x10]);
                let mem_type = smbios_memory_type_name(formatted[0x12]).to_string();
                let speed = if slen >= 0x17 {
                    u16::from_le_bytes([formatted[0x15], formatted[0x16]]) as u32
                } else {
                    0
                };
                let configured_speed = if slen >= 0x22 {
                    u16::from_le_bytes([formatted[0x20], formatted[0x21]]) as u32
                } else {
                    0
                };
                let manufacturer = if slen > 0x17 {
                    read_smbios_string(strings_block, formatted[0x17])
                } else {
                    String::new()
                };
                let part_number = if slen > 0x1A {
                    read_smbios_string(strings_block, formatted[0x1A])
                } else {
                    String::new()
                };
                let speed_mts = if configured_speed > 0 && configured_speed != 0xFFFF {
                    configured_speed
                } else if speed != 0xFFFF {
                    speed
                } else {
                    0
                };
                let is_sodimm = formatted[0x0E] == 0x0D;
                sticks.push(DetectedRamStick {
                    slot_name: clean_slot_name(&raw_locator),
                    raw_locator,
                    manufacturer,
                    part_number,
                    memory_type: mem_type,
                    capacity_gb: ((size_mb as f32) / 1024.0).round().max(1.0) as u32,
                    speed_mts,
                    is_sodimm,
                });
            }
        }

        if stype == 127 || next_pos <= pos {
            break;
        }
        pos = next_pos;
    }

    sticks
}

/// Parses SMBIOS Type 3 (System Enclosure / Chassis) to classify Desktop Tower vs Laptop.
pub fn parse_smbios_chassis(raw_rsmb: &[u8]) -> Option<ChassisKind> {
    if raw_rsmb.len() < 8 {
        return None;
    }
    let table_len = u32::from_le_bytes([raw_rsmb[4], raw_rsmb[5], raw_rsmb[6], raw_rsmb[7]]) as usize;
    let table_end = (8 + table_len).min(raw_rsmb.len());
    let mut pos = 8usize;

    while pos + 4 <= table_end {
        let stype = raw_rsmb[pos];
        let slen = raw_rsmb[pos + 1] as usize;
        if slen < 4 || pos + slen > table_end {
            break;
        }
        let formatted = &raw_rsmb[pos..pos + slen];
        let str_start = pos + slen;
        let mut next_pos = str_start;
        while next_pos + 1 < table_end {
            if raw_rsmb[next_pos] == 0 && raw_rsmb[next_pos + 1] == 0 {
                next_pos += 2;
                break;
            }
            next_pos += 1;
        }

        // Type 3 = System Enclosure; byte 0x05 bits 6..0 = Chassis Type
        if stype == 3 && slen >= 6 {
            let code = formatted[0x05] & 0x7F;
            return match code {
                // Portable (8), Laptop (9), Notebook (10), Hand Held (11), Sub Notebook (14),
                // Tablet (30), Convertible (31), Detachable (32)
                8 | 9 | 10 | 11 | 14 | 30 | 31 | 32 => Some(ChassisKind::Laptop),
                // Desktop (3), Low Profile (4), Mini Tower (6), Tower (7), All-in-One (13), Mini PC (35)
                3 | 4 | 6 | 7 | 13 | 15 | 24 | 35 => Some(ChassisKind::DesktopTower),
                _ => None,
            };
        }

        if stype == 127 || next_pos <= pos {
            break;
        }
        pos = next_pos;
    }
    None
}

#[cfg(windows)]
fn detect_primary_gpu_name() -> Option<String> {
    // Prefer discrete NVIDIA/AMD GPU if multiple adapters exist (e.g. Optimus laptop with Intel + RTX).
    let mut best: Option<String> = None;
    for idx in 0..4 {
        let key = format!(
            r"SYSTEM\CurrentControlSet\Control\Class\{{4d36e968-e325-11ce-bfc1-08002be10318}}\{idx:04}"
        );
        if let Some(desc) = read_reg_string(&key, "DriverDesc") {
            if desc.is_empty() || desc.to_ascii_uppercase().contains("BASIC DISPLAY") {
                continue;
            }
            let up = desc.to_ascii_uppercase();
            if up.contains("NVIDIA") || up.contains("RADEON RX") {
                return Some(desc);
            }
            if best.is_none() {
                best = Some(desc);
            }
        }
    }
    best
}

/// Reads both chassis form factor (SMBIOS Type 3) and installed RAM modules (SMBIOS Type 17)
/// in a single pure-Win32 `GetSystemFirmwareTable(RSMB)` call.
pub fn detect_smbios_hardware() -> (ChassisKind, Vec<DetectedRamStick>) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;
        const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
        let needed = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
        if needed < 8 || needed > 4 * 1024 * 1024 {
            return (ChassisKind::DesktopTower, Vec::new());
        }
        let mut buf = vec![0u8; needed as usize];
        let written = unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr(), needed) };
        if written < 8 {
            return (ChassisKind::DesktopTower, Vec::new());
        }
        let slice = &buf[..written as usize];
        let sticks = parse_smbios_ram_sticks(slice);
        let chassis = parse_smbios_chassis(slice).unwrap_or_else(|| {
            if sticks.iter().any(|s| s.is_sodimm) {
                ChassisKind::Laptop
            } else {
                ChassisKind::DesktopTower
            }
        });
        (chassis, sticks)
    }
    #[cfg(not(windows))]
    {
        (ChassisKind::DesktopTower, Vec::new())
    }
}

/// Reads physically installed RAM modules directly from the motherboard's SMBIOS table
/// (pure Win32 `GetSystemFirmwareTable(RSMB)`, instant, no admin or subprocess needed).
#[allow(dead_code)]
pub fn detect_installed_ram_sticks() -> Vec<DetectedRamStick> {
    detect_smbios_hardware().1
}

#[cfg(windows)]
fn is_service_running(name: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_MANAGER_CONNECT,
        SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STATUS,
    };

    let scm = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT) };
    if scm.is_null() {
        return false;
    }
    let name_w: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
    let svc = unsafe { OpenServiceW(scm, name_w.as_ptr(), SERVICE_QUERY_STATUS) };
    let running = if !svc.is_null() {
        let mut st: SERVICE_STATUS = unsafe { std::mem::zeroed() };
        let ok = unsafe { QueryServiceStatus(svc, &mut st) };
        unsafe { CloseServiceHandle(svc) };
        ok != 0 && st.dwCurrentState == SERVICE_RUNNING
    } else {
        false
    };
    unsafe { CloseServiceHandle(scm) };
    running
}

pub fn check_service_conflicts() -> ServiceConflicts {
    #[cfg(windows)]
    {
        ServiceConflicts {
            fancontrol_running: is_service_running("FanControl.Service"),
            mystic_light_running: is_service_running("Mystic_Light_Service"),
            lightkeeper_running: is_service_running("LightKeeperService"),
            msi_center_running: is_service_running("MSI_Center_Service"),
        }
    }
    #[cfg(not(windows))]
    {
        ServiceConflicts::default()
    }
}

/// Returns `true` if Total Control is running with Administrator elevation (required by PawnIO).
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        use windows_sys::Win32::Security::{
            GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        let mut token: HANDLE = std::ptr::null_mut();
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
            return false;
        }
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len = 0u32;
        let ok = unsafe {
            GetTokenInformation(
                token,
                TokenElevation,
                &mut elev as *mut _ as *mut _,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
        };
        unsafe { CloseHandle(token) };
        ok != 0 && elev.TokenIsElevated != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Launches an elevated copy of the current executable via Windows UAC (`runas`).
pub fn relaunch_as_admin() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::{SHELLEXECUTEINFOW, ShellExecuteExW};

        let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
        let verb: Vec<u16> = "runas\0".encode_utf16().collect();
        let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
        let params: Vec<u16> = "--relaunch\0".encode_utf16().collect();
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = 1; // SW_SHOWNORMAL
        let ok = unsafe { ShellExecuteExW(&mut info) };
        if ok != 0 {
            Ok(())
        } else {
            Err("Administrator relaunch was cancelled or blocked.".into())
        }
    }
    #[cfg(not(windows))]
    {
        Err("Elevation only supported on Windows".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_system_identity_and_ram_without_panic() {
        let id = read_system_identity();
        assert!(!id.computer_name.is_empty());
        assert!(!id.motherboard_model.is_empty());

        let mut sampler = WindowsSystemSampler::new();
        let s = sampler.sample();
        assert!(s.ram_total_gb > 0.0);
        assert!(s.ram_usage_pct >= 0.0 && s.ram_usage_pct <= 100.0);
    }

    #[test]
    fn parses_smbios_type17_and_skips_empty_slots() {
        // Synthetic RSMB table: 1 empty slot (size=0) + 1 populated 32 GB DDR5 stick (0x7FFF + ExtSize=32768)
        let mut raw = vec![0u8; 8];
        let mut table = Vec::new();

        // Empty slot Type 17 (length 0x22)
        let mut empty = vec![0u8; 0x22];
        empty[0] = 17;
        empty[1] = 0x22;
        empty[0x0C] = 0;
        empty[0x0D] = 0;
        table.extend_from_slice(&empty);
        table.extend_from_slice(&[0, 0]);

        // Populated 32 GB DDR5 slot
        let mut dimm = vec![0u8; 0x22];
        dimm[0] = 17;
        dimm[1] = 0x22;
        dimm[0x0C..0x0E].copy_from_slice(&0x7FFFu16.to_le_bytes());
        dimm[0x10] = 1; // locator
        dimm[0x12] = 0x22; // DDR5
        dimm[0x15..0x17].copy_from_slice(&4800u16.to_le_bytes());
        dimm[0x17] = 2; // manufacturer
        dimm[0x1A] = 3; // part number
        dimm[0x1C..0x20].copy_from_slice(&32768u32.to_le_bytes());
        dimm[0x20..0x22].copy_from_slice(&4800u16.to_le_bytes());
        table.extend_from_slice(&dimm);
        table.extend_from_slice(b"Controller0-DIMMA2\0Team Group Inc\0UD5-6000\0\0");

        let len = table.len() as u32;
        raw[4..8].copy_from_slice(&len.to_le_bytes());
        raw.extend_from_slice(&table);

        let sticks = parse_smbios_ram_sticks(&raw);
        assert_eq!(sticks.len(), 1);
        assert_eq!(sticks[0].slot_name, "DIMMA2");
        assert_eq!(sticks[0].manufacturer, "Team Group Inc");
        assert_eq!(sticks[0].part_number, "UD5-6000");
        assert_eq!(sticks[0].memory_type, "DDR5");
        assert_eq!(sticks[0].capacity_gb, 32);
        assert_eq!(sticks[0].speed_mts, 4800);

        // Also check live PC SMBIOS table returns populated sticks cleanly
        let live = detect_installed_ram_sticks();
        assert!(!live.is_empty(), "live PC must report at least 1 installed RAM stick");
    }

    #[test]
    fn detects_laptop_chassis_sodimm_and_acer_vendor_cleanly() {
        use crate::core::hardware::{CpuVendor, GpuVendor, RamFormFactor};

        // Synthetic RSMB with Type 3 Notebook (code 10) + Type 17 SO-DIMM (form factor 0x0D)
        let mut raw = vec![0u8; 8];
        let mut table = Vec::new();

        // Type 3: Notebook (0x0A)
        let mut t3 = vec![0u8; 0x09];
        t3[0] = 3;
        t3[1] = 0x09;
        t3[5] = 10; // Notebook
        table.extend_from_slice(&t3);
        table.extend_from_slice(&[0, 0]);

        // Type 17: 16 GB DDR5 SO-DIMM (form factor 0x0D at offset 0x0E)
        let mut t17 = vec![0u8; 0x22];
        t17[0] = 17;
        t17[1] = 0x22;
        t17[0x0C..0x0E].copy_from_slice(&16384u16.to_le_bytes());
        t17[0x0E] = 0x0D; // SODIMM
        t17[0x10] = 1;
        t17[0x12] = 0x22; // DDR5
        t17[0x20..0x22].copy_from_slice(&5600u16.to_le_bytes());
        table.extend_from_slice(&t17);
        table.extend_from_slice(b"DIMM0\0\0");

        let len = table.len() as u32;
        raw[4..8].copy_from_slice(&len.to_le_bytes());
        raw.extend_from_slice(&table);

        assert_eq!(parse_smbios_chassis(&raw), Some(ChassisKind::Laptop));
        let sticks = parse_smbios_ram_sticks(&raw);
        assert_eq!(sticks.len(), 1);
        assert!(sticks[0].is_sodimm);

        let acer = SystemIdentity {
            computer_name: "WIFE-LAPTOP".into(),
            os_version: "Windows 11 24H2".into(),
            chassis: ChassisKind::Laptop,
            system_vendor: "Acer".into(),
            system_model: "Nitro AN515-58".into(),
            motherboard_vendor: "ADL".into(),
            motherboard_model: "Jimny_ADH".into(),
            motherboard_rev: "V2.10".into(),
            bios_version: "V2.10".into(),
            bios_date: "03/15/2025".into(),
            cpu_name: "12th Gen Intel(R) Core(TM) i7-12700H".into(),
            gpu_name: "NVIDIA GeForce RTX 3060 Laptop GPU".into(),
            ram_sticks: sticks,
        };
        assert_eq!(acer.cpu_vendor(), CpuVendor::Intel);
        assert_eq!(acer.gpu_vendor_from(None), GpuVendor::Nvidia);
        assert_eq!(acer.ram_form_factor(), RamFormFactor::SoDimm);
        assert_eq!(acer.vendor_brand(), "Acer");
        assert_eq!(acer.support_page_info().0, "Acer Support Page");
        assert!(acer.short_board_label().contains("Nitro"));
        assert!(acer.short_cpu_label().contains("i7-12700H"));
    }
}
