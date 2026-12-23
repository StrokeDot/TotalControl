//! Groups running processes into one entry per app (for the Apps page).
//!
//! Rules, in order:
//! - Command-line tools (node, python, cmd...) and WebView2 belong to the app that started them.
//! - Everything else belongs to the app folder it runs from, so a browser opened from a chat link
//!   keeps its own entry.
//! - Anything under C:\Windows is one protected "Windows" entry.
//! - An AI engine started through a terminal is a row of its own, named after its folder.

use crate::core::usage::{self, EngineLoad, PcTotals, UsageReader};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const WINDOWS_KEY: &str = "windows";

/// Processes that launch everything else; being started by one of these says nothing about the app.
const LAUNCHERS: &[&str] = &[
    "explorer.exe", "services.exe", "svchost.exe", "sihost.exe", "userinit.exe", "winlogon.exe",
    "wininit.exe", "smss.exe", "csrss.exe", "system", "taskhostw.exe", "runtimebroker.exe",
];

/// Terminals: an AI engine started through one is a program of its own, whichever app opened the terminal.
const SHELLS: &[&str] = &["cmd.exe", "powershell.exe", "pwsh.exe", "bash.exe", "sh.exe"];

/// Browsers ask "close all tabs?" on a normal close. They are told what Windows tells them when it shuts
/// down instead: they save the open tabs and leave without asking.
const BROWSERS: &[&str] = &[
    "opera.exe", "chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "firefox.exe", "chromium.exe",
];

/// Programs last seen using the graphics card only for computing, by process number and start time.
/// Closing an app reads the processes again, and must then find the same rows.
static ENGINES: Mutex<BTreeSet<(u32, u64)>> = Mutex::new(BTreeSet::new());

/// Folders that hold several unrelated products, so the product folder inside is used instead.
const VENDORS: &[&str] = &[
    "microsoft", "google", "adobe", "nvidia corporation", "bravesoftware", "common files", "intel",
    "packages", "jetbrains", "artcraft",
];

/// Security software and this app can never be closed from the page.
const PROTECTED: &[&str] = &["windows defender", "malwarebytes", "simplewall", "total control", "totalcontrol"];

/// What a process does inside its app. Browsers and Electron apps say so when they start a piece.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PieceKind {
    /// Nothing known: an ordinary program.
    #[default]
    Plain,
    /// Runs the other pieces; when it ends, they all end.
    Main,
    /// The same, for the web part inside another app.
    WebMain,
    Page,
    Extension,
    Graphics,
    Helper(&'static str),
}

impl PieceKind {
    pub fn label(self) -> Option<&'static str> {
        Some(match self {
            Self::Plain => return None,
            Self::Main => "Main part",
            Self::WebMain => "Web view",
            Self::Page => "Tab or page",
            Self::Extension => "Extension",
            Self::Graphics => "Graphics",
            Self::Helper(name) => name,
        })
    }

    fn is_child(self) -> bool {
        !matches!(self, Self::Plain | Self::Main | Self::WebMain)
    }
}

