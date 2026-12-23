//! Native Windows System Tray icon (`Shell_NotifyIconW`) + Single-Instance Guard.
//!
//! Designed with zero-deadlock Win32 message handling:
//! - Never holds any `Mutex` across Win32 calls (`TrackPopupMenu`, `ShowWindow`, `SetForegroundWindow`).
//! - Clicking `[X]` hides Total Control to the System Tray while keeping fan control, RGB, and Phone Monitor alive.
//! - Left-click or double-click restores & focuses the main window directly via Win32 + egui viewport commands.
//! - Right-click opens a responsive context menu (Open, quick Cooling presets, Quit Total Control).
//! - Clicking Quit sets an atomic `allow_exit` flag and posts `WM_CLOSE` directly to the main window so exit always works.
//! - Launching a second instance wakes the already-running tray instance instead of opening a duplicate.

use crate::core::engine::CoolingMode;
use crate::core::logger;
use crate::core::rgb::SleepRgbController;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

const SHOW_DEBOUNCE_MS: u64 = 350;

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Prevents rapid double-click bursts (`WM_LBUTTONUP` + `WM_LBUTTONDBLCLK`) from firing
/// overlapping window-restore transitions.
pub(crate) fn should_debounce_show(last_ms: u64, now_ms: u64) -> bool {
    last_ms > 0 && now_ms.saturating_sub(last_ms) < SHOW_DEBOUNCE_MS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    ShowWindow,
    SetCoolingMode(CoolingMode),
    /// true = Cool, false = Full speed.
    SetCpuCool(bool),
    SetCpuFullInGames(bool),
    SystemResumed,
    QuitApp,
}

/// Delivers cooling-mode and wake-from-sleep events straight to the background hardware worker.
/// The UI thread does not run while the window is hidden in the tray, so these must not wait for it.
pub type HwNotify = Arc<dyn Fn(TrayCommand) + Send + Sync>;

#[cfg(windows)]
const TRAY_CLASS_NAME: &str = "TotalControlTrayWindowClass_v2";
#[cfg(windows)]
const MUTEX_NAME: &str = "Local\\TotalControl_SingleInstance_v1";

#[cfg(windows)]
const WM_TRAY_ICON: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 1;
#[cfg(windows)]
const WM_SHOW_EXISTING: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 2;
#[cfg(windows)]
/// Sent by the Task Manager window: quit the way the tray menu does.
const WM_QUIT_EXISTING: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 4;
#[cfg(windows)]
const WM_UPDATE_TOOLTIP: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 3;

#[cfg(windows)]
const CMD_OPEN: u32 = 1001;
#[cfg(windows)]
const CMD_TASKS: u32 = 1002;
/// The two icons next to the clock.
#[cfg(windows)]
const ICON_MAIN: u32 = 1;
#[cfg(windows)]
const ICON_TASKS: u32 = 2;
#[cfg(windows)]
const CMD_MODE_QUIET: u32 = 1010;
#[cfg(windows)]
const CMD_MODE_STEADY_SILENT: u32 = 1011;
#[cfg(windows)]
const CMD_MODE_STEADY_BALANCED: u32 = 1012;
#[cfg(windows)]
const CMD_MODE_BALANCED: u32 = 1013;
#[cfg(windows)]
const CMD_MODE_PERFORMANCE: u32 = 1014;
#[cfg(windows)]
const CMD_CPU_COOL: u32 = 1020;
#[cfg(windows)]
const CMD_CPU_FULL: u32 = 1021;
#[cfg(windows)]
const CMD_CPU_GAMES: u32 = 1022;
#[cfg(windows)]
const CMD_QUIT: u32 = 1099;

fn mode_to_u8(mode: CoolingMode) -> u8 {
    match mode {
        CoolingMode::Quiet => 0,
        CoolingMode::SteadySilent => 1,
        CoolingMode::SteadyBalanced => 2,
        CoolingMode::SteadyCool => 3,
        CoolingMode::Balanced => 4,
        CoolingMode::Performance => 5,
        CoolingMode::Custom => 6,
    }
}

fn u8_to_mode(v: u8) -> CoolingMode {
    match v {
        0 => CoolingMode::Quiet,
        1 => CoolingMode::SteadySilent,
        2 => CoolingMode::SteadyBalanced,
        3 => CoolingMode::SteadyCool,
        4 => CoolingMode::Balanced,
        5 => CoolingMode::Performance,
        _ => CoolingMode::Custom,
    }
}

/// Holds the single-instance mutex for the lifetime of the process.
pub struct SingleInstanceGuard {
    #[cfg(windows)]
    handle: windows_sys::Win32::Foundation::HANDLE,
}

