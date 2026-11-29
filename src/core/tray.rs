//! Native Windows System Tray icon (`Shell_NotifyIconW`) + Single-Instance Guard.
//!
//! Runs a tiny hidden Win32 message-only window on a dedicated thread so:
//! - Clicking `[X]` hides Total Control to the System Tray while keeping fan control, RGB, and Phone Monitor alive.
//! - Left-clicking or double-clicking the tray icon immediately restores & focuses Total Control.
//! - Right-clicking opens a clean context menu (Open, quick Cooling presets, Quit Total Control).
//! - Launching a second instance wakes the already-running tray instance instead of opening a duplicate.
//! - A 1-second timer wakes `egui::Context` while hidden so fan curves & Phone Monitor never stall.

use crate::core::engine::CoolingMode;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    ShowWindow,
    SetCoolingMode(CoolingMode),
    QuitApp,
}

#[cfg(windows)]
const TRAY_CLASS_NAME: &str = "TotalControlTrayWindowClass_v1";
#[cfg(windows)]
const MUTEX_NAME: &str = "Local\\TotalControl_SingleInstance_v1";

#[cfg(windows)]
const WM_TRAY_ICON: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 1;
#[cfg(windows)]
const WM_SHOW_EXISTING: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 2;
#[cfg(windows)]
const WM_UPDATE_TOOLTIP: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 3;
#[cfg(windows)]
const TIMER_HIDDEN_HEARTBEAT: usize = 1001;

#[cfg(windows)]
const CMD_OPEN: u32 = 1001;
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
const CMD_QUIT: u32 = 1099;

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

/// Manages the live Windows System Tray icon thread and bridges actions to `TotalControlApp`.
pub struct SystemTray {
    rx: Receiver<TrayCommand>,
    hidden_flag: Arc<AtomicBool>,
    tray_hwnd: Arc<AtomicIsize>,
    tooltip_slot: Arc<std::sync::Mutex<String>>,
    current_mode: Arc<std::sync::Mutex<CoolingMode>>,
    thread: Option<JoinHandle<()>>,
}

impl SystemTray {
    pub fn start(
        egui_ctx: egui::Context,
        initial_mode: CoolingMode,
        initially_hidden: bool,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<TrayCommand>();
        let hidden_flag = Arc::new(AtomicBool::new(initially_hidden));
        let tray_hwnd = Arc::new(AtomicIsize::new(0));
        let tooltip_slot = Arc::new(std::sync::Mutex::new(format!(
            "Total Control · {}",
            initial_mode.label()
        )));
        let current_mode = Arc::new(std::sync::Mutex::new(initial_mode));

        #[cfg(windows)]
        let thread = {
            let hidden_c = Arc::clone(&hidden_flag);
            let hwnd_c = Arc::clone(&tray_hwnd);
            let tip_c = Arc::clone(&tooltip_slot);
            let mode_c = Arc::clone(&current_mode);
            Some(std::thread::spawn(move || {
                run_win32_tray_loop(egui_ctx, tx, hidden_c, hwnd_c, tip_c, mode_c);
            }))
        };
        #[cfg(not(windows))]
        let thread = {
            let _ = (egui_ctx, tx);
            None
        };

        Self {
            rx,
            hidden_flag,
            tray_hwnd,
            tooltip_slot,
            current_mode,
            thread,
        }
    }

    pub fn try_recv(&self) -> Option<TrayCommand> {
        self.rx.try_recv().ok()
    }

    pub fn set_hidden(&self, hidden: bool) {
        self.hidden_flag.store(hidden, Ordering::Relaxed);
    }

