//! Processor speed switch. Cool: the fast cores stop at 4.5 GHz, which costs some speed and saves a
//! lot of heat. Full speed: no limit, as Windows comes. It is one setting in the active power plan.
//! Cool can step aside by itself while a game is in front.

use super::logger;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const COOL_MHZ: u32 = 4500;
/// After this long away from the game, Cool comes back. Returning to it unlocks again at once.
const AWAY: Duration = Duration::from_secs(60);
/// How often the setting is compared with what Windows really has (another power plan, for example).
const RECHECK: Duration = Duration::from_secs(30);

/// What the hardware worker last did; the tray menu and the sidebar read it.
static COOL: AtomicBool = AtomicBool::new(false);
static IN_GAMES: AtomicBool = AtomicBool::new(false);
static GAME: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// The owner's choice.
    pub cool: bool,
    pub full_in_games: bool,
    /// A game is in front right now.
    pub game: bool,
}

pub fn status() -> Status {
    Status {
        cool: COOL.load(Ordering::Relaxed),
        full_in_games: IN_GAMES.load(Ordering::Relaxed),
        game: GAME.load(Ordering::Relaxed),
    }
}

/// Remembers the game in front, so a short look at another window does not count as leaving it.
#[derive(Default)]
struct GameWatch {
    checked_pid: u32,
    checked_is_game: bool,
    last_seen: Option<Instant>,
}

impl GameWatch {
    fn update(&mut self, front: u32, now: Instant, is_game: impl Fn(u32) -> bool) -> bool {
        if front != self.checked_pid {
            (self.checked_pid, self.checked_is_game) = (front, front != 0 && is_game(front));
        }
        if self.checked_is_game {
            self.last_seen = Some(now);
        }
        self.last_seen.is_some_and(|at| now.duration_since(at) < AWAY)
    }
}

#[derive(Default)]
pub struct Controller {
    applied: Option<bool>,
    compared: Option<Instant>,
    watch: GameWatch,
    failed: bool,
}

impl Controller {
    /// Called once a second by the hardware worker, the only place that changes the setting.
    pub fn tick(&mut self, cool: bool, full_in_games: bool) {
        let now = Instant::now();
        let game = cool && full_in_games && self.watch.update(win::front_process(), now, win::is_game);
        COOL.store(cool, Ordering::Relaxed);
        IN_GAMES.store(full_in_games, Ordering::Relaxed);
        GAME.store(game, Ordering::Relaxed);

        let limit = cool && !game;
        let due = self.compared.is_none_or(|at| now.duration_since(at) >= RECHECK);
        if self.applied == Some(limit) && !due {
            return;
        }
        (self.applied, self.compared) = (Some(limit), Some(now));
        if win::is_limited() == Some(limit) {
            return;
        }
        match win::set_limited(limit) {
            Ok(()) => {
                self.failed = false;
                let what = if limit { "Cool" } else if game { "Full speed, a game is in front" } else { "Full speed" };
                logger::info("cpu", format!("Processor speed: {what}"));
            }
            Err(code) if !self.failed => {
                self.failed = true;
                logger::error("cpu", format!("Windows did not accept the processor speed (code {code})"));
            }
            Err(_) => {}
        }
    }
}

/// The limit is ours, so it goes away with us.
pub fn remove_limit() {
    if win::is_limited() == Some(true) {
        match win::set_limited(false) {
            Ok(()) => logger::info("cpu", "Processor speed: limit removed"),
            Err(code) => logger::error("cpu", format!("Could not remove the processor speed limit (code {code})")),
        }
    }
}

/// First start after an update: keep what this PC already has.
pub fn is_limited() -> bool {
    win::is_limited() == Some(true)
}

/// Game executables and install folders imported read-only from GameVault.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GameVaultGames {
    /// Normalized lowercase full paths to `.exe` files (games + emulators).
    exes: Vec<String>,
    /// Normalized lowercase directory prefixes ending with `\`, at least 3 segments deep
    /// (for example `d:\pc games\forza horizon 6\`).
    dirs: Vec<String>,
}

impl GameVaultGames {
    fn merge_emulators(&mut self, exes: Vec<String>) {
        self.exes.extend(exes);
        self.dedup();
    }