impl SingleInstanceGuard {
    /// Tries to acquire the single-instance lock.
    /// When `wait_for_relaunch` is true (`--relaunch`), waits briefly for the previous process
    /// to exit and release the mutex instead of treating it as a duplicate launch.
    pub fn acquire_or_wake_existing(wait_for_relaunch: bool) -> Option<Self> {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
            use windows_sys::Win32::System::Threading::CreateMutexW;
            use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

            let name_w = to_wide(MUTEX_NAME);
            let max_attempts = if wait_for_relaunch { 60 } else { 1 };
            for attempt in 0..max_attempts {
                let handle = CreateMutexW(std::ptr::null(), 1, name_w.as_ptr());
                if handle.is_null() {
                    return Some(Self { handle });
                }
                if GetLastError() != ERROR_ALREADY_EXISTS {
                    return Some(Self { handle });
                }
                CloseHandle(handle);
                if wait_for_relaunch && attempt + 1 < max_attempts {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    continue;
                }
                let class_w = to_wide(TRAY_CLASS_NAME);
                let existing = FindWindowW(class_w.as_ptr(), std::ptr::null());
                if !existing.is_null() {
                    PostMessageW(existing, WM_SHOW_EXISTING, 0, 0);
                }
                return None;
            }
            None
        }
        #[cfg(not(windows))]
        {
            let _ = wait_for_relaunch;
            Some(Self {})
        }
    }
}

/// True while a Total Control is open (or in the tray).
#[cfg(windows)]
pub fn is_running() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenMutexW, PROCESS_SYNCHRONIZE};
    unsafe {
        let handle = OpenMutexW(PROCESS_SYNCHRONIZE, 0, to_wide(MUTEX_NAME).as_ptr());
        if handle.is_null() {
            return false;
        }
        CloseHandle(handle);
        true
    }
}

/// Another program asked the main window to close (End task), instead of the owner clicking [X].
static CLOSE_FROM_OUTSIDE: AtomicBool = AtomicBool::new(false);

/// Sees every message posted to the main window. Clicking [X], Alt+F4 and the taskbar's Close reach
/// the window as a system command; a bare WM_CLOSE is only ever posted by another program.
#[cfg(windows)]
pub fn watch_posted_message(msg: *const core::ffi::c_void) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, WM_CLOSE};
    if unsafe { (*msg.cast::<MSG>()).message } == WM_CLOSE {
        CLOSE_FROM_OUTSIDE.store(true, Ordering::SeqCst);
    }
}

/// True when the close that just arrived is an End task: Total Control must quit, not hide in the tray.
pub fn close_is_end_task() -> bool {
    if CLOSE_FROM_OUTSIDE.swap(false, Ordering::SeqCst) {
        return true;
    }
    #[cfg(windows)]
    {
        // Clicking our own [X] brings our window to the front first, so this is not that
        front_program().is_some_and(|exe| is_windows_task_manager(&exe))
    }
    #[cfg(not(windows))]
    false
}

#[cfg(any(windows, test))]
fn is_windows_task_manager(exe: &str) -> bool {
    exe.rsplit('\\').next().is_some_and(|n| n.eq_ignore_ascii_case("taskmgr.exe"))
}

#[cfg(windows)]
fn front_program() -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// End task on Total Control itself: a normal Quit, so the fans go back to the motherboard. When it
/// does not react it is ended, and the guard tidies up. Waits; call it from a background thread.
/// True when Total Control is gone (this never returns inside Total Control itself).
#[cfg(windows)]
pub fn end_total_control() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject};
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId, PostMessageW};
    unsafe {
        let tray = FindWindowW(to_wide(TRAY_CLASS_NAME).as_ptr(), std::ptr::null());
        if tray.is_null() {
            return !is_running();
        }
        let mut pid = 0;
        GetWindowThreadProcessId(tray, &mut pid);
        let app = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid);
        if app.is_null() {
            return false;
        }
        PostMessageW(tray, WM_QUIT_EXISTING, 0, 0);
        let mut gone = WaitForSingleObject(app, 8000) == WAIT_OBJECT_0;
        if !gone {
            logger::warn("tray", "Total Control did not quit in time -> ending it");
            gone = TerminateProcess(app, 1) != 0 && WaitForSingleObject(app, 3000) == WAIT_OBJECT_0;
        }
        CloseHandle(app);
        gone
    }
}

#[cfg(not(windows))]
pub fn end_total_control() -> bool {
    false
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            if !self.handle.is_null() {
                windows_sys::Win32::Foundation::CloseHandle(self.handle);
                self.handle = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(windows)]
struct TrayShared {
    egui_ctx: egui::Context,
    tx: Mutex<Sender<TrayCommand>>,
    hw_notify: HwNotify,
    hidden_flag: Arc<AtomicBool>,
    allow_exit_flag: Arc<AtomicBool>,
    sleep_rgb: Arc<SleepRgbController>,
    tooltip_slot: Mutex<String>,
    current_mode: AtomicU8,
    taskbar_created_msg: std::sync::atomic::AtomicU32,
    hicon_raw: AtomicIsize,
    tasks_icon_raw: AtomicIsize,
    tray_hwnd_raw: AtomicIsize,
    power_notify_raw: AtomicIsize,
    last_show_ms: AtomicU64,
}

#[cfg(windows)]
static TRAY_SHARED: OnceLock<Mutex<Option<Arc<TrayShared>>>> = OnceLock::new();

#[cfg(windows)]
fn get_shared() -> Option<Arc<TrayShared>> {
    TRAY_SHARED
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.clone())
}