    pub fn update_status(&self, mode: CoolingMode, tooltip: String) {
        if let Ok(mut m) = self.current_mode.lock() {
            *m = mode;
        }
        let changed = if let Ok(mut t) = self.tooltip_slot.lock() {
            if *t != tooltip {
                *t = tooltip;
                true
            } else {
                false
            }
        } else {
            false
        };
        #[cfg(windows)]
        if changed {
            let raw = self.tray_hwnd.load(Ordering::Relaxed);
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

    pub fn shutdown(&mut self) {
        #[cfg(windows)]
        {
            let raw = self.tray_hwnd.swap(0, Ordering::SeqCst);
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

/// Brings the main Total Control window cleanly to the foreground on Windows.
pub fn restore_main_window_win32() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };
        let title_w = to_wide("Total Control");
        let hwnd = FindWindowW(std::ptr::null(), title_w.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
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
struct TrayProcState {
    egui_ctx: egui::Context,
    tx: Sender<TrayCommand>,
    hidden_flag: Arc<AtomicBool>,
    tooltip_slot: Arc<std::sync::Mutex<String>>,
    current_mode: Arc<std::sync::Mutex<CoolingMode>>,
    taskbar_created_msg: u32,
    hicon_raw: isize,
}

#[cfg(windows)]
static TRAY_STATE: std::sync::OnceLock<std::sync::Mutex<Option<TrayProcState>>> =
    std::sync::OnceLock::new();

#[cfg(windows)]
unsafe fn add_or_modify_tray_icon(
    hwnd: windows_sys::Win32::Foundation::HWND,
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
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = hicon;
    fill_tip_buf(&mut nid.szTip, tooltip);
    unsafe {
        Shell_NotifyIconW(action, &nid);
    }
}

#[cfg(windows)]
unsafe fn remove_tray_icon(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::Shell::{NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

#[cfg(windows)]
unsafe fn show_tray_context_menu(
    hwnd: windows_sys::Win32::Foundation::HWND,
    active_mode: CoolingMode,
) -> Option<TrayCommand> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, SetForegroundWindow,
        SetMenuDefaultItem, TrackPopupMenu, MF_CHECKED, MF_SEPARATOR, MF_STRING,
        TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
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
    add_item(CMD_QUIT, "Quit Total Control", false);

    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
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
    unsafe { DestroyMenu(hmenu) };

    match selected {
        CMD_OPEN => Some(TrayCommand::ShowWindow),
        CMD_MODE_QUIET => Some(TrayCommand::SetCoolingMode(CoolingMode::Quiet)),
        CMD_MODE_STEADY_SILENT => Some(TrayCommand::SetCoolingMode(CoolingMode::SteadySilent)),
        CMD_MODE_STEADY_BALANCED => Some(TrayCommand::SetCoolingMode(CoolingMode::SteadyBalanced)),
        CMD_MODE_BALANCED => Some(TrayCommand::SetCoolingMode(CoolingMode::Balanced)),
        CMD_MODE_PERFORMANCE => Some(TrayCommand::SetCoolingMode(CoolingMode::Performance)),
        CMD_QUIT => Some(TrayCommand::QuitApp),
        _ => None,
    }
}

#[cfg(windows)]
fn dispatch_tray_command(state: &TrayProcState, cmd: TrayCommand) {
    let _ = state.tx.send(cmd);
    if cmd == TrayCommand::ShowWindow {
        state.hidden_flag.store(false, Ordering::Relaxed);
        state
            .egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        state
            .egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        state.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        restore_main_window_win32();
    }
    state.egui_ctx.request_repaint();
}

#[cfg(windows)]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::Shell::{NIM_ADD, NIM_MODIFY};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, KillTimer, PostQuitMessage, WM_CLOSE, WM_DESTROY,
        WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_TIMER,
    };

    if let Some(lock) = TRAY_STATE.get() {
        if let Ok(guard) = lock.lock() {
            if let Some(state) = guard.as_ref() {
                if state.taskbar_created_msg != 0 && msg == state.taskbar_created_msg {
                    let tip = state
                        .tooltip_slot
                        .lock()
                        .map(|s| s.clone())
                        .unwrap_or_else(|_| "Total Control".into());
                    let hicon = state.hicon_raw as windows_sys::Win32::UI::WindowsAndMessaging::HICON;
                    unsafe { add_or_modify_tray_icon(hwnd, NIM_ADD, hicon, &tip) };
                    return 0;
                }

                match msg {
                    WM_TRAY_ICON => {
                        let ev = (lparam as u32) & 0xFFFF;
                        if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                            dispatch_tray_command(state, TrayCommand::ShowWindow);
                            return 0;
                        }
                        if ev == WM_RBUTTONUP {
                            let mode = state
                                .current_mode
                                .lock()
                                .map(|m| *m)
                                .unwrap_or(CoolingMode::Balanced);
                            if let Some(cmd) = unsafe { show_tray_context_menu(hwnd, mode) } {
                                dispatch_tray_command(state, cmd);
                            }
                            return 0;
                        }
                    }
                    WM_SHOW_EXISTING => {
                        dispatch_tray_command(state, TrayCommand::ShowWindow);
                        return 0;
                    }
                    WM_UPDATE_TOOLTIP => {
                        let tip = state
                            .tooltip_slot
                            .lock()
                            .map(|s| s.clone())
                            .unwrap_or_else(|_| "Total Control".into());
                        let hicon = state.hicon_raw as windows_sys::Win32::UI::WindowsAndMessaging::HICON;
                        unsafe { add_or_modify_tray_icon(hwnd, NIM_MODIFY, hicon, &tip) };
                        return 0;
                    }
                    WM_TIMER if wparam == TIMER_HIDDEN_HEARTBEAT => {
                        if state.hidden_flag.load(Ordering::Relaxed) {
                            state.egui_ctx.request_repaint();
                        }
                        return 0;
                    }
                    _ => {}
                }
            }
        }
    }

    match msg {
        WM_CLOSE => {
            unsafe {
                KillTimer(hwnd, TIMER_HIDDEN_HEARTBEAT);
                remove_tray_icon(hwnd);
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
fn run_win32_tray_loop(
    egui_ctx: egui::Context,
    tx: Sender<TrayCommand>,
    hidden_flag: Arc<AtomicBool>,
    tray_hwnd_out: Arc<AtomicIsize>,
    tooltip_slot: Arc<std::sync::Mutex<String>>,
    current_mode: Arc<std::sync::Mutex<CoolingMode>>,
) {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::NIM_ADD;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, GetMessageW, LoadIconW, LoadImageW, RegisterClassW,
        RegisterWindowMessageW, SetTimer, TranslateMessage, IDI_APPLICATION, IMAGE_ICON,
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

        // Load embedded icon resource #1 (set by winresource in build.rs), fallback to app icon.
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

        let taskbar_msg_w = to_wide("TaskbarCreated");
        let taskbar_created_msg = RegisterWindowMessageW(taskbar_msg_w.as_ptr());

        let cell = TRAY_STATE.get_or_init(|| std::sync::Mutex::new(None));
        if let Ok(mut slot) = cell.lock() {
            *slot = Some(TrayProcState {
                egui_ctx,
                tx,
                hidden_flag,
                tooltip_slot: Arc::clone(&tooltip_slot),
                current_mode,
                taskbar_created_msg,
                hicon_raw: hicon as isize,
            });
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
        tray_hwnd_out.store(hwnd as isize, Ordering::SeqCst);

        let initial_tip = tooltip_slot
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Total Control".into());
        add_or_modify_tray_icon(hwnd, NIM_ADD, hicon, &initial_tip);
        SetTimer(hwnd, TIMER_HIDDEN_HEARTBEAT, 1000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        tray_hwnd_out.store(0, Ordering::SeqCst);
        if let Ok(mut slot) = cell.lock() {
            *slot = None;
        }
    }
}
