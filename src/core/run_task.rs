//! "Run new task": starts a program, file, folder or web address typed by the owner.
//!
//! Total Control itself runs as administrator, and whatever it starts would inherit that. So unless
//! the owner asks for administrator rights, the task is started with the rights of the normal
//! Windows desktop. When that is not possible it is not started at all.

use std::path::{Path, PathBuf};

const PROGRAM_TYPES: [&str; 4] = ["exe", "com", "bat", "cmd"];

/// `%NAME%` becomes the value of that variable; unknown names stay as they are.
fn expand(text: &str, var: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%').and_then(|end| Some((var(&after[..end])?, end))) {
            Some((value, end)) => {
                out.push_str(&value);
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out + rest
}

/// Splits "program arguments". Paths with spaces work with and without quotes.
fn split(command: &str, exists: &dyn Fn(&str) -> bool) -> (String, String) {
    let command = command.trim();
    if let Some((file, args)) = command.strip_prefix('"').and_then(|r| r.split_once('"')) {
        return (file.to_string(), args.trim().to_string());
    }
    if command.contains(['\\', '/']) {
        let cuts = command.match_indices(' ').map(|(i, _)| i).chain(Some(command.len()));
        if let Some(cut) = cuts.filter(|i| exists(command[..*i].trim())).last() {
            return (command[..cut].trim().to_string(), command[cut..].trim().to_string());
        }
    }
    let (file, args) = command.split_once(' ').unwrap_or((command, ""));
    (file.to_string(), args.trim().to_string())
}

/// "https://..." or "ms-settings:display", but not "C:\...".
fn is_address(file: &str) -> bool {
    file.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() > 1 && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    })
}

fn is_program(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| PROGRAM_TYPES.iter().any(|t| e.eq_ignore_ascii_case(t)))
}

/// Store apps are started through links that `exists()` cannot follow.
fn present(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

#[derive(Debug, PartialEq)]
enum Target {
    /// Full path of a program.
    Program(PathBuf),
    /// Something Windows opens with the right app: a document, folder or address.
    Open(String),
}

/// Looks in the Windows folders (the first two) before anything else, so a program planted
/// elsewhere cannot pose as one of Windows' own.
fn find(file: &str, folders: &[PathBuf], app_path: &dyn Fn(&str) -> Option<String>) -> Option<Target> {
    if is_address(file) {
        return Some(Target::Open(file.into()));
    }
    let direct = Path::new(file);
    if direct.is_absolute() {
        if direct.is_dir() || (present(direct) && !is_program(direct)) {
            return Some(Target::Open(file.into()));
        }
        let with_exe = PathBuf::from(format!("{file}.exe"));
        return [direct.to_path_buf(), with_exe].into_iter().find(|p| is_program(p) && present(p)).map(Target::Program);
    }
    if file.is_empty() || file.contains(['\\', '/']) {
        return None;
    }
    let look_in = |folder: &PathBuf| {
        let found = folder.join(file);
        if direct.extension().is_some() && present(&found) {
            return Some(if is_program(&found) { Target::Program(found) } else { Target::Open(found.display().to_string()) });
        }
        PROGRAM_TYPES.iter().map(|t| folder.join(format!("{file}.{t}"))).find(|p| present(p)).map(Target::Program)
    };
    let registered = || {
        let name = if direct.extension().is_some() { file.to_string() } else { format!("{file}.exe") };
        let path = PathBuf::from(app_path(&name)?.trim_matches('"'));
        (path.is_absolute() && is_program(&path) && present(&path)).then_some(Target::Program(path))
    };
    let (windows, others) = folders.split_at(folders.len().min(2));
    windows.iter().find_map(look_in).or_else(registered).or_else(|| others.iter().find_map(look_in))
}

/// Starts what was typed. The text itself is never logged: it can hold passwords.
#[cfg(windows)]
pub fn run(command: &str, as_admin: bool) -> Result<(), String> {
    use crate::core::hardware::win_sys;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let command = expand(command, &|name| std::env::var(name).ok());
    let (file, args) = split(&command, &|p| Path::new(p).is_absolute() && present(Path::new(p)));
    let windows = PathBuf::from(std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into()));
    let mut folders = vec![windows.join("System32"), windows.clone()];
    if let Some(path) = std::env::var_os("PATH") {
        // Relative entries would depend on the current folder
        folders.extend(std::env::split_paths(&path).filter(|p| p.is_absolute()));
    }
    let app_path = |name: &str| {
        let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{name}");
        [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].iter().find_map(|root| win_sys::read_reg_string_in(*root, &key, ""))
    };
    let target = find(&file, &folders, &app_path)
        .ok_or_else(|| format!("Windows cannot find \"{file}\". Check the spelling, or type the full path."))?;

    let elevated = win_sys::is_elevated();
    if as_admin || !elevated {
        let file = match target {
            Target::Program(p) => p.display().to_string(),
            Target::Open(t) => t,
        };
        return win::start_here(&file, &args, as_admin && !elevated);
    }
    match target {
        Target::Program(p) => win::start_with_desktop_rights(&p, &args),
        Target::Open(t) if t.contains('"') => Err("That address or path has a quote in it and was not opened.".into()),
        Target::Open(t) => win::start_with_desktop_rights(&windows.join("explorer.exe"), &format!("\"{t}\"")),
    }
}