/// Cloneable handle so the 1 Hz background hardware worker can keep the tray tooltip live
/// even while the UI window is hidden in the System Tray.
#[derive(Clone)]
pub struct TrayStatusHandle {
    #[cfg(windows)]
    shared: Arc<TrayShared>,
}

impl TrayStatusHandle {
    pub fn update_status(&self, mode: CoolingMode, tooltip: String) {
        #[cfg(windows)]
        {
            self.shared
                .current_mode
                .store(mode_to_u8(mode), Ordering::Relaxed);
            let changed = if let Ok(mut t) = self.shared.tooltip_slot.lock() {
                if *t != tooltip {
                    *t = tooltip;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if changed {
                let raw = self.shared.tray_hwnd_raw.load(Ordering::Relaxed);
                if raw != 0 {
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                            raw as windows_sys::Win32::Foundation::HWND,
                            WM_UPDATE_TOOLTIP,
                            0,
                            0,
                        );
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (mode, tooltip);
        }
    }
}

/// Manages the live Windows System Tray icon thread and bridges actions to `TotalControlApp`.
pub struct SystemTray {
    rx: Receiver<TrayCommand>,
    hidden_flag: Arc<AtomicBool>,
    allow_exit_flag: Arc<AtomicBool>,
    #[cfg(windows)]
    shared: Arc<TrayShared>,
    thread: Option<JoinHandle<()>>,
}

impl SystemTray {
    pub fn start(
        egui_ctx: egui::Context,
        initial_mode: CoolingMode,
        initially_hidden: bool,
        allow_exit_flag: Arc<AtomicBool>,
        sleep_rgb: Arc<SleepRgbController>,
        hw_notify: HwNotify,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<TrayCommand>();
        let hidden_flag = Arc::new(AtomicBool::new(initially_hidden));

        #[cfg(windows)]
        let shared = Arc::new(TrayShared {
            egui_ctx,
            tx: Mutex::new(tx),
            hw_notify,
            hidden_flag: Arc::clone(&hidden_flag),
            allow_exit_flag: Arc::clone(&allow_exit_flag),
            sleep_rgb,
            tooltip_slot: Mutex::new(format!("Total Control · {}", initial_mode.label())),
            current_mode: AtomicU8::new(mode_to_u8(initial_mode)),
            taskbar_created_msg: std::sync::atomic::AtomicU32::new(0),
            hicon_raw: AtomicIsize::new(0),
            tasks_icon_raw: AtomicIsize::new(0),
            tray_hwnd_raw: AtomicIsize::new(0),
            power_notify_raw: AtomicIsize::new(0),
            last_show_ms: AtomicU64::new(0),
        });

        #[cfg(windows)]
        let thread = {
            let s = Arc::clone(&shared);
            Some(std::thread::spawn(move || {
                run_win32_tray_loop(s);
            }))
        };
        #[cfg(not(windows))]
        let thread = {
            let _ = (egui_ctx, tx, sleep_rgb, hw_notify);
            None
        };

        Self {
            rx,
            hidden_flag,
            allow_exit_flag,
            #[cfg(windows)]
            shared,
            thread,
        }
    }

    pub fn try_recv(&self) -> Option<TrayCommand> {
        self.rx.try_recv().ok()
    }

    pub fn status_handle(&self) -> TrayStatusHandle {
        TrayStatusHandle {
            #[cfg(windows)]
            shared: Arc::clone(&self.shared),
        }
    }

    pub fn set_hidden(&self, hidden: bool) {
        self.hidden_flag.store(hidden, Ordering::SeqCst);
    }

    /// Asynchronously repairs the main window if Windows/DWM/a fullscreen game ever collapses
    /// it to a tiny stub (e.g. `16x38` at top-left) or pushes it off-screen.
    pub fn repair_collapsed_window_if_needed(&self) {
        #[cfg(windows)]
        {
            let tray_hwnd = self.shared.tray_hwnd_raw.load(Ordering::Relaxed);
            if let Some(hwnd) = find_our_main_window(tray_hwnd) {
                repair_window_geometry_async(hwnd, true);
            }
        }
    }

    pub fn update_status(&self, mode: CoolingMode, tooltip: String) {
        #[cfg(windows)]
        {
            self.shared
                .current_mode
                .store(mode_to_u8(mode), Ordering::Relaxed);
            let changed = if let Ok(mut t) = self.shared.tooltip_slot.lock() {
                if *t != tooltip {
                    *t = tooltip;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if changed {
                let raw = self.shared.tray_hwnd_raw.load(Ordering::Relaxed);
                if raw != 0 {
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                            raw as windows_sys::Win32::Foundation::HWND,
                            WM_UPDATE_TOOLTIP,
                            0,
                            0,
                        );
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (mode, tooltip);
        }
    }

    pub fn shutdown(&mut self) {
        let _ = &self.allow_exit_flag;
        #[cfg(windows)]
        {
            let raw = self.shared.tray_hwnd_raw.swap(0, Ordering::SeqCst);
            if raw != 0 {
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                        raw as windows_sys::Win32::Foundation::HWND,
                        windows_sys::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                        0,
                        0,
                    );
                }
            }
        }
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Finds THIS process's main `eframe` window (`Total Control`) even when hidden (`SW_HIDE`),
/// excluding our hidden tray helper window.
#[cfg(windows)]
fn find_our_main_window(exclude_tray_hwnd: isize) -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId,
    };

    struct SearchCtx {
        target_pid: u32,
        exclude_hwnd: isize,
        found: isize,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(lparam as *mut SearchCtx) };
        if hwnd as isize == ctx.exclude_hwnd {
            return 1;
        }
        let mut pid: u32 = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if pid != ctx.target_pid {
            return 1;
        }
        let mut buf = [0u16; 128];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if title == "Total Control" {
                ctx.found = hwnd as isize;
                return 0; // stop enumerating
            }
        }
        1
    }

    let mut ctx = SearchCtx {
        target_pid: std::process::id(),
        exclude_hwnd: exclude_tray_hwnd,
        found: 0,
    };
    unsafe {
        EnumWindows(Some(enum_cb), (&mut ctx as *mut SearchCtx) as LPARAM);
    }
    if ctx.found != 0 {
        Some(ctx.found as HWND)
    } else {
        None
    }
}

/// Installs our dark `#080A14` Win32 class brush on `hwnd` so Windows NEVER paints a white
/// background flash (`WM_ERASEBKGND`) when restoring or resizing the window.
#[cfg(windows)]
fn apply_dark_win32_bg_brush(hwnd: windows_sys::Win32::Foundation::HWND) {
    use std::sync::atomic::AtomicIsize;
    use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GCLP_HBRBACKGROUND, SetClassLongPtrW};

    static DARK_BRUSH: AtomicIsize = AtomicIsize::new(0);
    let mut brush = DARK_BRUSH.load(Ordering::Relaxed);
    if brush == 0 {
        // COLORREF is 0x00BBGGRR -> #080A14 = R:0x08, G:0x0A, B:0x14 -> 0x00140A08
        let created = unsafe { CreateSolidBrush(0x0014_0A08) } as isize;
        if created != 0 {
            DARK_BRUSH.store(created, Ordering::Relaxed);
            brush = created;
        }
    }
    if brush != 0 {
        unsafe {
            SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush);
        }
    }
}

