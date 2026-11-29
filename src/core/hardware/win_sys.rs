use crate::core::hardware::{ServiceConflicts, SystemIdentity};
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
fn read_reg_string(subkey: &str, value_name: &str) -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{
        HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
    };

    let sub_w: Vec<u16> = OsStr::new(subkey).encode_wide().chain(Some(0)).collect();
    let val_w: Vec<u16> = OsStr::new(value_name).encode_wide().chain(Some(0)).collect();
    let mut size: u32 = 0;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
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
            HKEY_LOCAL_MACHINE,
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
    }
    id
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
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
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
}
