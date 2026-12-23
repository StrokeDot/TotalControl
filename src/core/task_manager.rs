//! The Task Manager window: a separate process (`TotalControl.exe --tasks`), so nothing that happens
//! in it can touch fan control. The tray icon opens it or brings the open one to the front.

pub const TITLE: &str = "Task Manager · Total Control";
/// Names of the network feeds; the window and the Apps page may be open at the same time.
pub const NET_WINDOW: &str = "TotalControl-Network-Window";
pub const NET_PAGE: &str = "TotalControl-Network-Page";

/// Three rising bars on a dark tile, for the tray and the window (RGBA).
pub fn icon_rgba(size: usize) -> Vec<u8> {
    const SUB: usize = 4;
    // left, right, top, color
    let bars = [(0.20, 0.36, 0.52, [34, 211, 238]), (0.42, 0.58, 0.34, [168, 85, 247]), (0.64, 0.80, 0.18, [236, 72, 153])];
    let color_at = |x: f32, y: f32| -> Option<[u8; 3]> {
        let r = 0.2;
        let (dx, dy) = ((r - x).max(x - (1.0 - r)).max(0.0), (r - y).max(y - (1.0 - r)).max(0.0));
        if dx * dx + dy * dy > r * r {
            return None;
        }
        let bar = bars.iter().find(|(x0, x1, top, _)| x >= *x0 && x < *x1 && y >= *top && y < 0.82);
        Some(bar.map_or([24, 28, 52], |b| b.3))
    };
    let mut out = Vec::with_capacity(size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let (mut sum, mut hit) = ([0u32; 3], 0u32);
            for i in 0..SUB * SUB {
                let at = |p: usize, s: usize| (p as f32 + (s as f32 + 0.5) / SUB as f32) / size as f32;
                if let Some(c) = color_at(at(px, i % SUB), at(py, i / SUB)) {
                    (0..3).for_each(|k| sum[k] += c[k] as u32);
                    hit += 1;
                }
            }
            out.extend(sum.map(|v| v.checked_div(hit).unwrap_or(0) as u8));
            out.push((hit * 255 / (SUB * SUB) as u32) as u8);
        }
    }
    out
}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Brings an open Task Manager window to the front.
#[cfg(windows)]
fn focus_existing() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindowAsync,
    };
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), wide(TITLE).as_ptr());
        if hwnd.is_null() {
            return false;
        }
        if IsIconic(hwnd) != 0 {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
    true
}

/// Opens the window, or shows the one that is already open.
#[cfg(windows)]
pub fn open() {
    if focus_existing() {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg("--tasks").spawn());
    let mut window = match started {
        Ok(window) => window,
        Err(e) => return crate::core::logger::error("tasks", format!("Could not open the Task Manager window: {e}")),
    };
    // End task on the window ends Total Control too, instead of leaving it by the clock
    std::thread::spawn(move || {
        if window.wait().is_ok_and(|end| was_ended(end.code())) {
            crate::core::logger::info("tasks", "The Task Manager window was ended -> ending Total Control");
            crate::core::tray::end_total_control();
        }
    });
}

/// How the window's process says that it could not open.
pub const COULD_NOT_OPEN: u8 = 2;

/// True when another program ended the window's process. Not after a normal close, a window that
/// could not open, or a crash (Rust's 101, or one of Windows' own error numbers).
fn was_ended(code: Option<i32>) -> bool {
    code.is_some_and(|c| c > 0 && c != COULD_NOT_OPEN as i32 && c != 101)
}

/// True when this process may show the window. The lock is held until the process ends.
#[cfg(windows)]
pub fn claim_window() -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    unsafe {
        CreateMutexW(std::ptr::null(), 0, wide("Local\\TotalControl_TaskManager_v1").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            focus_existing();
            return false;
        }
        // Its own taskbar button instead of sharing Total Control's
        SetCurrentProcessExplicitAppUserModelID(wide("StrokeDot.TotalControl.TaskManager").as_ptr());
    }
    true
}

fn same_exe_path(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        s.trim()
            .strip_prefix(r"\\?\")
            .unwrap_or(s.trim())
            .replace('/', "\\")
            .to_lowercase()
    };
    let na = norm(a);
    !na.is_empty() && na == norm(b)
}

/// Closes an open Task Manager window when Total Control exits (politely first,
/// then TerminateProcess only if it does not close within 2 seconds and is our own executable).
#[cfg(windows)]
pub fn close_existing() {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId, PostMessageW, SC_CLOSE, WM_SYSCOMMAND};

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    let Ok(self_exe) = std::env::current_exe() else { return };
    let self_exe = self_exe.to_string_lossy();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), wide(TITLE).as_ptr());
        if hwnd.is_null() {
            return;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return;
        }
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid);
        if proc_h.is_null() {
            return;
        }
        let proc_h = Handle(proc_h);
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        if QueryFullProcessImageNameW(proc_h.0, 0, buf.as_mut_ptr(), &mut len) == 0 || len == 0 {
            return;
        }
        let target_exe = String::from_utf16_lossy(&buf[..len as usize]);
        if !same_exe_path(&target_exe, &self_exe) {
            return;
        }
        // As if [X] was clicked: a bare WM_CLOSE would count as an End task
        let _ = PostMessageW(hwnd, WM_SYSCOMMAND, SC_CLOSE as usize, 0);
        if WaitForSingleObject(proc_h.0, 2000) != WAIT_OBJECT_0 {
            let _ = TerminateProcess(proc_h.0, 0);
            crate::core::usage::stop_network(NET_WINDOW);
            crate::core::logger::warn("tasks", "Task Manager window did not close in time -> ended it");
        } else {
            crate::core::logger::info("tasks", "Closed Task Manager window with Total Control");
        }
    }
}

#[cfg(not(windows))]
pub fn open() {}
#[cfg(not(windows))]
pub fn claim_window() -> bool { true }
#[cfg(not(windows))]
pub fn close_existing() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_exe_path_matches_case_and_prefix_differences() {
        assert!(same_exe_path(
            r"\\?\C:\Program Files\Total Control\TotalControl.exe",
            r"c:/program files/total control/totalcontrol.exe",
        ));
        assert!(!same_exe_path(
            r"C:\Program Files\Total Control\TotalControl.exe",
            r"C:\Windows\System32\Taskmgr.exe",
        ));
        assert!(!same_exe_path("", ""));
    }

    /// End task in Windows' Task Manager on a stand-in for the window, against every other ending.
    #[test]
    fn only_being_ended_counts_as_end_task() {
        #[cfg(windows)]
        {
            let mut window = std::process::Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
            window.kill().unwrap();
            assert!(was_ended(window.wait().unwrap().code()));
        }
        for other in [Some(0), Some(COULD_NOT_OPEN as i32), Some(101), Some(0xC0000005u32 as i32), None] {
            assert!(!was_ended(other), "{other:?}");
        }
    }

    #[test]
    fn icon_has_clear_corners_and_solid_bars() {
        let px = icon_rgba(32);
        assert_eq!(px.len(), 32 * 32 * 4);
        assert_eq!(px[3], 0);
        let mid_bar = (24 * 32 + 16) * 4;
        assert_eq!(&px[mid_bar..mid_bar + 4], &[168, 85, 247, 255]);
    }
}