/// Returns `Some((x, y, w, h))` if a restored window rectangle has collapsed below usable size
/// (e.g. Windows 11 `16x38` zero-client capsule at `(0, 0)`) or drifted off the monitor work area.
/// Returns `None` when the current window bounds are already healthy.
pub(crate) fn repaired_window_rect(
    win_rect: (i32, i32, i32, i32),
    work_area: (i32, i32, i32, i32),
) -> Option<(i32, i32, i32, i32)> {
    let (wl, wt, wr, wb) = win_rect;
    let (al, at, ar, ab) = work_area;
    let cur_w = wr - wl;
    let cur_h = wb - wt;
    let wa_w = (ar - al).max(800);
    let wa_h = (ab - at).max(600);

    let collapsed = cur_w < 800 || cur_h < 520;
    let off_screen = wr <= al + 80 || wl >= ar - 80 || wb <= at + 60 || wt >= ab - 60;
    if !collapsed && !off_screen {
        return None;
    }

    let target_w = 1320.min((wa_w as f32 * 0.92).round() as i32).max(960.min(wa_w));
    let target_h = 840.min((wa_h as f32 * 0.90).round() as i32).max(640.min(wa_h));
    let x = al + ((wa_w - target_w) / 2).max(0);
    let y = at + ((wa_h - target_h) / 2).max(0);
    Some((x, y, target_w, target_h))
}

/// Checks `hwnd`'s real Win32 bounds against the primary monitor work area and asynchronously
/// restores it to centered `1320x840` if it ever collapsed to a tiny stub or went off-screen.
#[cfg(windows)]
fn repair_window_geometry_async(hwnd: windows_sys::Win32::Foundation::HWND, force_restore: bool) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, IsIconic, IsZoomed, SetWindowPos, ShowWindowAsync, SystemParametersInfoW,
        HWND_TOP, SPI_GETWORKAREA, SWP_ASYNCWINDOWPOS, SWP_SHOWWINDOW, SW_RESTORE,
    };

    unsafe {
        let mut wr: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut wr) == 0 {
            return;
        }
        let mut wa = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            (&mut wa as *mut RECT) as *mut core::ffi::c_void,
            0,
        );
        let iconic = IsIconic(hwnd) != 0;
        let zoomed = IsZoomed(hwnd) != 0;
        if let Some((x, y, w, h)) = repaired_window_rect(
            (wr.left, wr.top, wr.right, wr.bottom),
            (wa.left, wa.top, wa.right, wa.bottom),
        ) {
            if !zoomed || force_restore {
                logger::warn(
                    "tray",
                    format!(
                        "Collapsed/off-screen window detected (iconic={iconic} zoomed={zoomed} rect=({},{}) size={}x{}) -> repairing to {}x{} at ({x},{y})",
                        wr.left,
                        wr.top,
                        wr.right - wr.left,
                        wr.bottom - wr.top,
                        w,
                        h
                    ),
                );
                ShowWindowAsync(hwnd, SW_RESTORE);
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    x,
                    y,
                    w,
                    h,
                    SWP_ASYNCWINDOWPOS | SWP_SHOWWINDOW,
                );
            }
        }
    }
}