/// A captured copy of the non-elevated Windows desktop identity, so a restarted app
/// (including Explorer itself) can be launched with normal rights after it closes.
#[cfg(windows)]
pub struct DesktopToken(win::Handle);

#[cfg(not(windows))]
pub struct DesktopToken;

/// Captures normal desktop rights before closing a process (needed when Total Control is elevated).
#[cfg(windows)]
pub fn capture_desktop_rights() -> Result<Option<DesktopToken>, String> {
    if !crate::core::hardware::win_sys::is_elevated() {
        return Ok(None);
    }
    win::desktop_token().map(|t| Some(DesktopToken(t)))
}

/// Starts a verified absolute `.exe` program with normal desktop rights.
#[cfg(windows)]
pub fn start_program(program: &Path, desktop: Option<&DesktopToken>) -> Result<(), String> {
    if !program.is_absolute() || !is_program(program) || !present(program) {
        return Err("Could not find the program file to start again.".into());
    }
    if crate::core::hardware::win_sys::is_elevated() {
        let token = desktop.ok_or_else(|| "Normal desktop rights are not available, so the app was not started.".to_string())?;
        return win::start_with_token(&token.0, program, "");
    }
    win::start_here(&program.display().to_string(), "", false)
}

#[cfg(not(windows))]
pub fn run(_: &str, _: bool) -> Result<(), String> {
    Err("Only on Windows".into())
}

#[cfg(not(windows))]
pub fn capture_desktop_rights() -> Result<Option<DesktopToken>, String> {
    Err("Only on Windows".into())
}

#[cfg(not(windows))]
pub fn start_program(_: &Path, _: Option<&DesktopToken>) -> Result<(), String> {
    Err("Only on Windows".into())
}