    fn dedup(&mut self) {
        self.exes.sort();
        self.exes.dedup();
        self.dirs.sort();
        self.dirs.dedup();
    }
}

fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    let stripped = trimmed.strip_prefix(r"\\?\").unwrap_or(trimmed);
    stripped.replace('/', "\\").to_lowercase().trim_end_matches('\\').to_string()
}

fn safe_game_dir(raw: &str) -> Option<String> {
    let norm = normalize_path(raw);
    let parts: Vec<&str> = norm.split('\\').filter(|p| !p.is_empty()).collect();
    let first = parts.first()?;
    let bytes = first.as_bytes();
    let is_drive = bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if parts.len() < 3 || !is_drive {
        return None;
    }
    Some(format!("{}\\", parts.join("\\")))
}

fn safe_game_exe(raw: &str) -> Option<String> {
    let norm = normalize_path(raw);
    if norm.is_empty() || !norm.ends_with(".exe") {
        return None;
    }
    Some(norm)
}

fn parse_gamevault_library(json: &str) -> Result<GameVaultGames, ()> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|_| ())?;
    let Some(entries) = value.as_array() else {
        return Err(());
    };
    let mut out = GameVaultGames::default();
    for entry in entries {
        let source = entry.get("source").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        if let Some(p) = entry.get("launch").and_then(|l| l.get("path")).and_then(|v| v.as_str()) {
            out.exes.extend(safe_game_exe(p));
        }
        // For emulator entries, installDir points at the ROMs folder rather than the emulator executable folder.
        if source != "emulator" {
            if let Some(dir) = entry.get("installDir").and_then(|v| v.as_str()) {
                out.dirs.extend(safe_game_dir(dir));
            }
        }
        if let Some(variants) = entry.get("variants").and_then(|v| v.as_array()) {
            for var in variants {
                if let Some(p) = var.get("launch").and_then(|l| l.get("path")).and_then(|v| v.as_str()) {
                    out.exes.extend(safe_game_exe(p));
                }
                if let Some(dir) = var.get("watchDir").and_then(|v| v.as_str()) {
                    out.dirs.extend(safe_game_dir(dir));
                }
            }
        }
    }
    out.dedup();
    Ok(out)
}

fn parse_gamevault_emulators(json: &str) -> Result<Vec<String>, ()> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|_| ())?;
    let Some(map) = value.as_object() else {
        return Err(());
    };
    let mut exes = Vec::new();
    for list in map.values() {
        if let Some(items) = list.as_array() {
            for item in items {
                if let Some(p) = item.as_str() {
                    exes.extend(safe_game_exe(p));
                }
            }
        }
    }
    exes.sort();
    exes.dedup();
    Ok(exes)
}