/// Restores the main `eframe` window from `SW_HIDE` / minimized using strictly **asynchronous**
/// Win32 calls (`ShowWindowAsync`) so it NEVER deadlocks cross-thread and NEVER re-enters
/// `eframe::App::update()`. Must only be called from the tray thread, never inside `update()`.
#[cfg(windows)]
fn restore_main_window_async(exclude_tray_hwnd: isize) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, GetWindowRect, IsIconic, IsZoomed, SetForegroundWindow,
        ShowWindowAsync, SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED,
    };
    if let Some(hwnd) = find_our_main_window(exclude_tray_hwnd) {
        apply_dark_win32_bg_brush(hwnd);
        unsafe {
            let iconic = IsIconic(hwnd) != 0;
            let zoomed = IsZoomed(hwnd) != 0;
            let mut wr: RECT = std::mem::zeroed();
            let _ = GetWindowRect(hwnd, &mut wr);
            logger::info(
                "tray",
                format!(
                    "Window state before restore: iconic={iconic} zoomed={zoomed} pos=({},{}) size={}x{}",
                    wr.left,
                    wr.top,
                    wr.right - wr.left,
                    wr.bottom - wr.top
                ),
            );
            AllowSetForegroundWindow(std::process::id());
            if iconic {
                ShowWindowAsync(hwnd, SW_RESTORE);
            } else if zoomed {
                ShowWindowAsync(hwnd, SW_SHOWMAXIMIZED);
            } else {
                ShowWindowAsync(hwnd, SW_SHOW);
            }
            if !iconic && !zoomed {
                repair_window_geometry_async(hwnd, false);
            }
            SetForegroundWindow(hwnd);
        }
        true
    } else {
        false
    }
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn fill_tip_buf(dst: &mut [u16; 128], text: &str) {
    dst.fill(0);
    for (i, u) in text.encode_utf16().take(127).enumerate() {
        dst[i] = u;
    }
}

#[cfg(windows)]
unsafe fn add_or_modify_tray_icon(
    hwnd: windows_sys::Win32::Foundation::HWND,
    id: u32,
    action: u32,
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
    tooltip: &str,
) {
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = id;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = hicon;
    fill_tip_buf(&mut nid.szTip, tooltip);
    unsafe {
        Shell_NotifyIconW(action, &nid);
    }
}

/// Draws the Task Manager icon at the size Windows uses next to the clock.
#[cfg(windows)]
unsafe fn create_tasks_icon(
    hinstance: windows_sys::Win32::Foundation::HINSTANCE,
) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use windows_sys::Win32::UI::WindowsAndMessaging::CreateIcon;
    const SIZE: usize = 32;
    let mut bgra = crate::core::task_manager::icon_rgba(SIZE);
    bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
    let mut mask = [0u8; SIZE * SIZE / 8];
    for (i, p) in bgra.chunks_exact(4).enumerate() {
        if p[3] == 0 {
            mask[i / 8] |= 0x80 >> (i % 8);
        }
    }
    unsafe { CreateIcon(hinstance, SIZE as i32, SIZE as i32, 1, 32, mask.as_ptr(), bgra.as_ptr()) }
}

#[cfg(windows)]
unsafe fn add_tasks_icon(hwnd: windows_sys::Win32::Foundation::HWND, shared: &TrayShared) {
    let icon = shared.tasks_icon_raw.load(Ordering::Relaxed) as windows_sys::Win32::UI::WindowsAndMessaging::HICON;
    if !icon.is_null() {
        unsafe { add_or_modify_tray_icon(hwnd, ICON_TASKS, windows_sys::Win32::UI::Shell::NIM_ADD, icon, "Task Manager") };
    }
}