/// Reads the kind from a command line. Only the kind is kept: command lines can hold private data.
fn piece_kind(command: &str) -> PieceKind {
    let words = || command.split_whitespace().map(|w| w.trim_matches('"'));
    let value = |name: &str| words().find_map(|w| w.strip_prefix(name));
    match value("--type=") {
        None => PieceKind::Plain,
        Some("renderer") if words().any(|w| w == "--extension-process") => PieceKind::Extension,
        Some("renderer") => PieceKind::Page,
        Some("gpu-process") => PieceKind::Graphics,
        Some("crashpad-handler") => PieceKind::Helper("Crash reporter"),
        Some(_) => PieceKind::Helper(match value("--utility-sub-type=").unwrap_or("") {
            t if t.starts_with("network.") => "Internet",
            t if t.starts_with("storage.") => "Storage",
            t if t.starts_with("audio.") => "Sound",
            t if t.starts_with("video_capture.") => "Camera",
            _ => "Helper",
        }),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProcInfo {
    pub pid: u32,
    pub parent: u32,
    /// Creation time (FILETIME ticks); 0 when Windows does not let us read the process.
    pub created: u64,
    pub exe: String,
    pub path: Option<String>,
    pub session: u32,
    pub has_window: bool,
    pub is_console: bool,
    pub mem_bytes: u64,
    pub cpu_ticks: u64,
    pub cpu_pct: f32,
    /// Bytes per second; `None` when Windows does not tell.
    pub disk_rate: Option<f64>,
    pub net_rate: Option<f64>,
    pub gpu: EngineLoad,
    /// Resident dedicated GPU memory (VRAM) in bytes.
    pub vram_bytes: u64,
    /// Resident shared GPU memory in bytes.
    pub gpu_shared_bytes: u64,
    /// Its window does not react.
    pub hung: bool,
    pub kind: PieceKind,
    /// Uses the graphics card only for computing (an AI engine).
    pub engine: bool,
    /// Folder of the Python script it runs.
    pub script_dir: Option<String>,
}

/// What was already found out about running programs, so it is read only once.
#[derive(Default)]
pub struct Known {
    console: HashMap<String, bool>,
    /// By process number and start time.
    kinds: HashMap<(u32, u64), (PieceKind, Option<String>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IconRgba {
    pub size: usize,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct AppGroup {
    pub key: String,
    pub name: String,
    pub icon: Option<Arc<IconRgba>>,
    pub procs: Vec<ProcInfo>,
    pub mem_bytes: u64,
    pub cpu_pct: f32,
    pub disk_rate: Option<f64>,
    pub net_rate: Option<f64>,
    pub gpu_pct: f32,
    pub vram_bytes: u64,
    pub gpu_shared_bytes: u64,
    pub hung: bool,
    pub can_close: bool,
    /// Total Control itself: it is not force-closed, it is asked to quit so the fans are handed back.
    pub is_self: bool,
    /// An AI engine with its own row. It was started with a command, so it cannot simply be started again.
    pub engine: bool,
    /// Every process runs as a Windows service (session 0).
    pub background: bool,
}

/// Identifies the app a program file belongs to, from its install folder.
pub fn app_key(path: &str) -> String {
    let clean = path.trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase();
    let parts: Vec<&str> = clean.split('\\').filter(|p| !p.is_empty() && *p != ".").collect();
    if parts.len() < 2 {
        return clean;
    }
    if parts[1] == "windows" {
        return WINDOWS_KEY.into();
    }
    if let Some(i) = parts.iter().position(|p| *p == "windowsapps") {
        // "Claude_19.9903.1.0_x64__pzs8sxrjxfjjc" -> "claude"
        return parts.get(i + 1).map(|p| p.split('_').next().unwrap_or(p).to_string()).unwrap_or(clean);
    }
    let base = if let Some(i) = parts.iter().position(|p| *p == "appdata") {
        let after = i + 2; // skip Local / Roaming / LocalLow
        if parts.get(after) == Some(&"programs") { after + 1 } else { after }
    } else if matches!(parts[1], "program files" | "program files (x86)" | "programdata" | "programs") {
        2
    } else {
        // Anywhere else: the folder the program sits in
        return parts[..parts.len() - 1].join("\\");
    };
    let folders = &parts[..parts.len() - 1];
    match folders.get(base) {
        None => stem(parts[parts.len() - 1]).to_string(),
        Some(v) if VENDORS.contains(v) => match folders.get(base + 1) {
            Some(product) => format!("{v}\\{product}"),
            None => v.to_string(),
        },
        Some(app) => app.to_string(),
    }
}

fn stem(exe: &str) -> &str {
    let cut = exe.len().saturating_sub(4);
    match exe.get(cut..) {
        Some(ext) if ext.eq_ignore_ascii_case(".exe") => &exe[..cut],
        _ => exe,
    }
}

fn is_launcher(p: &ProcInfo) -> bool {
    LAUNCHERS.iter().any(|l| p.exe.eq_ignore_ascii_case(l))
}

fn own_key(p: &ProcInfo) -> String {
    match &p.path {
        Some(path) => app_key(path),
        None if p.exe.eq_ignore_ascii_case("msmpeng.exe") => r"microsoft\windows defender".into(),
        None => WINDOWS_KEY.into(),
    }
}

/// The folder of the script in `python.exe "D:\Tool\main.py"`; only a full path says which tool it is.
fn script_dir(command: &str) -> Option<String> {
    let mut words = Vec::new();
    let (mut word, mut quoted) = (String::new(), false);
    for c in command.chars().chain([' ']) {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !stem(words.first()?.rsplit(['\\', '/']).next()?).to_ascii_lowercase().starts_with("python") {
        return None;
    }
    let script = words[1..].iter().find(|w| w.to_ascii_lowercase().ends_with(".py"))?.replace('/', "\\");
    let (dir, _) = script.rsplit_once('\\')?;
    (dir.as_bytes().get(1) == Some(&b':') && dir.len() > 3).then(|| dir.to_string())
}

/// The process that really started this one. Windows reuses process numbers: a "parent" younger
/// than its child is a different program.
fn parent_of<'a>(p: &ProcInfo, by_pid: &HashMap<u32, &'a ProcInfo>) -> Option<&'a ProcInfo> {
    by_pid.get(&p.parent).copied().filter(|q| q.pid != p.pid && q.created > 0 && q.created <= p.created)
}

/// AI engines started through a terminal: process number -> (row, name of the row).
fn engine_rows(procs: &[ProcInfo], by_pid: &HashMap<u32, &ProcInfo>) -> HashMap<u32, (String, String)> {
    let mut rows = HashMap::new();
    for p in procs.iter().filter(|p| p.engine && p.session != 0) {
        let mut chain = vec![p.pid];
        let mut at = p;
        let from_shell = loop {
            let Some(q) = parent_of(at, by_pid) else { break false };
            if SHELLS.iter().any(|s| q.exe.eq_ignore_ascii_case(s)) {
                break true;
            }
            if !q.is_console || q.has_window || chain.len() > 24 {
                break false;
            }
            chain.push(q.pid);
            at = q;
        };
        if !from_shell {
            continue;
        }
        let (key, name) = match &p.script_dir {
            Some(dir) => (dir.to_lowercase(), dir.rsplit('\\').next().unwrap_or(dir).to_string()),
            None => (own_key(p), tidy_name(stem(&p.exe))),
        };
        if key != WINDOWS_KEY {
            rows.extend(chain.into_iter().map(|pid| (pid, (key.clone(), name.clone()))));
        }
    }
    rows
}

fn resolve_key(p: &ProcInfo, by_pid: &HashMap<u32, &ProcInfo>, engines: &HashMap<u32, (String, String)>, depth: usize) -> String {
    if let Some((key, _)) = engines.get(&p.pid) {
        return key.clone();
    }
    let own = own_key(p);
    if depth > 24 || is_launcher(p) {
        return own;
    }
    let Some(parent) = parent_of(p, by_pid).filter(|q| !is_launcher(q)) else { return own };
    let is_helper = (p.is_console && !p.has_window)
        || p.exe.eq_ignore_ascii_case("msedgewebview2.exe")
        || p.exe.eq_ignore_ascii_case(&parent.exe);
    if is_helper { resolve_key(parent, by_pid, engines, depth + 1) } else { own }
}

/// Security tools, Windows and this app stay off limits.
fn is_protected(key: &str) -> bool {
    key == WINDOWS_KEY || PROTECTED.iter().any(|p| key.contains(p))
}

/// Groups processes into apps, biggest memory use first. Names default to the main program's file name.
pub fn group_processes(procs: Vec<ProcInfo>, own_pid: u32) -> Vec<AppGroup> {
    let (keys, engine_names) = {
        let by_pid: HashMap<u32, &ProcInfo> = procs.iter().map(|p| (p.pid, p)).collect();
        let engines = engine_rows(&procs, &by_pid);
        let keys: Vec<String> = procs.iter().map(|p| resolve_key(p, &by_pid, &engines, 0)).collect();
        (keys, engines.into_values().collect::<HashMap<String, String>>())
    };
    let mut groups: HashMap<String, AppGroup> = HashMap::new();
    for (p, key) in procs.into_iter().zip(keys) {
        let g = groups.entry(key.clone()).or_insert_with(|| AppGroup { key, ..Default::default() });
        g.mem_bytes += p.mem_bytes;
        g.cpu_pct += p.cpu_pct;
        g.vram_bytes = g.vram_bytes.saturating_add(p.vram_bytes);
        g.gpu_shared_bytes = g.gpu_shared_bytes.saturating_add(p.gpu_shared_bytes);
        g.hung |= p.hung;
        for (sum, part) in [(&mut g.disk_rate, p.disk_rate), (&mut g.net_rate, p.net_rate)] {
            if let Some(v) = part {
                *sum = Some(sum.unwrap_or(0.0) + v);
            }
        }
        g.procs.push(p);
    }
    let mut out: Vec<AppGroup> = groups.into_values().collect();
    for g in &mut out {
        g.background = g.key != WINDOWS_KEY && g.procs.iter().all(|p| p.session == 0);
        g.is_self = g.procs.iter().any(|p| p.pid == own_pid);
        g.can_close = !is_protected(&g.key) && !g.background && !g.is_self;
        g.name = if g.key == WINDOWS_KEY {
            "Windows".into()
        } else {
            main_process(g).map(|p| tidy_name(stem(&p.exe))).unwrap_or_else(|| g.key.clone())
        };
        // An engine that belongs to an installed app (Ollama) stays an ordinary row of that app
        if let Some(name) = engine_names.get(&g.key).filter(|_| g.procs.iter().any(|p| p.script_dir.is_some())) {
            g.name = name.clone();
            g.engine = true;
        }
        if g.key.contains("windows defender") {
            g.name = "Microsoft Defender".into();
        }
        g.gpu_pct = usage::busiest_engine(g.procs.iter().flat_map(|p| &p.gpu));
        let bosses: HashSet<u32> = g.procs.iter().filter(|p| p.kind.is_child()).map(|p| p.parent).collect();
        for p in g.procs.iter_mut().filter(|p| p.kind == PieceKind::Plain && bosses.contains(&p.pid)) {
            let web = p.exe.eq_ignore_ascii_case("msedgewebview2.exe");
            p.kind = if web { PieceKind::WebMain } else { PieceKind::Main };
        }
        // The main part first, then by memory
        g.procs.sort_by_key(|p| (p.kind != PieceKind::Main, std::cmp::Reverse(p.mem_bytes), p.pid));
    }
    out.sort_by(|a, b| b.mem_bytes.cmp(&a.mem_bytes).then_with(|| a.key.cmp(&b.key)));
    out
}

/// The process that names the app: the one called like its folder ("steam.exe" in "Steam"),
/// else one with a window, else a non-console one, else the oldest.
fn main_process(g: &AppGroup) -> Option<&ProcInfo> {
    let folder = g.key.rsplit('\\').next().unwrap_or(&g.key);
    g.procs.iter().min_by_key(|p| {
        let same_name = stem(&p.exe).eq_ignore_ascii_case(folder);
        (own_key(p) != g.key, !same_name, !p.has_window, p.is_console, p.created, p.pid)
    })
}

/// "qBittorrent - A Bittorrent Client" -> "qBittorrent", "WhatsApp.Root" -> "WhatsApp"
fn tidy_name(name: &str) -> String {
    let short = name.split(" - ").next().unwrap_or(name).split(" — ").next().unwrap_or(name).trim();
    let short = short.strip_suffix(".exe").or_else(|| short.strip_suffix(".Root")).unwrap_or(short);
    if short.is_empty() { name.to_string() } else { short.to_string() }
}

const ICON_SIZE: usize = 48;

/// Microsoft Store apps keep their real logo in a picture next to the program; others inside it.
fn app_icon(path: &str) -> Option<IconRgba> {
    store_logo(path).or_else(|| win::file_icon(path)).or_else(|| loose_icon(path))
}

/// Some programs (Ollama) ship their logo as a separate .ico file beside them.
fn loose_icon(path: &str) -> Option<IconRgba> {
    let (dir, exe) = path.rsplit_once('\\')?;
    [stem(exe), "app", "icon"]
        .iter()
        .map(|name| format!(r"{dir}\{name}.ico"))
        .filter(|file| std::path::Path::new(file).is_file())
        .find_map(|file| win::file_icon(&file))
}

/// Package folder and the program's path inside it, for programs under WindowsApps.
fn split_package(path: &str) -> Option<(&str, &str)> {
    const DIR: &str = r"\windowsapps\";
    let start = path.to_ascii_lowercase().find(DIR)? + DIR.len();
    let end = start + path[start..].find('\\')?;
    Some((&path[..end], &path[end + 1..]))
}

fn attribute<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let start = xml.find(&format!("{name}=\""))? + name.len() + 2;
    xml[start..].split('"').next()
}

/// The small logo the package declares for this program (its first app when the program is a helper).
fn manifest_logo(xml: &str, program: &str) -> Option<String> {
    let same = |e: &str| e.replace('/', "\\").eq_ignore_ascii_case(program);
    let apps: Vec<&str> = xml.split("<Application ").skip(1).collect();
    let app = apps.iter().find(|a| attribute(a, "Executable").is_some_and(same)).or_else(|| apps.first())?;
    attribute(app, "Square44x44Logo").map(|l| l.replace('/', "\\"))
}

/// Ranks the size variants of a logo ("AppList.targetsize-48_altform-unplated.png"); lowest wins.
/// `None` when the file is not a variant of `stem`, or is meant for high contrast or light screens.
fn logo_rank(file: &str, stem: &str) -> Option<(bool, bool, u32)> {
    let file = file.to_ascii_lowercase();
    let tags = file.strip_prefix(&stem.to_ascii_lowercase())?.strip_suffix(".png")?;
    if !(tags.is_empty() || tags.starts_with('.')) || tags.contains("contrast") || tags.contains("light") {
        return None;
    }
    let number = |tag: &str| -> Option<u32> {
        let rest = &tags[tags.find(tag)? + tag.len()..];
        rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())].parse().ok()
    };
    let size = number("targetsize-").or_else(|| number("scale-").map(|s| 44 * s / 100)).unwrap_or(44);
    Some((!tags.contains("unplated"), size < ICON_SIZE as u32, size.abs_diff(ICON_SIZE as u32)))
}

fn store_logo(path: &str) -> Option<IconRgba> {
    let (root, program) = split_package(path)?;
    let xml = std::fs::read_to_string(format!(r"{root}\AppxManifest.xml")).ok()?;
    let logo = std::path::Path::new(root).join(manifest_logo(&xml, program)?);
    let stem = logo.file_stem()?.to_str()?;
    let (_, file) = std::fs::read_dir(logo.parent()?)
        .ok()?
        .flatten()
        .filter_map(|e| Some((logo_rank(e.file_name().to_str()?, stem)?, e.path())))
        .min()?;
    let img = image::load_from_memory(&std::fs::read(file).ok()?).ok()?.into_rgba8();
    Some(fit_icon(img))
}

/// Cuts away empty edges and scales to the size the page draws.
fn fit_icon(img: image::RgbaImage) -> IconRgba {
    use image::imageops::{self, FilterType};
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > 8 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    let n = ICON_SIZE as u32;
    let mut out = image::RgbaImage::new(n, n);
    if x0 <= x1 && y0 <= y1 {
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let part = imageops::crop_imm(&img, x0, y0, w, h).to_image();
        let side = w.max(h);
        let (w, h) = ((w * n / side).max(1), (h * n / side).max(1));
        let part = if part.dimensions() == (w, h) { part } else { imageops::resize(&part, w, h, FilterType::CatmullRom) };
        imageops::replace(&mut out, &part, ((n - w) / 2) as i64, ((n - h) / 2) as i64);
    }
    IconRgba { size: ICON_SIZE, rgba: out.into_raw() }
}

/// Share of the whole processor used between two samples.
fn cpu_percent(prev_ticks: u64, now_ticks: u64, elapsed: Duration, cores: usize) -> f32 {
    let wall = elapsed.as_secs_f64() * 1e7 * cores.max(1) as f64;
    if wall <= 0.0 {
        return 0.0;
    }
    (now_ticks.saturating_sub(prev_ticks) as f64 / wall * 100.0).clamp(0.0, 100.0) as f32
}

/// Speed from two running totals; a process seen for the first time has no speed yet.
fn rate(prev: Option<u64>, now: Option<u64>, elapsed: Duration) -> Option<f64> {
    let now = now?;
    Some(prev.map_or(0.0, |p| now.saturating_sub(p) as f64 / elapsed.as_secs_f64().max(0.001)))
}

#[derive(Clone, Copy)]
struct Previous {
    cpu: u64,
    disk: Option<u64>,
    net: Option<u64>,
}

/// Keeps what must survive between two measurements (running totals, names, icons).
pub struct AppSampler {
    usage: UsageReader,
    prev: HashMap<(u32, u64), Previous>,
    prev_at: Option<Instant>,
    known: Known,
    names: HashMap<String, Option<String>>,
    icons: HashMap<String, Option<Arc<IconRgba>>>,
    defender_icon: Option<Option<Arc<IconRgba>>>,
}

impl AppSampler {
    /// `net_session` names the network feed; without one, network use is not measured.
    pub fn new(net_session: Option<&'static str>) -> Self {
        Self {
            usage: UsageReader::new(net_session),
            prev: HashMap::new(),
            prev_at: None,
            known: Known::default(),
            names: HashMap::new(),
            icons: HashMap::new(),
            defender_icon: None,
        }
    }

    pub fn sample(&mut self) -> (Vec<AppGroup>, PcTotals) {
        let mut reading = self.usage.read();
        let mut procs = win::list_processes(&mut self.known);
        let now = Instant::now();
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        let elapsed = self.prev_at.map(|at| now - at).unwrap_or(Duration::from_secs(1));
        let vram = reading.gpu_vram.as_ref().map(|local| match (&reading.gpu_dedicated, reading.gpu_card_used) {
            (Some(dedicated), Some(card)) => {
                let desktop = procs.iter().filter(|p| p.exe.eq_ignore_ascii_case("dwm.exe")).map(|p| p.pid).collect();
                usage::share_vram(local, dedicated, &desktop, card)
            }
            _ => local.clone(),
        });
        let mut seen = HashMap::with_capacity(procs.len());
        for p in &mut procs {
            let prev = self.prev.get(&(p.pid, p.created));
            let disk = reading.disk.as_ref().map(|m| m.get(&p.pid).copied().unwrap_or(0));
            let net = reading.net.as_ref().map(|m| m.get(&p.pid).copied().unwrap_or(0));
            if let Some(prev) = prev {
                p.cpu_pct = cpu_percent(prev.cpu, p.cpu_ticks, elapsed, cores);
            }
            p.disk_rate = rate(prev.and_then(|x| x.disk), disk, elapsed);
            p.net_rate = rate(prev.and_then(|x| x.net), net, elapsed);
            p.gpu = reading.gpu.as_mut().and_then(|m| m.remove(&p.pid)).unwrap_or_default();
            p.vram_bytes = vram.as_ref().and_then(|m| m.get(&p.pid).copied()).unwrap_or(0);
            p.gpu_shared_bytes = reading.gpu_shared.as_ref().and_then(|m| m.get(&p.pid).copied()).unwrap_or(0);
            p.engine = reading.gpu_compute.contains(&p.pid);
            seen.insert((p.pid, p.created), Previous { cpu: p.cpu_ticks, disk, net });
        }
        if let Ok(mut engines) = ENGINES.lock() {
            *engines = procs.iter().filter(|p| p.engine).map(|p| (p.pid, p.created)).collect();
        }
        self.known.kinds.retain(|id, _| seen.contains_key(id));
        self.prev = seen;
        self.prev_at = Some(now);
        self.usage.keep_only(&procs.iter().map(|p| p.pid).collect());
        let totals = PcTotals {
            cpu_pct: reading.cpu_pct,
            mem_used: reading.mem_used,
            mem_total: reading.mem_total,
            mem_windows: windows_memory(),
            disk_pct: reading.disk_pct,
            net_rate: reading.net.as_ref().map(|_| procs.iter().filter_map(|p| p.net_rate).sum()),
            gpu_pct: reading.gpu.as_ref().map(|_| usage::busiest_engine(procs.iter().flat_map(|p| &p.gpu))),
        };

        let mut groups = group_processes(procs, std::process::id());
        for g in &mut groups {
            if g.key.contains("windows defender") {
                // Windows hides Defender's own program file; its tray program carries the shield
                let shield = || win::file_icon(r"C:\Windows\System32\SecurityHealthSystray.exe").map(Arc::new);
                g.icon = self.defender_icon.get_or_insert_with(shield).clone();
                continue;
            }
            let Some(path) = main_process(g).and_then(|p| p.path.clone()) else { continue };
            if g.key != WINDOWS_KEY && !g.engine {
                let name = self.names.entry(path.clone()).or_insert_with(|| win::file_description(&path));
                if let Some(n) = name {
                    g.name = tidy_name(n);
                }
            }
            g.icon = self.icons.entry(path.clone()).or_insert_with(|| app_icon(&path).map(Arc::new)).clone();
            if g.icon.is_none() {
                // The main program has no picture: borrow one from another program of the same app
                let others: HashSet<&String> =
                    g.procs.iter().filter(|p| own_key(p) == g.key).filter_map(|p| p.path.as_ref()).collect();
                for other in others {
                    let icon = self.icons.entry(other.clone()).or_insert_with(|| app_icon(other).map(Arc::new));
                    if icon.is_some() {
                        g.icon = icon.clone();
                        break;
                    }
                }
            }
        }
        // Forget programs that are no longer running so these caches stay small
        let live: HashSet<&String> = groups.iter().flat_map(|g| &g.procs).filter_map(|p| p.path.as_ref()).collect();
        self.known.console.retain(|k, _| live.contains(k));
        self.names.retain(|k, _| live.contains(k));
        self.icons.retain(|k, _| live.contains(k));
        (groups, totals)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CloseOutcome {
    Closed,
    StillRunning(usize),
    Refused,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RestartOutcome {
    Restarted,
    StillRunning(usize),
    Refused,
    Failed(String),
}

fn canonical_explorer_path() -> std::path::PathBuf {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    std::path::PathBuf::from(root).join("explorer.exe")
}

fn same_path(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        s.trim()
            .strip_prefix(r"\\?\")
            .unwrap_or(s.trim())
            .replace('/', "\\")
            .to_ascii_lowercase()
    };
    let na = norm(a);
    !na.is_empty() && na == norm(b)
}

fn is_exe_path(path: &str) -> bool {
    let p = std::path::Path::new(path);
    p.is_absolute() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

/// True when this process is the user's real Windows Explorer (`%SystemRoot%\explorer.exe`).
pub fn is_explorer_process(p: &ProcInfo) -> bool {
    if !p.exe.eq_ignore_ascii_case("explorer.exe") || p.session == 0 || p.created == 0 {
        return false;
    }
    let expected = canonical_explorer_path();
    p.path.as_deref().is_some_and(|path| same_path(path, &expected.to_string_lossy()))
}

/// True when the Windows group contains a live user-session Windows Explorer that can be restarted.
pub fn has_restartable_explorer(g: &AppGroup) -> bool {
    g.key == WINDOWS_KEY && g.procs.iter().any(is_explorer_process)
}

fn restart_target_path(g: &AppGroup) -> Option<String> {
    if !g.can_close || g.engine {
        return None;
    }
    main_process(g)
        .and_then(|p| p.path.as_deref())
        .filter(|p| is_exe_path(p))
        .or_else(|| {
            g.procs
                .iter()
                .filter(|p| p.session != 0 && own_key(p) == g.key)
                .filter_map(|p| p.path.as_deref())
                .find(|p| is_exe_path(p))
        })
        .map(str::to_string)
}

/// True when an app can be closed and started again cleanly.
pub fn can_restart_app(g: &AppGroup) -> bool {
    restart_target_path(g).is_some()
}

/// Re-reads the running processes, so a close always acts on what belongs to the app right now.
fn current_members(key: &str) -> Result<Vec<ProcInfo>, CloseOutcome> {
    let groups = group_processes(win::list_processes(&mut Known::default()), std::process::id());
    match groups.into_iter().find(|g| g.key == key) {
        None => Err(CloseOutcome::Closed),
        Some(g) if !g.can_close => Err(CloseOutcome::Refused),
        // Services of the same product (session 0) are left alone
        Some(g) => Ok(g.procs.into_iter().filter(|p| p.session != 0).collect()),
    }
}

const CLOSE_POLL: Duration = Duration::from_millis(250);
/// How long a restart waits for the app to close by itself.
const CLOSE_WINDOW_WAIT: Duration = Duration::from_secs(8);
/// How long End task lets an app close by itself before it is ended.
const END_WINDOW_WAIT: Duration = Duration::from_secs(3);
const BACKGROUND_GRACE: Duration = Duration::from_millis(1500);
const TERMINATE_POLL: Duration = Duration::from_millis(200);
const TERMINATE_PASS_WAIT: Duration = Duration::from_secs(2);
/// Some apps start themselves again at once; those need more than one round.
const TERMINATE_PASSES: usize = 4;

fn terminate_all_with(
    mut members: impl FnMut() -> Result<Vec<ProcInfo>, CloseOutcome>,
    mut terminate_one: impl FnMut(u32, u64) -> bool,
    mut sleep: impl FnMut(Duration),
    mut now: impl FnMut() -> Instant,
) -> CloseOutcome {
    for _ in 0..TERMINATE_PASSES {
        let mut list = match members() {
            Ok(m) if !m.is_empty() => m,
            Ok(_) => return CloseOutcome::Closed,
            Err(outcome) => return outcome,
        };
        list.sort_by_key(|p| p.created);
        for p in &list {
            terminate_one(p.pid, p.created);
        }
        let pass_start = now();
        loop {
            match members() {
                Ok(m) if !m.is_empty() => {}
                Ok(_) => return CloseOutcome::Closed,
                Err(outcome) => return outcome,
            }
            if now().saturating_duration_since(pass_start) >= TERMINATE_PASS_WAIT {
                break;
            }
            sleep(TERMINATE_POLL);
        }
    }
    match members() {
        Ok(m) if !m.is_empty() => CloseOutcome::StillRunning(m.len()),
        Ok(_) => CloseOutcome::Closed,
        Err(outcome) => outcome,
    }
}

/// `insist`: end the app when it does not close by itself (End task). Otherwise it is left running (Restart).
fn close_app_with(
    insist: bool,
    mut members: impl FnMut() -> Result<Vec<ProcInfo>, CloseOutcome>,
    mut ask_close: impl FnMut(&[ProcInfo]) -> usize,
    terminate_one: impl FnMut(u32, u64) -> bool,
    mut sleep: impl FnMut(Duration),
    mut now: impl FnMut() -> Instant,
) -> CloseOutcome {
    let initial = match members() {
        Ok(m) if !m.is_empty() => m,
        Ok(_) => return CloseOutcome::Closed,
        Err(outcome) => return outcome,
    };
    // Without a window, or with one that hangs, there is nobody to ask
    if !initial.iter().any(|p| p.has_window) || (insist && initial.iter().any(|p| p.hung)) {
        return terminate_all_with(members, terminate_one, sleep, now);
    }
    let _ = ask_close(&initial);

    let start = now();
    let mut windows_gone_at: Option<Instant> = None;
    loop {
        let current = match members() {
            Ok(m) if !m.is_empty() => m,
            Ok(_) => return CloseOutcome::Closed,
            Err(outcome) => return outcome,
        };
        let tick = now();
        if !current.iter().any(|p| p.has_window) {
            let gone_at = *windows_gone_at.get_or_insert(tick);
            if tick.saturating_duration_since(gone_at) >= BACKGROUND_GRACE {
                return terminate_all_with(members, terminate_one, sleep, now);
            }
        } else {
            windows_gone_at = None;
            let waited = tick.saturating_duration_since(start);
            if insist && waited >= END_WINDOW_WAIT {
                return terminate_all_with(members, terminate_one, sleep, now);
            }
            if waited >= CLOSE_WINDOW_WAIT {
                return CloseOutcome::StillRunning(current.len());
            }
        }
        sleep(CLOSE_POLL);
    }
}

/// End task: the app is gone afterwards, with everything it runs in the background. An app with a
/// window gets a moment to close by itself; one that asks something, hides or hangs is ended.
pub fn end_app(key: &str) -> CloseOutcome {
    close_with_windows(key, true)
}

fn close_with_windows(key: &str, insist: bool) -> CloseOutcome {
    close_app_with(
        insist,
        || current_members(key),
        win::ask_windows_to_close,
        win::terminate,
        std::thread::sleep,
        Instant::now,
    )
}

/// Ends every process of the app at once, without asking it first.
pub fn force_close_app(key: &str) -> CloseOutcome {
    terminate_all_with(|| current_members(key), win::terminate, std::thread::sleep, Instant::now)
}

/// Ends one piece of an app and nothing else. Pieces that depend on it may stop by themselves.
pub fn end_piece(key: &str, pid: u32, created: u64) -> CloseOutcome {
    let is_it = |p: &ProcInfo| p.pid == pid && p.created == created;
    let start = Instant::now();
    let mut asked = false;
    loop {
        match current_members(key) {
            Err(outcome) => return outcome,
            Ok(m) if !m.iter().any(is_it) => return CloseOutcome::Closed,
            Ok(_) if !asked => {
                if !win::terminate(pid, created) {
                    return CloseOutcome::StillRunning(1);
                }
                asked = true;
            }
            Ok(_) if start.elapsed() > Duration::from_secs(4) => return CloseOutcome::StillRunning(1),
            Ok(_) => {}
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Closes an app and starts its main executable again with normal desktop rights.
pub fn restart_app(key: &str) -> RestartOutcome {
    let groups = group_processes(win::list_processes(&mut Known::default()), std::process::id());
    let Some(g) = groups.into_iter().find(|g| g.key == key) else {
        return RestartOutcome::Failed("That app is no longer running.".into());
    };
    if !g.can_close {
        return RestartOutcome::Refused;
    }
    let Some(exe) = restart_target_path(&g) else {
        return RestartOutcome::Failed("Could not find the program file to start again.".into());
    };
    let desktop = match crate::core::run_task::capture_desktop_rights() {
        Ok(t) => t,
        Err(e) => return RestartOutcome::Failed(e),
    };
    match close_with_windows(key, false) {
        CloseOutcome::Refused => RestartOutcome::Refused,
        CloseOutcome::StillRunning(n) => RestartOutcome::StillRunning(n),
        CloseOutcome::Closed => {
            std::thread::sleep(Duration::from_millis(350));
            match crate::core::run_task::start_program(std::path::Path::new(&exe), desktop.as_ref()) {
                Ok(()) => RestartOutcome::Restarted,
                Err(e) => RestartOutcome::Failed(e),
            }
        }
    }
}

/// Restarts Windows Explorer (`%SystemRoot%\explorer.exe`) with normal desktop rights.
pub fn restart_explorer() -> RestartOutcome {
    let explorer_path = canonical_explorer_path();
    if !explorer_path.is_file() {
        return RestartOutcome::Failed("Windows Explorer could not be found.".into());
    }
    // Capture the non-elevated desktop token BEFORE ending Explorer, because GetShellWindow()
    // disappears once Explorer exits.
    let desktop = match crate::core::run_task::capture_desktop_rights() {
        Ok(t) => t,
        Err(e) => return RestartOutcome::Failed(e),
    };
    let old: HashSet<(u32, u64)> = win::list_processes(&mut Known::default())
        .into_iter()
        .filter(is_explorer_process)
        .map(|p| (p.pid, p.created))
        .collect();
    for &(pid, created) in &old {
        let _ = win::terminate(pid, created);
    }
    let start = Instant::now();
    while !old.is_empty() && start.elapsed() < Duration::from_secs(4) {
        let still_old = win::list_processes(&mut Known::default())
            .into_iter()
            .any(|p| old.contains(&(p.pid, p.created)));
        if !still_old {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // Let Windows' own AutoRestartShell (winlogon.exe) bring Explorer back first so Explorer
    // runs under its normal trusted Windows parent instead of being spawned by Total Control.
    let wait_back = Instant::now();
    while wait_back.elapsed() < Duration::from_secs(3) {
        let already_back = win::list_processes(&mut Known::default())
            .into_iter()
            .any(|p| is_explorer_process(&p) && !old.contains(&(p.pid, p.created)));
        if already_back {
            return RestartOutcome::Restarted;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    match crate::core::run_task::start_program(&explorer_path, desktop.as_ref()) {
        Ok(()) => RestartOutcome::Restarted,
        Err(e) => RestartOutcome::Failed(e),
    }
}

#[cfg(windows)]
mod win {
    use super::{IconRgba, Known, ProcInfo, piece_kind, script_dir};
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom};
    use windows_sys::Win32::Foundation::{BOOL, CloseHandle, FILETIME, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC,
    };
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
        TerminateProcess,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, EnumWindows, GW_OWNER, GetIconInfo, GetWindow, GetWindowTextLengthW, GetWindowThreadProcessId,
        ICONINFO, IsHungAppWindow, IsWindowVisible, PostMessageW, PrivateExtractIconsW, WM_CLOSE,
        WM_ENDSESSION,
    };

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open(pid: u32, access: u32) -> Option<Handle> {
        let h = unsafe { OpenProcess(access, 0, pid) };
        if h.is_null() { None } else { Some(Handle(h)) }
    }

    fn ticks(t: &FILETIME) -> u64 {
        ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
    }

    /// (creation time, processor time used so far)
    fn times(h: &Handle) -> Option<(u64, u64)> {
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let ok = unsafe { GetProcessTimes(h.0, &mut created, &mut exited, &mut kernel, &mut user) };
        (ok != 0).then(|| (ticks(&created), ticks(&kernel) + ticks(&user)))
    }

    fn image_path(h: &Handle) -> Option<String> {
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut len) };
        (ok != 0 && len > 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtQueryInformationProcess(h: HANDLE, class: i32, buf: *mut core::ffi::c_void, len: u32, needed: *mut u32) -> i32;
    }

    /// The command a process was started with.
    fn command_line(h: &Handle) -> Option<String> {
        const COMMAND_LINE: i32 = 60;
        let mut needed = 0u32;
        unsafe { NtQueryInformationProcess(h.0, COMMAND_LINE, std::ptr::null_mut(), 0, &mut needed) };
        if !(16..=1 << 20).contains(&needed) {
            return None;
        }
        let mut buf = vec![0u64; needed as usize / 8 + 1];
        if unsafe { NtQueryInformationProcess(h.0, COMMAND_LINE, buf.as_mut_ptr().cast(), needed, &mut needed) } != 0 {
            return None;
        }
        // Text length in bytes, then (after a 16-byte header) the text itself
        let chars = (buf[0] & 0xFFFF) as usize / 2;
        let chars = chars.min((buf.len() * 8 - 16) / 2);
        let text = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u16>().add(8), chars) };
        Some(String::from_utf16_lossy(text))
    }

    /// The same "Memory" figure Task Manager shows (private working set).
    fn memory(h: &Handle) -> u64 {
        unsafe {
            let mut m: PROCESS_MEMORY_COUNTERS_EX2 = std::mem::zeroed();
            let size = std::mem::size_of_val(&m) as u32;
            m.cb = size;
            if K32GetProcessMemoryInfo(h.0, (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(), size) != 0 {
                return m.PrivateWorkingSetSize as u64;
            }
            // Older Windows versions do not know that figure
            let mut m: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
            let size = std::mem::size_of_val(&m) as u32;
            m.cb = size;
            if K32GetProcessMemoryInfo(h.0, (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(), size) != 0 {
                return m.PrivateUsage as u64;
            }
        }
        0
    }

    /// True for command-line programs (PE subsystem 3).
    fn is_console_program(path: &str) -> bool {
        fn read(path: &str) -> std::io::Result<bool> {
            let mut f = std::fs::File::open(path)?;
            let mut dos = [0u8; 64];
            f.read_exact(&mut dos)?;
            if &dos[..2] != b"MZ" {
                return Ok(false);
            }
            let pe = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]) as u64;
            f.seek(SeekFrom::Start(pe))?;
            let mut hdr = [0u8; 94];
            f.read_exact(&mut hdr)?;
            Ok(&hdr[..4] == b"PE\0\0" && u16::from_le_bytes([hdr[92], hdr[93]]) == 3)
        }
        read(path).unwrap_or(false)
    }

    unsafe extern "system" fn collect_windows(hwnd: HWND, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out as *mut Vec<(isize, u32)>) };
        unsafe {
            if IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() && GetWindowTextLengthW(hwnd) > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                out.push((hwnd as isize, pid));
            }
        }
        1
    }

    fn app_windows() -> Vec<(isize, u32)> {
        let mut out: Vec<(isize, u32)> = Vec::new();
        unsafe { EnumWindows(Some(collect_windows), &mut out as *mut _ as LPARAM) };
        out
    }

    pub fn list_processes(known: &mut Known) -> Vec<ProcInfo> {
        let engines = super::ENGINES.lock().map(|e| e.clone()).unwrap_or_default();
        let mut windowed: HashMap<u32, bool> = HashMap::new(); // pid -> not responding
        for (hwnd, pid) in app_windows() {
            *windowed.entry(pid).or_default() |= unsafe { IsHungAppWindow(hwnd as HWND) != 0 };
        }
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snap == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let snap = Handle(snap);
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut out = Vec::with_capacity(400);
        let mut more = unsafe { Process32FirstW(snap.0, &mut entry) };
        while more != 0 {
            let pid = entry.th32ProcessID;
            // 0 is the idle counter, not a program
            if pid != 0 {
                let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
                let mut p = ProcInfo {
                    pid,
                    parent: entry.th32ParentProcessID,
                    exe: String::from_utf16_lossy(&entry.szExeFile[..len]),
                    has_window: windowed.contains_key(&pid),
                    hung: windowed.get(&pid).copied().unwrap_or(false),
                    ..Default::default()
                };
                unsafe { ProcessIdToSessionId(pid, &mut p.session) };
                if let Some(h) = open(pid, PROCESS_QUERY_LIMITED_INFORMATION) {
                    if let Some((created, cpu)) = times(&h) {
                        p.created = created;
                        p.cpu_ticks = cpu;
                    }
                    p.mem_bytes = memory(&h);
                    p.path = image_path(&h);
                    let read = || command_line(&h).map(|c| (piece_kind(&c), script_dir(&c))).unwrap_or_default();
                    (p.kind, p.script_dir) = known.kinds.entry((pid, p.created)).or_insert_with(read).clone();
                    p.engine = engines.contains(&(pid, p.created));
                }
                if let Some(path) = &p.path {
                    p.is_console = *known.console.entry(path.clone()).or_insert_with(|| is_console_program(path));
                }
                out.push(p);
            }
            more = unsafe { Process32NextW(snap.0, &mut entry) };
        }
        out
    }

    /// The message that closes this program's windows: (message, wParam).
    pub fn close_message(exe: &str) -> (u32, usize) {
        if super::BROWSERS.iter().any(|b| b.eq_ignore_ascii_case(exe)) { (WM_ENDSESSION, 1) } else { (WM_CLOSE, 0) }
    }

    pub fn ask_windows_to_close(procs: &[ProcInfo]) -> usize {
        app_windows()
            .into_iter()
            .filter(|(hwnd, pid)| {
                procs.iter().find(|p| p.pid == *pid).is_some_and(|p| {
                    let (message, wparam) = close_message(&p.exe);
                    unsafe { PostMessageW(*hwnd as HWND, message, wparam, 0) != 0 }
                })
            })
            .count()
    }

    /// Ends one process, only if it is still the same one (Windows reuses process numbers).
    pub fn terminate(pid: u32, created: u64) -> bool {
        let Some(h) = open(pid, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) else { return false };
        match times(&h) {
            Some((c, _)) if c == created && created > 0 => unsafe { TerminateProcess(h.0, 1) != 0 },
            _ => false,
        }
    }

    /// The program's own display name ("Opera Internet Browser"), from its version info.
    pub fn file_description(path: &str) -> Option<String> {
        let file = wide(path);
        unsafe {
            let size = GetFileVersionInfoSizeW(file.as_ptr(), std::ptr::null_mut());
            if size == 0 {
                return None;
            }
            let mut data = vec![0u8; size as usize];
            if GetFileVersionInfoW(file.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
                return None;
            }
            let query = |sub: &str| -> Option<(*const u16, usize)> {
                let sub = wide(sub);
                let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
                let mut len = 0u32;
                let ok = VerQueryValueW(data.as_ptr().cast(), sub.as_ptr(), &mut ptr, &mut len);
                (ok != 0 && !ptr.is_null() && len > 0).then_some((ptr as *const u16, len as usize))
            };
            let (lang, bytes) = query(r"\VarFileInfo\Translation")?;
            if bytes < 4 {
                return None;
            }
            let (l, c) = (lang.read_unaligned(), lang.add(1).read_unaligned());
            let (text, chars) = query(&format!(r"\StringFileInfo\{l:04x}{c:04x}\FileDescription"))?;
            let raw: Vec<u16> = (0..chars).map(|i| text.add(i).read_unaligned()).take_while(|c| *c != 0).collect();
            let name: String = String::from_utf16_lossy(&raw).trim().chars().take(60).collect();
            (!name.is_empty()).then_some(name)
        }
    }

    pub fn file_icon(path: &str) -> Option<IconRgba> {
        const SIZE: i32 = super::ICON_SIZE as i32;
        let file = wide(path);
        unsafe {
            let mut icon = std::ptr::null_mut();
            let found = PrivateExtractIconsW(file.as_ptr(), 0, SIZE, SIZE, &mut icon, std::ptr::null_mut(), 1, 0);
            if found == 0 || found == u32::MAX || icon.is_null() {
                return None;
            }
            let mut info: ICONINFO = std::mem::zeroed();
            let mut out = None;
            if GetIconInfo(icon, &mut info) != 0 {
                if !info.hbmColor.is_null() {
                    let mut bmi: BITMAPINFO = std::mem::zeroed();
                    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                    bmi.bmiHeader.biWidth = SIZE;
                    bmi.bmiHeader.biHeight = -SIZE; // top-down rows
                    bmi.bmiHeader.biPlanes = 1;
                    bmi.bmiHeader.biBitCount = 32;
                    bmi.bmiHeader.biCompression = BI_RGB;
                    let mut px = vec![0u8; (SIZE * SIZE * 4) as usize];
                    let dc = GetDC(std::ptr::null_mut());
                    let rows = GetDIBits(dc, info.hbmColor, 0, SIZE as u32, px.as_mut_ptr().cast(), &mut bmi, DIB_RGB_COLORS);
                    let mut mask = vec![0u8; px.len()];
                    let mask_rows = GetDIBits(dc, info.hbmMask, 0, SIZE as u32, mask.as_mut_ptr().cast(), &mut bmi, DIB_RGB_COLORS);
                    ReleaseDC(std::ptr::null_mut(), dc);
                    if rows == SIZE {
                        px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2)); // BGRA -> RGBA
                        // Old icons carry no transparency channel; their shape is in the separate mask
                        if px.chunks_exact(4).all(|p| p[3] == 0) && mask_rows == SIZE {
                            for (p, m) in px.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
                                p[3] = if m[0] == 0 { 255 } else { 0 };
                            }
                        }
                        if px.chunks_exact(4).any(|p| p[3] != 0) {
                            out = image::RgbaImage::from_raw(SIZE as u32, SIZE as u32, px).map(super::fit_icon);
                        }
                    }
                    DeleteObject(info.hbmColor);
                }
                if !info.hbmMask.is_null() {
                    DeleteObject(info.hbmMask);
                }
            }
            DestroyIcon(icon);
            out
        }
    }
}

#[cfg(not(windows))]
mod win {
    use super::{IconRgba, ProcInfo};
    use std::collections::{HashMap, HashSet};
    pub fn list_processes(_: &mut super::Known) -> Vec<ProcInfo> { Vec::new() }
    pub fn ask_windows_to_close(_: &[ProcInfo]) -> usize { 0 }
    pub fn terminate(_: u32, _: u64) -> bool { false }
    pub fn file_description(_: &str) -> Option<String> { None }
    pub fn file_icon(_: &str) -> Option<IconRgba> { None }
}

/// Windows' own memory pools, which belong to no program.
#[cfg(windows)]
fn windows_memory() -> u64 {
    use windows_sys::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};
    let mut p: PERFORMANCE_INFORMATION = unsafe { std::mem::zeroed() };
    p.cb = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
    if unsafe { K32GetPerformanceInfo(&mut p, p.cb) } == 0 {
        return 0;
    }
    (p.KernelTotal * p.PageSize) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPLORER: &str = r"C:\Windows\explorer.exe";
    const OPERA: &str = r"C:\Users\me\AppData\Local\Programs\Opera\opera.exe";
    const DISCORD: &str = r"C:\Users\me\AppData\Local\Discord\app-1.0.9271\Discord.exe";
    const CLAUDE: &str = r"C:\Program Files\WindowsApps\Claude_19.9903.1.0_x64__pzs8sxrjxfjjc\app\claude.exe";
    const CLAUDE_CODE: &str = r"C:\Users\me\AppData\Local\Claude-Data\claude_x\claude-code\2.1\claude.exe";
    const CODEX: &str = r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1209_x64__2p2\app\ChatGPT.exe";
    const NODE: &str = r"C:\Program Files\nodejs\node.exe";
    const WEBVIEW: &str = r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\140.0\msedgewebview2.exe";

    fn proc(pid: u32, parent: u32, path: &str, console: bool) -> ProcInfo {
        ProcInfo {
            pid,
            parent,
            created: pid as u64, // in these tests a higher pid simply started later
            exe: path.rsplit('\\').next().unwrap().into(),
            path: Some(path.into()),
            session: 1,
            is_console: console,
            mem_bytes: 100,
            ..Default::default()
        }
    }

    fn find<'a>(g: &'a [AppGroup], key: &str) -> &'a AppGroup {
        g.iter().find(|x| x.key == key).unwrap_or_else(|| panic!("no group {key}: {:?}", g.iter().map(|x| &x.key).collect::<Vec<_>>()))
    }

    #[test]
    fn install_folders_identify_the_app() {
        assert_eq!(app_key(OPERA), "opera");
        assert_eq!(app_key(r"C:\Users\me\AppData\Local\Programs\Opera\141.0\opera_crashreporter.exe"), "opera");
        assert_eq!(app_key(CLAUDE), "claude");
        assert_eq!(app_key(CODEX), "openai.codex");
        assert_eq!(app_key(r"C:\Users\me\AppData\Local\Google\Gemini\app-1.26.0\Gemini.exe"), r"google\gemini");
        assert_eq!(app_key(r"C:\Program Files\Google\Chrome\Application\chrome.exe"), r"google\chrome");
        assert_eq!(app_key(r"D:\Programs\StrokeScribe\runtime\StrokeScribe.exe"), "strokescribe");
        assert_eq!(app_key(r"\\?\C:\WINDOWS\system32\conhost.exe"), WINDOWS_KEY);
        assert_eq!(app_key(r"C:\Program Files\tool.exe"), "tool");
    }

    #[test]
    fn helpers_count_under_the_app_that_started_them() {
        let g = group_processes(
            vec![
                proc(1, 0, EXPLORER, false),
                proc(2, 1, CLAUDE, false),
                proc(3, 2, CLAUDE_CODE, true),
                proc(4, 3, NODE, true),
                proc(5, 1, CODEX, false),
                proc(6, 5, NODE, true),
                proc(7, 1, r"C:\Users\me\AppData\Local\GameVault\gamevault.exe", false),
                proc(8, 7, WEBVIEW, false),
                proc(9, 8, WEBVIEW, false),
            ],
            999,
        );
        assert_eq!(find(&g, "claude").procs.len(), 3);
        assert_eq!(find(&g, "openai.codex").procs.len(), 2);
        assert_eq!(find(&g, "gamevault").procs.len(), 3);
        assert_eq!(g.len(), 4, "three apps plus Windows");
    }

    #[test]
    fn browser_opened_from_a_chat_link_keeps_its_own_entry() {
        let g = group_processes(
            vec![proc(1, 0, EXPLORER, false), proc(2, 1, DISCORD, false), proc(3, 2, OPERA, false), proc(4, 3, OPERA, false)],
            999,
        );
        assert_eq!(find(&g, "opera").procs.len(), 2);
        assert_eq!(find(&g, "discord").procs.len(), 1);
    }

    #[test]
    fn reused_process_number_is_not_treated_as_the_parent() {
        let mut node = proc(10, 50, NODE, true);
        node.created = 10;
        let g = group_processes(vec![node, proc(50, 0, OPERA, false)], 999);
        assert_eq!(find(&g, "opera").procs.len(), 1);
        assert_eq!(find(&g, "nodejs").procs.len(), 1);
    }

    #[test]
    fn windows_security_services_and_ourselves_cannot_be_closed() {
        let mut service = proc(6, 0, r"C:\Program Files\LGHUB\lghub_updater.exe", false);
        service.session = 0;
        let unreadable = ProcInfo { pid: 7, exe: "csrss.exe".into(), session: 1, ..Default::default() };
        let g = group_processes(
            vec![
                proc(1, 0, EXPLORER, false),
                proc(2, 0, r"C:\ProgramData\Microsoft\Windows Defender\Platform\4.18\MsMpEng.exe", false),
                proc(3, 1, r"C:\Program Files\Malwarebytes\Anti-Malware\Malwarebytes.exe", false),
                proc(4, 1, r"C:\Program Files\simplewall\simplewall.exe", false),
                proc(5, 1, r"E:\Anywhere\Renamed.exe", false),
                service,
                unreadable,
                proc(8, 1, OPERA, false),
            ],
            5, // pretend E:\Anywhere\Renamed.exe is this app
        );
        for x in &g {
            assert_eq!(x.can_close, x.key == "opera", "{}", x.key);
            assert_eq!(x.is_self, x.procs.iter().any(|p| p.pid == 5), "{}", x.key);
        }
        assert!(find(&g, "lghub").background);
        assert_eq!(find(&g, WINDOWS_KEY).procs.len(), 2);
    }

    #[test]
    fn apps_are_named_after_their_main_program() {
        let mut web = proc(3, 2, r"C:\Program Files (x86)\Steam\bin\cef\steamwebhelper.exe", false);
        web.has_window = true;
        let g = group_processes(vec![proc(2, 1, r"C:\Program Files (x86)\Steam\steam.exe", false), web], 999);
        assert_eq!(g[0].name, "steam");
        assert_eq!(tidy_name("qBittorrent - A Bittorrent Client"), "qBittorrent");
        assert_eq!(tidy_name("WhatsApp.Root"), "WhatsApp");
    }

    #[test]
    fn store_apps_use_the_logo_their_package_declares() {
        let path = r"C:\Program Files\WindowsApps\5319275A.WhatsAppDesktop_2.26_x64__cv1\WhatsApp.Root.exe";
        let (root, program) = split_package(path).unwrap();
        assert!(root.ends_with("__cv1"));
        assert_eq!(program, "WhatsApp.Root.exe");
        assert!(split_package(OPERA).is_none());
        let xml = r#"<Applications><Application Id="A" Executable="a/a.exe"><uap:VisualElements Square44x44Logo="Assets/A.png"/></Application>
            <Application Id="B" Executable="b.exe"><uap:VisualElements Square44x44Logo="Assets\B.png"/></Application></Applications>"#;
        assert_eq!(manifest_logo(xml, "B.exe").unwrap(), r"Assets\B.png");
        assert_eq!(manifest_logo(xml, r"A\a.exe").unwrap(), r"Assets\A.png");
        assert_eq!(manifest_logo(xml, "helper.exe").unwrap(), r"Assets\A.png");
    }

    #[test]
    fn best_logo_variant_wins() {
        let files = [
            "AppList.png", "AppList.scale-200.png", "AppList.targetsize-16_altform-unplated.png",
            "AppList.targetsize-48_altform-unplated.png", "AppList.targetsize-48_altform-lightunplated.png",
            "AppList.targetsize-48_altform-unplated_contrast-black.png", "AppListWide.png",
        ];
        let best = files.iter().filter_map(|f| Some((logo_rank(f, "AppList")?, *f))).min().unwrap().1;
        assert_eq!(best, "AppList.targetsize-48_altform-unplated.png");
        assert!(logo_rank("AppListWide.png", "AppList").is_none());
    }

    #[test]
    fn script_folder_comes_from_the_command() {
        let hunyuan = r#""D:\AI Engines\conda\envs\wan2gp\python.exe" "D:\AI Engines\Hunyuan3D-2\local_ui.py""#;
        assert_eq!(script_dir(hunyuan).as_deref(), Some(r"D:\AI Engines\Hunyuan3D-2"));
        assert_eq!(script_dir(r"python -u D:/Tools/ComfyUI/main.py --port 1").as_deref(), Some(r"D:\Tools\ComfyUI"));
        assert_eq!(script_dir("python.exe app.py"), None);
        assert_eq!(script_dir("python.exe -m http.server"), None);
        assert_eq!(script_dir(r"code.exe D:\Tools\x\main.py"), None);
        assert_eq!(script_dir(""), None);
    }

    /// Hunyuan3D, started by a Claude session through a .bat, was hidden inside the Claude row.
    #[test]
    fn ai_engine_started_from_a_terminal_has_its_own_row() {
        const CMD: &str = r"C:\Windows\System32\cmd.exe";
        const PYTHON: &str = r"D:\AI Engines\conda\envs\wan2gp\python.exe";
        let list = |shell_parent: u32, engine: bool| {
            let script = |p: ProcInfo| ProcInfo { script_dir: Some(r"D:\AI Engines\Hunyuan3D-2".into()), ..p };
            vec![
                proc(1, 0, EXPLORER, false),
                proc(2, 1, CLAUDE, false),
                proc(3, shell_parent, CMD, true),
                script(proc(4, 3, r"D:\AI Engines\Hunyuan3D-2\.venv\Scripts\python.exe", true)),
                ProcInfo { engine, ..script(proc(5, 4, PYTHON, true)) },
                proc(6, 5, PYTHON, true),
            ]
        };
        let key = r"d:\ai engines\hunyuan3d-2";
        for shell_parent in [2, 1] {
            let g = group_processes(list(shell_parent, true), 999);
            let row = find(&g, key);
            assert_eq!((row.name.as_str(), row.procs.len(), row.can_close), ("Hunyuan3D-2", 3, true));
            assert!(!can_restart_app(row), "its command would be lost");
        }
        let g = group_processes(list(2, false), 999);
        assert_eq!(find(&g, "claude").procs.len(), 5, "ordinary helpers stay with their app");

        // An app's own engine, started without a terminal, stays inside that app
        let mut own = proc(7, 2, PYTHON, true);
        own.engine = true;
        let g = group_processes(vec![proc(1, 0, EXPLORER, false), proc(2, 1, CLAUDE, false), own], 999);
        assert_eq!(find(&g, "claude").procs.len(), 2);
    }

    #[test]
    fn vram_and_shared_gpu_memory_add_up_per_app() {
        let mut a = proc(10, 1, r"C:\Users\me\AppData\Local\Programs\Ollama\lib\ollama\llama-server.exe", false);
        a.vram_bytes = 7_000_000_000;
        a.gpu_shared_bytes = 2_000_000_000;
        let mut b = proc(11, 10, r"C:\Users\me\AppData\Local\Programs\Ollama\lib\ollama\llama-server.exe", false);
        b.vram_bytes = 3_000_000_000;
        b.gpu_shared_bytes = 500_000_000;
        let mut c = proc(12, 1, OPERA, false);
        c.vram_bytes = 50_000_000;
        let g = group_processes(vec![a, b, c], 999);
        let ollama = find(&g, "ollama");
        assert_eq!(ollama.vram_bytes, 10_000_000_000);
        assert_eq!(ollama.gpu_shared_bytes, 2_500_000_000);
        assert_eq!(ollama.procs.iter().find(|p| p.pid == 10).unwrap().vram_bytes, 7_000_000_000);
        assert_eq!(ollama.procs.iter().find(|p| p.pid == 11).unwrap().gpu_shared_bytes, 500_000_000);
        assert_eq!(find(&g, "opera").vram_bytes, 50_000_000);
    }

    #[test]
    fn totals_and_order() {
        let mut big = proc(3, 1, OPERA, false);
        big.mem_bytes = 5000;
        big.cpu_pct = 2.5;
        let mut big2 = proc(4, 3, OPERA, false);
        big2.mem_bytes = 1000;
        big2.cpu_pct = 1.5;
        let g = group_processes(vec![proc(2, 1, DISCORD, false), big, big2], 999);
        assert_eq!((g[0].key.as_str(), g[0].mem_bytes), ("opera", 6000));
        assert!((g[0].cpu_pct - 4.0).abs() < 0.001);
    }

    #[test]
    fn rates_come_from_two_totals_and_unknown_stays_unknown() {
        let two = Duration::from_secs(2);
        assert_eq!(rate(Some(100), Some(300), two), Some(100.0));
        assert_eq!(rate(None, Some(5_000_000), two), Some(0.0), "old totals are not a burst");
        assert_eq!(rate(Some(1), None, two), None);
        let (mut a, b) = (proc(2, 1, OPERA, false), proc(3, 2, OPERA, false));
        assert_eq!(group_processes(vec![a.clone(), b.clone()], 999)[0].net_rate, None);
        a.net_rate = Some(10.0);
        assert_eq!(group_processes(vec![a, b], 999)[0].net_rate, Some(10.0));
    }

    #[test]
    fn cpu_percent_is_a_share_of_the_whole_processor() {
        let sec = Duration::from_secs(1);
        assert!((cpu_percent(0, 10_000_000, sec, 4) - 25.0).abs() < 0.01);
        assert_eq!(cpu_percent(500, 100, sec, 4), 0.0);
    }

    #[test]
    fn browser_pieces_are_recognized() {
        assert_eq!(piece_kind(r#""C:\x y\opera.exe" --type=renderer --lang=en"#), PieceKind::Page);
        assert_eq!(piece_kind("opera.exe --type=renderer --extension-process"), PieceKind::Extension);
        assert_eq!(piece_kind("opera.exe --type=gpu-process"), PieceKind::Graphics);
        let sound = "opera.exe --type=utility --utility-sub-type=audio.mojom.AudioService";
        assert_eq!(piece_kind(sound).label(), Some("Sound"));
        assert_eq!(piece_kind("notepad.exe https://x.y/?a--type=renderer"), PieceKind::Plain);
    }

    #[test]
    fn the_process_that_started_the_pieces_is_the_main_one() {
        let mut tab = proc(20, 10, OPERA, false);
        tab.kind = PieceKind::Page;
        tab.mem_bytes = 9999;
        let g = group_processes(vec![tab, proc(10, 1, OPERA, false)], 1);
        assert_eq!((g[0].procs[0].pid, g[0].procs[0].kind), (10, PieceKind::Main));
        assert_eq!(g[0].procs[1].kind, PieceKind::Page);
    }

    #[test]
    fn windowed_app_that_exits_politely_is_never_terminated() {
        use std::cell::Cell;
        let clock = Cell::new(Instant::now());
        let calls = Cell::new(0usize);
        let asked = Cell::new(0usize);
        let terminated = Cell::new(0usize);
        let outcome = close_app_with(
            true,
            || {
                let n = calls.get();
                calls.set(n + 1);
                if n == 0 {
                    let mut p = proc(10, 1, OPERA, false);
                    p.has_window = true;
                    Ok(vec![p])
                } else {
                    Ok(Vec::new())
                }
            },
            |pids| {
                asked.set(pids.len());
                pids.len()
            },
            |_, _| {
                terminated.set(terminated.get() + 1);
                true
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::Closed);
        assert_eq!(asked.get(), 1);
        assert_eq!(terminated.get(), 0);
    }

    #[test]
    fn windowed_app_that_hides_to_tray_ends_after_grace_period() {
        use std::cell::{Cell, RefCell};
        let start = Instant::now();
        let clock = Cell::new(start);
        let killed = RefCell::new(Vec::new());
        let gone_once = Cell::new(false);
        let terminated = Cell::new(false);
        let outcome = close_app_with(
            true,
            || {
                if terminated.get() {
                    return Ok(Vec::new());
                }
                let mut p = proc(10, 1, OPERA, false);
                p.has_window = !gone_once.get();
                let mut helper = proc(11, 10, OPERA, false);
                helper.has_window = false;
                Ok(vec![p, helper])
            },
            |_| {
                gone_once.set(true);
                1
            },
            |pid, _| {
                killed.borrow_mut().push(pid);
                terminated.set(true);
                true
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::Closed);
        assert_eq!(*killed.borrow(), vec![10, 11]);
        assert!(clock.get().duration_since(start) >= BACKGROUND_GRACE);
        assert!(clock.get().duration_since(start) < BACKGROUND_GRACE + Duration::from_secs(1));
    }

    /// Opera, 2026-12-23: it asked something instead of closing, and End task gave up after 8 seconds.
    #[test]
    fn end_task_ends_an_app_that_does_not_close_by_itself() {
        use std::cell::{Cell, RefCell};
        for hung in [false, true] {
            let start = Instant::now();
            let clock = Cell::new(start);
            let members = RefCell::new(vec![
                ProcInfo { has_window: true, hung, ..proc(10, 1, OPERA, false) },
                proc(11, 10, OPERA, false),
            ]);
            let asked = Cell::new(false);
            let outcome = close_app_with(
                true,
                || Ok(members.borrow().clone()),
                |_| {
                    asked.set(true);
                    1
                },
                |pid, _| {
                    members.borrow_mut().retain(|p| p.pid != pid);
                    true
                },
                |d| clock.set(clock.get() + d),
                || clock.get(),
            );
            assert_eq!(outcome, CloseOutcome::Closed);
            assert_eq!(asked.get(), !hung, "a hanging app cannot answer");
            assert!(clock.get().duration_since(start) <= END_WINDOW_WAIT + Duration::from_secs(1));
        }
    }

    /// Opera, 2026-12-23: End task made it ask whether to close all tabs, then it was ended and "crashed".
    #[test]
    fn browsers_are_closed_without_a_question() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{WM_CLOSE, WM_ENDSESSION};
        for exe in ["opera.exe", "Chrome.exe", "msedge.exe", "firefox.exe"] {
            assert_eq!(win::close_message(exe), (WM_ENDSESSION, 1), "{exe}");
        }
        for exe in ["blender.exe", "notepad.exe", "Discord.exe"] {
            assert_eq!(win::close_message(exe), (WM_CLOSE, 0), "{exe}");
        }
    }

    /// Opens Edge with an empty profile of its own in a temporary folder and ends it for real.
    #[test]
    #[ignore = "opens a browser window"]
    fn live_browser_saves_its_tabs_and_leaves() {
        let edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        let profile = std::env::temp_dir().join(format!("tc-end-task-{}", std::process::id()));
        let mut child = std::process::Command::new(edge)
            .arg(format!("--user-data-dir={}", profile.display()))
            .args(["--no-first-run", "--no-default-browser-check", "--disable-sync", "--window-size=500,400"])
            .args(["about:blank", "data:text/html,<title>two</title>", "data:text/html,<title>three</title>"])
            .spawn()
            .expect("Edge");
        let main = child.id();
        std::thread::sleep(Duration::from_secs(8));
        let ours = || -> Vec<ProcInfo> {
            win::list_processes(&mut Known::default())
                .into_iter()
                .filter(|p| p.exe.eq_ignore_ascii_case("msedge.exe") && (p.pid == main || p.parent == main))
                .collect()
        };
        let before = ours();
        assert!(before.iter().any(|p| p.pid == main && p.has_window), "the test browser has no window");
        let killed = std::cell::Cell::new(0);
        let start = Instant::now();
        let outcome = close_app_with(
            true,
            || Ok(ours()),
            win::ask_windows_to_close,
            |pid, created| {
                killed.set(killed.get() + 1);
                win::terminate(pid, created)
            },
            std::thread::sleep,
            Instant::now,
        );
        let took = start.elapsed();
        let _ = child.wait();
        let prefs = std::fs::read_to_string(profile.join("Default").join("Preferences")).unwrap_or_default();
        let exit = prefs.split("\"exit_type\":\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("?").to_string();
        println!("{} pieces, {outcome:?} in {took:?}, ended by force: {}, exit_type: {exit}", before.len(), killed.get());
        std::thread::sleep(Duration::from_secs(1));
        let _ = std::fs::remove_dir_all(&profile);
        assert_eq!(outcome, CloseOutcome::Closed);
        assert_eq!(killed.get(), 0, "it had to be ended by force");
        assert_ne!(exit, "Crashed");
    }

    #[test]
    fn window_reappearing_resets_background_grace_timer() {
        use std::cell::Cell;
        let start = Instant::now();
        let clock = Cell::new(start);
        let terminated = Cell::new(0usize);
        let outcome = close_app_with(
            false,
            || {
                let elapsed = clock.get().duration_since(start);
                // Starts with a window, briefly hides it (1.0 s), then pops a Save dialog again before grace expires
                let mut p = proc(10, 1, OPERA, false);
                p.has_window = elapsed == Duration::ZERO || elapsed >= Duration::from_millis(1000);
                Ok(vec![p])
            },
            |_| 1,
            |_, _| {
                terminated.set(terminated.get() + 1);
                true
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::StillRunning(1));
        assert_eq!(terminated.get(), 0);
    }

    #[test]
    fn background_only_app_terminates_without_wm_close() {
        use std::cell::{Cell, RefCell};
        let clock = Cell::new(Instant::now());
        let asked = Cell::new(0usize);
        let members = RefCell::new(vec![proc(20, 1, DISCORD, false), proc(21, 20, DISCORD, false)]);
        let outcome = close_app_with(
            true,
            || Ok(members.borrow().clone()),
            |_| {
                asked.set(asked.get() + 1);
                0
            },
            |pid, _| {
                members.borrow_mut().retain(|p| p.pid != pid);
                true
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::Closed);
        assert_eq!(asked.get(), 0);
        assert!(members.borrow().is_empty());
    }

    #[test]
    fn terminate_all_catches_respawned_child_on_second_pass() {
        use std::cell::{Cell, RefCell};
        let clock = Cell::new(Instant::now());
        let members = RefCell::new(vec![proc(30, 1, DISCORD, false)]);
        let killed = RefCell::new(Vec::new());
        let respawned = Cell::new(false);
        let outcome = terminate_all_with(
            || Ok(members.borrow().clone()),
            |pid, _| {
                killed.borrow_mut().push(pid);
                members.borrow_mut().retain(|p| p.pid != pid);
                if pid == 30 && !respawned.get() {
                    respawned.set(true);
                    members.borrow_mut().push(proc(31, 1, DISCORD, false));
                }
                true
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::Closed);
        assert_eq!(*killed.borrow(), vec![30, 31]);
    }

    #[test]
    fn protected_app_is_refused_without_close_or_terminate() {
        use std::cell::Cell;
        let clock = Cell::new(Instant::now());
        let asked = Cell::new(0usize);
        let terminated = Cell::new(0usize);
        let outcome = close_app_with(
            true,
            || Err(CloseOutcome::Refused),
            |_| {
                asked.set(asked.get() + 1);
                0
            },
            |_, _| {
                terminated.set(terminated.get() + 1);
                false
            },
            |d| clock.set(clock.get() + d),
            || clock.get(),
        );
        assert_eq!(outcome, CloseOutcome::Refused);
        assert_eq!(asked.get(), 0);
        assert_eq!(terminated.get(), 0);
    }

    #[test]
    fn explorer_restart_checks_real_system_path_and_session() {
        let mut real = proc(100, 1, &canonical_explorer_path().to_string_lossy(), false);
        real.session = 1;
        assert!(is_explorer_process(&real));

        let mut service_session = real.clone();
        service_session.session = 0;
        assert!(!is_explorer_process(&service_session));

        let mut spoofed = proc(101, 1, r"C:\Users\me\Downloads\explorer.exe", false);
        spoofed.session = 1;
        assert!(!is_explorer_process(&spoofed));

        let groups = group_processes(vec![real, proc(200, 1, OPERA, false)], 999);
        assert!(has_restartable_explorer(find(&groups, WINDOWS_KEY)));
        assert!(!can_restart_app(find(&groups, WINDOWS_KEY)));
        assert!(can_restart_app(find(&groups, "opera")));
        assert!(!has_restartable_explorer(find(&groups, "opera")));
    }

    /// Uses a throwaway program started by this test, nothing else.
    #[cfg(windows)]
    #[test]
    fn force_close_only_ends_the_exact_process() {
        let mut child = std::process::Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let me = win::list_processes(&mut Known::default()).into_iter().find(|p| p.pid == pid).unwrap();
        assert!(me.is_console && me.created > 0 && me.mem_bytes > 0);
        assert!(me.kind == PieceKind::Plain);
        assert!(!win::terminate(pid, me.created + 1), "a different start time means a different program");
        assert!(child.try_wait().unwrap().is_none());
        assert!(win::terminate(pid, me.created));
        child.wait().unwrap();
    }

    /// Read-only look at this PC: `cargo test live_app_list -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_app_list() {
        let mut s = AppSampler::new(None);
        let t = Instant::now();
        s.sample();
        let first = t.elapsed();
        std::thread::sleep(Duration::from_secs(1));
        let t = Instant::now();
        let (groups, totals) = s.sample();
        println!("{totals:?}");
        let sum: u64 = groups.iter().map(|g| g.vram_bytes).sum();
        println!("VRAM of all rows: {} MB, card: {:?} MB", sum >> 20, s.usage.read().gpu_card_used.map(|b| b >> 20));
        println!("first sample {first:?}, next {:?}", t.elapsed());
        if let Ok(file) = std::env::var("TC_ICON_SHEET") {
            let shown: Vec<_> = groups.iter().filter(|g| !g.background).collect();
            let mut sheet = image::RgbaImage::from_pixel(8 * 64, shown.len().div_ceil(8) as u32 * 64, image::Rgba([24, 24, 36, 255]));
            for (i, g) in shown.iter().enumerate() {
                println!("icon row {} col {}: {}", i / 8 + 1, i % 8 + 1, g.name);
                if let Some(icon) = &g.icon {
                    let img = image::RgbaImage::from_raw(icon.size as u32, icon.size as u32, icon.rgba.clone()).unwrap();
                    image::imageops::overlay(&mut sheet, &img, (i % 8 * 64 + 8) as i64, (i / 8 * 64 + 8) as i64);
                }
            }
            sheet.save(file).unwrap();
        }
        for g in &groups {
            println!(
                "{:8.0} MB vram{:6.0} cpu{:5.1}% gpu{:5.1}% x{:<3} close={:5} bg={:5} icon={:5} {} [{}]",
                g.mem_bytes as f64 / 1048576.0, g.vram_bytes as f64 / 1048576.0, g.cpu_pct, g.gpu_pct, g.procs.len(), g.can_close, g.background, g.icon.is_some(), g.name, g.key
            );
            let mut kinds: std::collections::BTreeMap<&str, usize> = Default::default();
            g.procs.iter().filter_map(|p| p.kind.label()).for_each(|k| *kinds.entry(k).or_default() += 1);
            if !kinds.is_empty() {
                println!("             pieces: {kinds:?}");
            }
        }
    }
}
