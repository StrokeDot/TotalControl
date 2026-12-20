//! Tidies up when Total Control is cut off (End task, a crash) and cannot do it itself.
//! A second, tiny Total Control process (`--guard <pid>`) sleeps until the app ends. After a normal
//! Quit it just leaves; otherwise it does what Quit would have done and then leaves.

use super::{config::AppConfig, cpu_speed, hardware, logger, task_manager, usage};

/// What the app would have undone by itself, in the same cases (see `on_exit` in `ui/mod.rs`).
fn tidy_up() {
    let config = AppConfig::load_default();
    if config.cpu_cool {
        cpu_speed::remove_limit();
    }
    if config.restore_fans_on_exit && config.enable_fan_control {
        match hardware::hand_fans_back() {
            Ok(what) => logger::info("guard", what),
            Err(e) => logger::error("guard", format!("Could not hand the fans back: {e}")),
        }
    }
    usage::stop_network(task_manager::NET_PAGE);
    task_manager::close_existing();
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::process::Command;
    use std::sync::OnceLock;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, OpenProcess, PROCESS_SYNCHRONIZE, SetEvent,
        WaitForSingleObject,
    };

    /// Windows' general right to wait on something.
    const SYNCHRONIZE: u32 = 0x0010_0000;

    pub struct Handle(pub HANDLE);
    unsafe impl Send for Handle {}
    unsafe impl Sync for Handle {}
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    /// "The app left by itself and tidied up." Lives as long as the app or its guard.
    static GOODBYE: OnceLock<Handle> = OnceLock::new();

    fn goodbye_name(pid: u32) -> Vec<u16> {
        format!("Local\\TotalControl_Goodbye_{pid}").encode_utf16().chain(Some(0)).collect()
    }

    pub fn create_goodbye(pid: u32) -> Option<Handle> {
        let h = unsafe { CreateEventW(std::ptr::null(), 1, 0, goodbye_name(pid).as_ptr()) };
        (!h.is_null()).then_some(Handle(h))
    }

    pub fn start() {
        let pid = std::process::id();
        let Some(event) = create_goodbye(pid) else { return };
        let _ = GOODBYE.set(event);
        launch("--guard-start", &pid.to_string());
    }

    pub fn launch(what: &str, pid: &str) {
        let started = std::env::current_exe().and_then(|exe| Command::new(exe).args([what, pid]).spawn());
        if let Err(e) = started {
            logger::error("guard", format!("Could not start the clean-up helper: {e}"));
        }
    }

    pub fn say_goodbye() {
        if let Some(event) = GOODBYE.get() {
            unsafe { SetEvent(event.0) };
        }
    }

    /// Sleeps until the app ends. True: it was cut off. None: there is nothing to watch.
    pub fn wait_for_end(pid: u32) -> Option<bool> {
        unsafe {
            // Only a real Total Control has this event, so a reused process number is never watched
            let event = OpenEventW(SYNCHRONIZE | EVENT_MODIFY_STATE, 0, goodbye_name(pid).as_ptr());
            if event.is_null() {
                return None;
            }
            let event = Handle(event);
            let app = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if !app.is_null() {
                let app = Handle(app);
                if WaitForSingleObject(app.0, INFINITE) != WAIT_OBJECT_0 {
                    return None;
                }
            }
            Some(WaitForSingleObject(event.0, 0) != WAIT_OBJECT_0)
        }
    }

    pub fn watch(pid: u32) {
        if wait_for_end(pid) != Some(true) {
            return;
        }
        // Reopened already: the new one is in charge of the speed and the fans
        std::thread::sleep(Duration::from_millis(300));
        if crate::core::tray::is_running() {
            logger::info("guard", "Total Control was cut off and is already open again");
            return;
        }
        logger::warn("guard", "Total Control was cut off -> tidying up");
        tidy_up();
        logger::info("guard", "Done");
    }
}

/// Called by the app once it knows it is the only one.
pub fn start() {
    #[cfg(windows)]
    win::start();
}

/// Called by the app after it has tidied up itself.
pub fn say_goodbye() {
    #[cfg(windows)]
    win::say_goodbye();
}

/// `--guard-start <pid>` starts the guard and leaves, so the guard is nobody's child and is not
/// ended together with the app. `--guard <pid>` is the guard.
pub fn run(what: &str, pid: &str) {
    #[cfg(windows)]
    match (what, pid.parse()) {
        ("--guard-start", Ok::<u32, _>(_)) => win::launch("--guard", pid),
        ("--guard", Ok(app)) => win::watch(app),
        _ => {}
    }
    #[cfg(not(windows))]
    let _ = (what, pid, tidy_up as fn());
}

#[cfg(all(test, windows))]
mod tests {
    use super::win::*;
    use std::process::Command;
    use windows_sys::Win32::System::Threading::SetEvent;

    /// A stand-in app that runs for a moment and is then ended the way End task does it.
    #[test]
    fn tells_a_quit_from_being_cut_off() {
        for quits in [true, false] {
            let mut app = Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
            let event = create_goodbye(app.id()).unwrap();
            let pid = app.id();
            let guard = std::thread::spawn(move || wait_for_end(pid));
            std::thread::sleep(std::time::Duration::from_millis(200));
            assert!(!guard.is_finished(), "must wait while the app runs");
            if quits {
                unsafe { SetEvent(event.0) };
            }
            app.kill().unwrap();
            assert_eq!(guard.join().unwrap(), Some(!quits));
            let _ = app.wait();
        }
        assert_eq!(wait_for_end(std::process::id()), None, "a program that is not Total Control");
    }
}