#[cfg(windows)]
unsafe fn remove_tray_icons(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::Shell::{NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    for id in [ICON_MAIN, ICON_TASKS] {
        nid.uID = id;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }
}

#[cfg(windows)]
unsafe fn show_tray_context_menu(
    hwnd: windows_sys::Win32::Foundation::HWND,
    active_mode: CoolingMode,
) -> Option<TrayCommand> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
        SetMenuDefaultItem, TrackPopupMenu, MF_CHECKED, MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN,
        TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
    };

    let hmenu = unsafe { CreatePopupMenu() };
    if hmenu.is_null() {
        return None;
    }

    let add_item = |id: u32, label: &str, checked: bool| {
        let w = to_wide(label);
        let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
        unsafe { AppendMenuW(hmenu, flags, id as usize, w.as_ptr()) };
    };
    let add_sep = || unsafe {
        AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
    };

    add_item(CMD_OPEN, "Open Total Control", false);
    add_item(CMD_TASKS, "Open Task Manager", false);
    unsafe { SetMenuDefaultItem(hmenu, CMD_OPEN, 0) };
    add_sep();
    add_item(CMD_MODE_QUIET, "Quiet (Auto)", active_mode == CoolingMode::Quiet);
    add_item(
        CMD_MODE_STEADY_SILENT,
        "Steady Silent (40%)",
        active_mode == CoolingMode::SteadySilent,
    );
    add_item(
        CMD_MODE_STEADY_BALANCED,
        "Steady Balanced (55%)",
        active_mode == CoolingMode::SteadyBalanced,
    );
    add_item(
        CMD_MODE_BALANCED,
        "Balanced (Auto)",
        active_mode == CoolingMode::Balanced,
    );
    add_item(
        CMD_MODE_PERFORMANCE,
        "Performance (Auto)",
        active_mode == CoolingMode::Performance,
    );
    add_sep();
    let cpu = crate::core::cpu_speed::status();
    add_item(CMD_CPU_COOL, "Processor: Cool", cpu.cool);
    add_item(CMD_CPU_FULL, "Processor: Full speed", !cpu.cool);
    add_item(CMD_CPU_GAMES, "Full speed in games", cpu.full_in_games);
    add_sep();
    add_item(CMD_QUIT, "Quit Total Control", false);

    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
        // Per MSDN: SetForegroundWindow before TrackPopupMenu + PostMessage(WM_NULL) after
        // ensures clicking outside the popup dismisses it reliably.
        SetForegroundWindow(hwnd);
    }
    let selected = unsafe {
        TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        ) as u32
    };
    unsafe {
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);
    }

    match selected {
        CMD_TASKS => {
            crate::core::task_manager::open();
            None
        }
        CMD_OPEN => Some(TrayCommand::ShowWindow),
        CMD_MODE_QUIET => Some(TrayCommand::SetCoolingMode(CoolingMode::Quiet)),
        CMD_MODE_STEADY_SILENT => Some(TrayCommand::SetCoolingMode(CoolingMode::SteadySilent)),
        CMD_MODE_STEADY_BALANCED => Some(TrayCommand::SetCoolingMode(CoolingMode::SteadyBalanced)),
        CMD_MODE_BALANCED => Some(TrayCommand::SetCoolingMode(CoolingMode::Balanced)),
        CMD_MODE_PERFORMANCE => Some(TrayCommand::SetCoolingMode(CoolingMode::Performance)),
        CMD_CPU_COOL => Some(TrayCommand::SetCpuCool(true)),
        CMD_CPU_FULL => Some(TrayCommand::SetCpuCool(false)),
        CMD_CPU_GAMES => Some(TrayCommand::SetCpuFullInGames(!cpu.full_in_games)),
        CMD_QUIT => Some(TrayCommand::QuitApp),
        _ => None,
    }
}