#[cfg(windows)]
mod win {
    use std::path::Path;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        DuplicateTokenEx, GetTokenInformation, SecurityImpersonation, TOKEN_ADJUST_DEFAULT, TOKEN_ADJUST_SESSIONID,
        TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation, TokenPrimary,
    };
    use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows_sys::Win32::System::Threading::{
        CreateProcessWithTokenW, OpenProcess, OpenProcessToken, PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
        STARTUPINFOW,
    };
    use windows_sys::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId, SW_SHOWNORMAL};

    pub(super) struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn home() -> Vec<u16> {
        wide(&std::env::var("USERPROFILE").unwrap_or(r"C:\".into()))
    }

    fn explain(e: std::io::Error) -> String {
        match e.raw_os_error() {
            Some(740) => "This program only runs as administrator. Tick \"Run as administrator\" if you trust it.".into(),
            Some(1223) => "You said no to the administrator question, so it was not started.".into(),
            _ => format!("It could not be started: {e}"),
        }
    }

    /// Starts with the rights this process has, or asks for administrator rights with `ask`.
    pub fn start_here(file: &str, args: &str, ask: bool) -> Result<(), String> {
        let (file, args, verb, dir) = (wide(file), wide(args), wide("runas"), home());
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
        info.lpVerb = if ask { verb.as_ptr() } else { std::ptr::null() };
        info.lpFile = file.as_ptr();
        info.lpParameters = args.as_ptr();
        info.lpDirectory = dir.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        unsafe {
            let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let ok = ShellExecuteExW(&mut info);
            let error = std::io::Error::last_os_error();
            if com >= 0 {
                CoUninitialize();
            }
            if ok != 0 { Ok(()) } else { Err(explain(error)) }
        }
    }

    /// A copy of the identity the Windows desktop (Explorer) runs with.
    pub(super) fn desktop_token() -> Result<Handle, String> {
        let failed = |what: &str| format!("It was not started: {what}, so normal rights are not available.");
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(GetShellWindow(), &mut pid);
            if pid == 0 {
                return Err(failed("the Windows desktop is not running"));
            }
            let process = Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
            let mut token: HANDLE = std::ptr::null_mut();
            if process.0.is_null() || OpenProcessToken(process.0, TOKEN_DUPLICATE | TOKEN_QUERY, &mut token) == 0 {
                return Err(failed("Windows did not share the desktop's rights"));
            }
            let token = Handle(token);
            let mut e = TOKEN_ELEVATION { TokenIsElevated: 1 };
            let size = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
            let mut got = 0;
            let ok = GetTokenInformation(token.0, TokenElevation, (&mut e as *mut TOKEN_ELEVATION).cast(), size, &mut got);
            if ok == 0 || e.TokenIsElevated != 0 {
                return Err(failed("the Windows desktop itself runs as administrator"));
            }
            let access = TOKEN_QUERY | TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT | TOKEN_ADJUST_SESSIONID;
            let mut copy: HANDLE = std::ptr::null_mut();
            if DuplicateTokenEx(token.0, access, std::ptr::null(), SecurityImpersonation, TokenPrimary, &mut copy) == 0 {
                return Err(failed("Windows did not share the desktop's rights"));
            }
            Ok(Handle(copy))
        }
    }

    pub fn start_with_desktop_rights(program: &Path, args: &str) -> Result<(), String> {
        let token = desktop_token()?;
        start_with_token(&token, program, args)
    }

    pub(super) fn start_with_token(token: &Handle, program: &Path, args: &str) -> Result<(), String> {
        let mut line = wide(format!("\"{}\" {args}", program.display()).trim_end());
        let dir = home();
        let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
        startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut started: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            CreateProcessWithTokenW(
                token.0,
                0,
                std::ptr::null(),
                line.as_mut_ptr(),
                0,
                std::ptr::null(),
                dir.as_ptr(),
                &startup,
                &mut started,
            )
        };
        if ok == 0 {
            return Err(explain(std::io::Error::last_os_error()));
        }
        drop((Handle(started.hProcess), Handle(started.hThread)));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_split_into_program_and_arguments() {
        let real = |p: &str| p == r"C:\My Apps\a b.exe" || p == r"C:\My";
        let s = |c: &str| split(c, &real);
        assert_eq!(s("ping -n 1 x"), ("ping".into(), "-n 1 x".into()));
        assert_eq!(s(r#""C:\My Apps\a b.exe" /x "y z""#), (r"C:\My Apps\a b.exe".into(), r#"/x "y z""#.into()));
        assert_eq!(s(r"C:\My Apps\a b.exe /x"), (r"C:\My Apps\a b.exe".into(), "/x".into()));
        assert_eq!(s("  calc "), ("calc".into(), String::new()));
    }

    #[test]
    fn variables_are_filled_in_and_unknown_ones_left() {
        let var = |n: &str| (n == "HOME").then(|| r"C:\me".to_string());
        assert_eq!(expand(r"%HOME%\x 50% %NO%", &var), r"C:\me\x 50% %NO%");
    }

    #[cfg(windows)]
    #[test]
    fn programs_are_found_and_windows_ones_win() {
        let root = std::env::temp_dir().join(format!("tc-run-{}", std::process::id()));
        let [sys, win, other] = ["sys", "win", "other"].map(|d| root.join(d));
        for d in [&sys, &win, &other] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(sys.join("tool.exe"), "").unwrap();
        std::fs::write(other.join("tool.com"), "").unwrap();
        std::fs::write(other.join("mine.cmd"), "").unwrap();
        std::fs::write(sys.join("panel.msc"), "").unwrap();
        let folders = [sys.clone(), win, other.clone()];
        let f = |name: &str| find(name, &folders, &|_| None);
        assert_eq!(f("tool"), Some(Target::Program(sys.join("tool.exe"))));
        assert_eq!(f("mine"), Some(Target::Program(other.join("mine.cmd"))));
        assert_eq!(f("panel.msc"), Some(Target::Open(sys.join("panel.msc").display().to_string())));
        assert_eq!(f("https://example.com"), Some(Target::Open("https://example.com".into())));
        assert_eq!(f(&other.display().to_string()), Some(Target::Open(other.display().to_string())));
        assert_eq!((f("nothing"), f(r"..\tool"), f("")), (None, None, None));
        std::fs::remove_dir_all(root).unwrap();
    }
}
