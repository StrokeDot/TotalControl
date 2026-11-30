//! Rotating, thread-safe file logger + panic hook for Total Control.
//!
//! Writes timestamped lifecycle, warning, error, thermal-guard, and panic diagnostics to:
//!   `%APPDATA%\TotalControl\logs\totalcontrol.log`
//! Automatically rotates to `totalcontrol.prev.log` once the active log exceeds 1 MB
//! (hard-capped at <= 2 MB total disk usage).

use chrono::Local;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const MAX_LOG_BYTES: u64 = 1024 * 1024; // 1 MB active + 1 MB previous backup

struct LoggerState {
    path: PathBuf,
    prev_path: PathBuf,
    file: Option<File>,
    written_bytes: u64,
}

impl LoggerState {
    fn open(path: PathBuf) -> Self {
        let prev_path = path.with_file_name("totalcontrol.prev.log");
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let existing_len = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if existing_len >= MAX_LOG_BYTES {
            let _ = fs::remove_file(&prev_path);
            let _ = fs::rename(&path, &prev_path);
        }
        let written_bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let file = OpenOptions::new().create(true).append(true).open(&path).ok();
        Self {
            path,
            prev_path,
            file,
            written_bytes,
        }
    }

    fn rotate_if_needed(&mut self) {
        if self.written_bytes < MAX_LOG_BYTES {
            return;
        }
        self.file = None;
        let _ = fs::remove_file(&self.prev_path);
        let _ = fs::rename(&self.path, &self.prev_path);
        self.written_bytes = 0;
        self.file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .ok();
    }

    fn write_line(&mut self, level: &str, scope: &str, message: &str, flush_now: bool) {
        self.rotate_if_needed();
        if self.file.is_none() {
            self.file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
                .ok();
        }
        let Some(ref mut f) = self.file else {
            return;
        };
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let clean_msg = message.replace('\r', "").replace('\n', " | ");
        let line = format!("[{ts}] [{level:<5}] [{scope}] {clean_msg}\n");
        if f.write_all(line.as_bytes()).is_ok() {
            self.written_bytes += line.len() as u64;
            if flush_now {
                let _ = f.flush();
            }
        }
    }
}

static LOGGER: OnceLock<Mutex<LoggerState>> = OnceLock::new();

pub fn default_log_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("TotalControl").join("logs")
    } else {
        PathBuf::from(".").join("logs")
    }
}

pub fn default_log_path() -> PathBuf {
    default_log_dir().join("totalcontrol.log")
}

/// Initializes the global error log and installs a Rust panic hook so crashes are always recorded.
pub fn init() {
    let path = default_log_path();
    let _ = LOGGER.get_or_init(|| Mutex::new(LoggerState::open(path)));
    install_panic_hook();
}

fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let thread_name = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let loc = panic_info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".into());
        let payload = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".into()
        };
        log_raw(
            "PANIC",
            "crash",
            &format!("thread='{thread_name}' at {loc}: {payload}"),
            true,
        );
        prev(panic_info);
    }));
}

fn log_raw(level: &str, scope: &str, msg: &str, flush_now: bool) {
    let cell = LOGGER.get_or_init(|| Mutex::new(LoggerState::open(default_log_path())));
    if let Ok(mut guard) = cell.lock() {
        guard.write_line(level, scope, msg, flush_now);
    }
}

pub fn info(scope: &str, msg: impl AsRef<str>) {
    log_raw("INFO", scope, msg.as_ref(), false);
}

pub fn warn(scope: &str, msg: impl AsRef<str>) {
    log_raw("WARN", scope, msg.as_ref(), true);
}

pub fn error(scope: &str, msg: impl AsRef<str>) {
    log_raw("ERROR", scope, msg.as_ref(), true);
}

/// Helper for unit-testing log rotation at an arbitrary path & byte threshold.
#[cfg(test)]
fn write_to_custom_state(path: &Path, lines: &[&str], max_bytes: u64) -> (PathBuf, PathBuf) {
    let prev_path = path.with_file_name("totalcontrol.prev.log");
    let mut state = LoggerState::open(path.to_path_buf());
    for line in lines {
        if state.written_bytes >= max_bytes {
            state.written_bytes = MAX_LOG_BYTES;
        }
        state.write_line("ERROR", "test", line, true);
    }
    (state.path, prev_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logger_writes_and_rotates_cleanly_at_size_limit() {
        let dir = std::env::temp_dir().join(format!(
            "totalcontrol_log_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let log_path = dir.join("totalcontrol.log");

        let (active, prev) = write_to_custom_state(
            &log_path,
            &["first failure line", "second failure line", "post-rotation line"],
            80,
        );

        let active_txt = fs::read_to_string(&active).expect("read active log");
        let prev_txt = fs::read_to_string(&prev).expect("read rotated backup log");
        assert!(active_txt.contains("post-rotation line"));
        assert!(active_txt.contains("[ERROR]"));
        assert!(prev_txt.contains("first failure line"));

        let _ = fs::remove_dir_all(&dir);
    }
}