#[cfg(windows)]
fn dispatch_tray_command(
    shared: &TrayShared,
    tray_hwnd: windows_sys::Win32::Foundation::HWND,
    cmd: TrayCommand,
) {
    if matches!(cmd, TrayCommand::ShowWindow) {
        let now = now_epoch_ms();
        let prev = shared.last_show_ms.load(Ordering::Relaxed);
        if should_debounce_show(prev, now) {
            return;
        }
        shared.last_show_ms.store(now, Ordering::Relaxed);
        shared.hidden_flag.store(false, Ordering::SeqCst);
        // Queue TrayCommand::ShowWindow BEFORE waking the window so frame 1 clears hidden_to_tray & paints dark UI
        if let Ok(tx) = shared.tx.lock() {
            let _ = tx.send(TrayCommand::ShowWindow);
        }
        let woke = restore_main_window_async(tray_hwnd as isize);
        logger::info(
            "tray",
            format!("Tray restore requested -> ShowWindowAsync dispatched (hwnd_found={woke})"),
        );
        shared.egui_ctx.request_repaint();
        return;
    }

    if let Ok(tx) = shared.tx.lock() {
        let _ = tx.send(cmd);
    }
    match cmd {
        TrayCommand::ShowWindow => {}
        TrayCommand::SetCoolingMode(_)
        | TrayCommand::SetCpuCool(_)
        | TrayCommand::SetCpuFullInGames(_)
        | TrayCommand::SystemResumed => {
            (shared.hw_notify)(cmd);
            // Only poke the UI thread when visible; while hidden the background worker owns hardware.
            if !shared.hidden_flag.load(Ordering::Relaxed) {
                shared.egui_ctx.request_repaint();
            }
        }
        TrayCommand::QuitApp => {
            shared.allow_exit_flag.store(true, Ordering::SeqCst);
            shared.hidden_flag.store(false, Ordering::SeqCst);
            unsafe { remove_tray_icons(tray_hwnd) };
            // Wake main eframe loop AND post WM_CLOSE directly so Quit runs on_exit() cleanly
            // even when the window was SW_HIDE (SW_SHOWMINNOACTIVE sets WS_VISIBLE without flashing on screen).
            if let Some(main_hwnd) = find_our_main_window(tray_hwnd as isize) {
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::ShowWindowAsync(
                        main_hwnd,
                        windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWMINNOACTIVE,
                    );
                    windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                        main_hwnd,
                        windows_sys::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                        0,
                        0,
                    );
                }
            }
            shared
                .egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Close);
            shared.egui_ctx.request_repaint();
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::System::Power::UnregisterSuspendResumeNotification;
    use windows_sys::Win32::UI::Shell::{NIM_ADD, NIM_MODIFY};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, PostQuitMessage, PBT_APMRESUMEAUTOMATIC,
        PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, WM_CLOSE, WM_DESTROY, WM_LBUTTONDBLCLK,
        WM_LBUTTONUP, WM_POWERBROADCAST, WM_RBUTTONUP,
    };

    // Clone the Arc and IMMEDIATELY drop the outer lock — NEVER hold a Mutex across Win32 calls!
    if let Some(shared) = get_shared() {
        let tb_msg = shared.taskbar_created_msg.load(Ordering::Relaxed);
        if tb_msg != 0 && msg == tb_msg {
            let tip = shared
                .tooltip_slot
                .lock()
                .map(|s| s.clone())
                .unwrap_or_else(|_| "Total Control".into());
            let hicon = shared.hicon_raw.load(Ordering::Relaxed)
                as windows_sys::Win32::UI::WindowsAndMessaging::HICON;
            unsafe {
                add_or_modify_tray_icon(hwnd, ICON_MAIN, NIM_ADD, hicon, &tip);
                add_tasks_icon(hwnd, &shared);
            }
            return 0;
        }

        match msg {
            WM_TRAY_ICON => {
                let ev = (lparam as u32) & 0xFFFF;
                if wparam as u32 == ICON_TASKS {
                    if ev == WM_LBUTTONUP || ev == WM_RBUTTONUP {
                        crate::core::task_manager::open();
                    }
                    return 0;
                }
                if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                    dispatch_tray_command(&shared, hwnd, TrayCommand::ShowWindow);
                    return 0;
                }
                if ev == WM_RBUTTONUP {
                    let mode = u8_to_mode(shared.current_mode.load(Ordering::Relaxed));
                    if let Some(cmd) = unsafe { show_tray_context_menu(hwnd, mode) } {
                        dispatch_tray_command(&shared, hwnd, cmd);
                    }
                    return 0;
                }
            }
            WM_QUIT_EXISTING => {
                logger::info("tray", "End task on Total Control -> quitting");
                dispatch_tray_command(&shared, hwnd, TrayCommand::QuitApp);
                return 0;
            }
            WM_SHOW_EXISTING => {
                dispatch_tray_command(&shared, hwnd, TrayCommand::ShowWindow);
                return 0;
            }
            WM_UPDATE_TOOLTIP => {
                let tip = shared
                    .tooltip_slot
                    .lock()
                    .map(|s| s.clone())
                    .unwrap_or_else(|_| "Total Control".into());
                let hicon = shared.hicon_raw.load(Ordering::Relaxed)
                    as windows_sys::Win32::UI::WindowsAndMessaging::HICON;
                unsafe { add_or_modify_tray_icon(hwnd, ICON_MAIN, NIM_MODIFY, hicon, &tip) };
                return 0;
            }
            WM_POWERBROADCAST => {
                let event = wparam as u32;
                if event == PBT_APMSUSPEND {
                    logger::info("power", "PBT_APMSUSPEND received -> turning off RGB before sleep");
                    // Runs synchronously (~30-60 ms) BEFORE Windows cuts power to S3/S0ix
                    // so DDR5 RAM & Motherboard LEDs turn off reliably.
                    let applied = shared.sleep_rgb.on_suspend_sync();
                    logger::info("power", format!("Sleep RGB blackout completed (applied={applied})"));
                    return 1;
                }
                if event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMRESUMESUSPEND {
                    logger::info("power", format!("Windows wake broadcast (event=0x{event:X}) -> restoring RGB & fans"));
                    shared.sleep_rgb.on_resume_async();
                    dispatch_tray_command(&shared, hwnd, TrayCommand::SystemResumed);
                    return 1;
                }
            }
            _ => {}
        }
    }

    match msg {
        WM_CLOSE => {
            unsafe {
                if let Some(shared) = get_shared() {
                    let pn = shared.power_notify_raw.swap(0, Ordering::SeqCst);
                    if pn != 0 {
                        UnregisterSuspendResumeNotification(pn);
                    }
                }
                remove_tray_icons(hwnd);
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(windows)]
fn run_win32_tray_loop(shared: Arc<TrayShared>) {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::NIM_ADD;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, GetMessageW, LoadIconW, LoadImageW, RegisterClassW,
        RegisterWindowMessageW, TranslateMessage, IDI_APPLICATION, IMAGE_ICON,
        LR_DEFAULTSIZE, LR_SHARED, MSG, WNDCLASSW,
    };

    unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        let class_w = to_wide(TRAY_CLASS_NAME);
        let title_w = to_wide("Total Control Tray");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_w.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let mut hicon = LoadImageW(
            hinstance,
            1usize as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        if hicon.is_null() {
            hicon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
        }
        shared.hicon_raw.store(hicon as isize, Ordering::SeqCst);

        let taskbar_msg_w = to_wide("TaskbarCreated");
        let tb_msg = RegisterWindowMessageW(taskbar_msg_w.as_ptr());
        shared.taskbar_created_msg.store(tb_msg, Ordering::SeqCst);

        let cell = TRAY_SHARED.get_or_init(|| Mutex::new(None));
        if let Ok(mut slot) = cell.lock() {
            *slot = Some(Arc::clone(&shared));
        }

        let hwnd = CreateWindowExW(
            0,
            class_w.as_ptr(),
            title_w.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        shared.tray_hwnd_raw.store(hwnd as isize, Ordering::SeqCst);

        let initial_tip = shared
            .tooltip_slot
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Total Control".into());
        add_or_modify_tray_icon(hwnd, ICON_MAIN, NIM_ADD, hicon, &initial_tip);
        shared.tasks_icon_raw.store(create_tasks_icon(hinstance) as isize, Ordering::SeqCst);
        add_tasks_icon(hwnd, &shared);

        // Register for both S3 Standby and Modern Standby (S0ix) suspend/resume broadcasts
        let pn = windows_sys::Win32::System::Power::RegisterSuspendResumeNotification(
            hwnd as windows_sys::Win32::Foundation::HANDLE,
            windows_sys::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        if pn != 0 {
            shared.power_notify_raw.store(pn, Ordering::SeqCst);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        shared.tray_hwnd_raw.store(0, Ordering::SeqCst);
        if let Ok(mut slot) = cell.lock() {
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [X] hides in the tray, End task quits.
    #[test]
    fn a_close_posted_by_another_program_is_an_end_task() {
        assert!(is_windows_task_manager(r"C:\Windows\System32\Taskmgr.exe"));
        assert!(!is_windows_task_manager(r"C:\Windows\explorer.exe"));
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, WM_CLOSE, WM_SYSCOMMAND};
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            msg.message = WM_SYSCOMMAND;
            watch_posted_message((&raw const msg).cast());
            assert!(!CLOSE_FROM_OUTSIDE.load(Ordering::SeqCst));
            msg.message = WM_CLOSE;
            watch_posted_message((&raw const msg).cast());
            assert!(close_is_end_task());
            assert!(!CLOSE_FROM_OUTSIDE.load(Ordering::SeqCst), "counts once");
        }
    }

    #[test]
    fn cooling_mode_atomic_roundtrip_covers_all_modes() {
        for m in [
            CoolingMode::Quiet,
            CoolingMode::SteadySilent,
            CoolingMode::SteadyBalanced,
            CoolingMode::SteadyCool,
            CoolingMode::Balanced,
            CoolingMode::Performance,
            CoolingMode::Custom,
        ] {
            assert_eq!(u8_to_mode(mode_to_u8(m)), m);
        }
    }

    #[test]
    fn show_debounce_blocks_rapid_double_click_bursts() {
        assert!(!should_debounce_show(0, 1000));
        assert!(should_debounce_show(1000, 1050));
        assert!(should_debounce_show(1000, 1349));
        assert!(!should_debounce_show(1000, 1350));
        assert!(!should_debounce_show(1000, 2000));
    }

    #[test]
    fn window_rect_guard_repairs_collapsed_and_offscreen_windows() {
        let wa_4k = (0, 0, 3840, 2100);
        // Collapsed 16x38 capsule at top-left (exact bug reported on 2026-12-02!)
        let fixed = repaired_window_rect((0, 0, 16, 38), wa_4k).expect("must repair 16x38 stub");
        assert_eq!((fixed.2, fixed.3), (1320, 840));
        assert!(fixed.0 > 0 && fixed.1 > 0);

        // Off-screen (-32000, -32000) minimized/unplugged-monitor coordinates
        assert!(repaired_window_rect((-32000, -32000, -30680, -31160), wa_4k).is_some());

        // Small 1366x768 laptop screen clamps cleanly inside work area
        let fixed_lap = repaired_window_rect((0, 0, 20, 40), (0, 0, 1366, 728)).unwrap();
        assert!(fixed_lap.2 <= 1366 && fixed_lap.3 <= 728);

        // Healthy visible window is untouched
        assert_eq!(repaired_window_rect((300, 150, 1620, 990), wa_4k), None);
    }
}