/// `known`: the programs Windows itself recognized as games.
/// `gv`: games and emulators read from GameVault's library.
fn looks_like_game(path: &str, known: &[String], gv: &GameVaultGames) -> bool {
    let path = normalize_path(path);
    if path.contains("wallpaper_engine") {
        return false;
    }
    let file = |p: &str| p.rsplit('\\').next().unwrap_or_default().to_string();
    path.contains(r"\steamapps\common\")
        || gv.exes.iter().any(|e| e == &path)
        || gv.dirs.iter().any(|d| path.starts_with(d))
        || known.iter().any(|k| {
            let k = normalize_path(k);
            // Windows shortened some of them ("CALLOF~1"), so there only the file name can be compared
            k == path || (k.contains('~') && file(&k) == file(&path))
        })
}

#[cfg(windows)]
mod win {
    use super::{COOL_MHZ, GameVaultGames, parse_gamevault_emulators, parse_gamevault_library};
    use crate::core::hardware::win_sys::read_reg_string_in;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};
    use std::time::SystemTime;
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree};
    use windows_sys::Win32::System::Power::{
        PowerGetActiveScheme, PowerReadACValueIndex, PowerSetActiveScheme, PowerWriteACValueIndex,
    };
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, KEY_READ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    use windows_sys::core::GUID;

    /// "Processor power management" and in it "Maximum processor frequency" of the fast cores (class 1).
    const PROCESSOR: GUID = GUID::from_u128(0x54533251_82be_4824_96c1_47b60b740d00);
    const MAX_MHZ: GUID = GUID::from_u128(0x75b0ae3f_bce0_45a7_8c89_c9611c25e101);

    fn with_plan<T>(f: impl FnOnce(*const GUID) -> Result<T, u32>) -> Result<T, u32> {
        let mut plan: *mut GUID = std::ptr::null_mut();
        unsafe {
            let code = PowerGetActiveScheme(std::ptr::null_mut(), &mut plan);
            if code != 0 || plan.is_null() {
                return Err(code);
            }
            let result = f(plan);
            LocalFree(plan as _);
            result
        }
    }

    pub fn is_limited() -> Option<bool> {
        with_plan(|plan| {
            let mut mhz = 0u32;
            match unsafe { PowerReadACValueIndex(std::ptr::null_mut(), plan, &PROCESSOR, &MAX_MHZ, &mut mhz) } {
                0 => Ok(mhz != 0),
                code => Err(code),
            }
        })
        .ok()
    }

    pub fn set_limited(limited: bool) -> Result<(), u32> {
        let mhz = if limited { COOL_MHZ } else { 0 };
        with_plan(|plan| unsafe {
            let code = PowerWriteACValueIndex(std::ptr::null_mut(), plan, &PROCESSOR, &MAX_MHZ, mhz);
            if code != 0 {
                return Err(code);
            }
            // Windows takes over a changed value only when the plan is set again
            match PowerSetActiveScheme(std::ptr::null_mut(), plan) {
                0 => Ok(()),
                code => Err(code),
            }
        })
    }

    pub fn front_process() -> u32 {
        let mut pid = 0;
        unsafe {
            let window = GetForegroundWindow();
            if !window.is_null() {
                GetWindowThreadProcessId(window, &mut pid);
            }
        }
        pid
    }

    const MAX_GAMEVAULT_FILE_BYTES: u64 = 10 * 1024 * 1024;
    type FileSig = Option<(Option<SystemTime>, u64)>;

    #[derive(Default)]
    struct GameVaultCache {
        lib_sig: FileSig,
        emu_sig: FileSig,
        games: GameVaultGames,
        warned_lib: bool,
        warned_emu: bool,
    }

    fn file_sig(path: &Path) -> FileSig {
        let meta = std::fs::metadata(path).ok()?;
        Some((meta.modified().ok(), meta.len()))
    }

    fn read_capped(path: &Path, sig: FileSig) -> Option<String> {
        let (_, len) = sig?;
        if len > MAX_GAMEVAULT_FILE_BYTES {
            return None;
        }
        std::fs::read_to_string(path).ok()
    }

    fn gamevault_dir() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("com.strokedot.gamevault"))
    }

    fn gamevault_games() -> GameVaultGames {
        static CACHE: OnceLock<Mutex<GameVaultCache>> = OnceLock::new();
        let Some(dir) = gamevault_dir() else {
            return GameVaultGames::default();
        };
        let lib_path = dir.join("library.json");
        let emu_path = dir.join("emulator-builds.json");
        let lib_sig = file_sig(&lib_path);
        let emu_sig = file_sig(&emu_path);

        let Ok(mut cache) = CACHE.get_or_init(|| Mutex::new(GameVaultCache::default())).lock() else {
            return GameVaultGames::default();
        };
        if cache.lib_sig == lib_sig && cache.emu_sig == emu_sig {
            return cache.games.clone();
        }
        let mut games = GameVaultGames::default();
        if let Some(raw) = read_capped(&lib_path, lib_sig) {
            match parse_gamevault_library(&raw) {
                Ok(parsed) => {
                    games = parsed;
                    cache.warned_lib = false;
                }
                Err(()) if !cache.warned_lib => {
                    cache.warned_lib = true;
                    super::logger::warn("cpu", "Could not read GameVault library list");
                }
                Err(()) => {}
            }
        }
        if let Some(raw) = read_capped(&emu_path, emu_sig) {
            match parse_gamevault_emulators(&raw) {
                Ok(exes) => {
                    games.merge_emulators(exes);
                    cache.warned_emu = false;
                }
                Err(()) if !cache.warned_emu => {
                    cache.warned_emu = true;
                    super::logger::warn("cpu", "Could not read GameVault emulator list");
                }
                Err(()) => {}
            }
        }
        cache.lib_sig = lib_sig;
        cache.emu_sig = emu_sig;
        cache.games = games.clone();
        games
    }

    pub fn is_game(pid: u32) -> bool {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(process);
            ok
        };
        ok != 0
            && super::looks_like_game(
                &String::from_utf16_lossy(&buf[..len as usize]),
                &known_games(),
                &gamevault_games(),
            )
    }

    /// Windows' own list, made by its Game Bar.
    pub fn known_games() -> Vec<String> {
        const LIST: &str = r"System\GameConfigStore\Children";
        let mut found = Vec::new();
        let path: Vec<u16> = LIST.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let mut key = std::ptr::null_mut();
            if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut key) != 0 {
                return found;
            }
            for i in 0.. {
                let mut name = [0u16; 256];
                let mut len = name.len() as u32;
                let none = std::ptr::null_mut();
                if RegEnumKeyExW(key, i, name.as_mut_ptr(), &mut len, none as _, none, none as _, none as _) != 0 {
                    break;
                }
                let child = format!(r"{LIST}\{}", String::from_utf16_lossy(&name[..len as usize]));
                found.extend(read_reg_string_in(HKEY_CURRENT_USER, &child, "MatchedExeFullPath").filter(|p| !p.is_empty()));
            }
            RegCloseKey(key);
        }
        found
    }
}

#[cfg(not(windows))]
mod win {
    pub fn is_limited() -> Option<bool> {
        None
    }
    pub fn set_limited(_: bool) -> Result<(), u32> {
        Err(0)
    }
    pub fn front_process() -> u32 {
        0
    }
    pub fn is_game(_: u32) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_recognized_and_other_programs_are_not() {
        let known = vec![r"C:\Games\Rome\Rome2.exe".to_string(), r"C:\Games\CALLOF~1\cod22-cod.exe".to_string()];
        let empty = GameVaultGames::default();
        let game = |p| looks_like_game(p, &known, &empty);
        assert!(game(r"c:\games\rome\rome2.EXE"));
        assert!(game(r"C:\Games\Call of Duty\cod22-cod.exe"));
        assert!(game(r"D:\SteamLibrary\steamapps\common\Stellaris\stellaris.exe"));
        assert!(!game(r"C:\Users\me\AppData\Local\Programs\Opera\opera.exe"));
        assert!(!game(r"C:\Other\Rome2.exe"));
        assert!(!game(r"D:\SteamLibrary\steamapps\common\wallpaper_engine\wallpaper64.exe"));
        assert!(!game(r"C:\Program Files (x86)\Steam\steam.exe"));
    }

    #[test]
    fn gamevault_library_and_emulators_are_recognized() {
        let library = r#"[
            {
                "source": "manual",
                "installDir": "D:\\PC games\\Forza Horizon 6",
                "launch": { "kind": "exe", "path": "D:\\PC games\\Forza Horizon 6\\Fix Repair\\forzahorizon6_loader.exe" },
                "variants": []
            },
            {
                "source": "gog",
                "installDir": "C:\\GOG Games\\REPLACED",
                "launch": { "kind": "exe", "path": "C:\\GOG Games\\REPLACED\\Replaced.exe" },
                "variants": []
            },
            {
                "source": "manual",
                "installDir": "D:\\Switch Emulators\\Mario Kart PC port\\Mario Kart PC Port",
                "launch": { "kind": "exe", "path": "D:\\Switch Emulators\\Mario Kart PC port\\Mario Kart PC Port\\mkw.exe" },
                "variants": [
                    {
                        "launch": { "kind": "exe", "path": "D:\\Switch Emulators\\Mario Kart PC port\\Testing\\Play.bat" },
                        "watchDir": "D:\\Switch Emulators\\Mario Kart PC port\\Testing"
                    }
                ]
            },
            {
                "source": "emulator",
                "installDir": "D:\\Switch Games\\Switch Games",
                "launch": { "kind": "exe", "path": "D:\\Switch Emulators\\Fritchi Emulator\\Fritchii-v6\\fritchii.exe" },
                "variants": [
                    {
                        "launch": { "kind": "exe", "path": "D:\\Switch Emulators\\Genesis Emulator (Personal)\\dist-win64\\Genesis\\genesis.exe" },
                        "watchDir": "D:\\Switch Emulators\\Genesis Emulator (Personal)\\dist-win64\\Genesis"
                    }
                ]
            },
            {
                "source": "manual",
                "installDir": "D:\\",
                "launch": { "kind": "exe", "path": "D:\\SteamLibrary\\steamapps\\common\\wallpaper_engine\\wallpaper64.exe" }
            },
            {
                "source": "manual",
                "installDir": "C:\\Program Files"
            }
        ]"#;
        let emulators = r#"{
            "Switch": [
                "D:\\Switch Emulators\\Extra\\extra_emu.exe",
                "D:\\Switch Emulators\\Extra\\launch.cmd"
            ]
        }"#;
        let mut gv = parse_gamevault_library(library).unwrap();
        gv.merge_emulators(parse_gamevault_emulators(emulators).unwrap());

        let game = |p| looks_like_game(p, &[], &gv);
        // Manual PC game: loader exe AND real game exe in installDir
        assert!(game(r"D:\PC games\Forza Horizon 6\Fix Repair\forzahorizon6_loader.exe"));
        assert!(game(r"D:\PC games\Forza Horizon 6\ForzaHorizon6.exe"));
        assert!(!game(r"D:\PC games\Forza Horizon 60\app.exe"));
        // GOG game
        assert!(game(r"C:\GOG Games\REPLACED\Replaced.exe"));
        // PC port variant: .bat ignored in exes, watchDir matches .exe inside it
        assert!(!gv.exes.iter().any(|e| e.ends_with(".bat")));
        assert!(game(r"D:\Switch Emulators\Mario Kart PC port\Testing\mkw.exe"));
        // Emulator entry: matches both emulator exes, does NOT treat ROM installDir as a game exe dir
        assert!(game(r"D:\Switch Emulators\Fritchi Emulator\Fritchii-v6\fritchii.exe"));
        assert!(game(r"D:\Switch Emulators\Genesis Emulator (Personal)\dist-win64\Genesis\genesis.exe"));
        assert!(!game(r"D:\Switch Games\Switch Games\some_tool.exe"));
        // Extra emulator-builds.json exe (.cmd ignored)
        assert!(game(r"D:\Switch Emulators\Extra\extra_emu.exe"));
        assert!(!gv.exes.iter().any(|e| e.ends_with(".cmd")));
        // Broad dirs rejected
        assert!(!gv.dirs.iter().any(|d| d == r"d:\" || d == r"c:\program files\"));
        // wallpaper_engine stays excluded even if listed in GameVault
        assert!(!game(r"D:\SteamLibrary\steamapps\common\wallpaper_engine\wallpaper64.exe"));
        // Malformed JSON fails gracefully without panicking
        assert!(parse_gamevault_library("{not valid").is_err());
        assert!(parse_gamevault_library("{}").is_err());
        assert!(parse_gamevault_emulators("[]").is_err());
    }

    #[test]
    fn a_short_look_away_does_not_end_the_game() {
        let mut w = GameWatch::default();
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let is_game = |pid| pid == 7;
        assert!(!w.update(1, at(0), is_game));
        assert!(w.update(7, at(1), is_game));
        assert!(w.update(1, at(30), is_game));
        assert!(w.update(7, at(50), is_game));
        assert!(w.update(1, at(109), is_game));
        assert!(!w.update(1, at(111), is_game));
        assert!(w.update(7, at(300), is_game));
    }

    /// Switches this PC's real setting both ways and puts it back: `cargo test live_switch -- --ignored`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn live_switch() {
        let before = win::is_limited().unwrap();
        println!("limited before: {before}, games known to Windows: {}", win::known_games().len());
        for limited in [!before, before] {
            win::set_limited(limited).unwrap();
            assert_eq!(win::is_limited(), Some(limited));
        }
    }
}
