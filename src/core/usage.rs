//! Disk, network and graphics-card use per process, plus totals for the whole PC.
//!
//! - Graphics: Windows performance counters ("GPU Engine"), the source Task Manager uses.
//! - Disk: the kernel's own per-process disk counters (administrator only).
//! - Network: a live event feed from the Windows network driver (administrator only). It stops by
//!   itself a few seconds after nobody reads it.
//!
//! Anything Windows refuses to tell is `None`, never a made-up zero.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Load of each part of the graphics card a process uses: (part, percent).
pub type EngineLoad = Vec<(Arc<str>, f32)>;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PcTotals {
    pub cpu_pct: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    /// Used by Windows itself and its drivers, outside any program.
    pub mem_windows: u64,
    /// How busy the busiest disk is.
    pub disk_pct: Option<f32>,
    pub net_rate: Option<f64>,
    pub gpu_pct: Option<f32>,
}

/// The busiest part of the graphics card, after adding up everybody who uses the same part.
pub fn busiest_engine<'a>(loads: impl Iterator<Item = &'a (Arc<str>, f32)>) -> f32 {
    let mut sums: HashMap<&str, f32> = HashMap::new();
    for (engine, pct) in loads {
        *sums.entry(engine).or_default() += pct;
    }
    sums.into_values().fold(0.0, f32::max).min(100.0)
}

/// "pid_12_luid_0x0_0xC85A_phys_0_eng_3_engtype_3D" -> (12, "luid_0x0_0xC85A_phys_0_eng_3_engtype_3D")
pub fn split_engine(instance: &str) -> Option<(u32, &str)> {
    let (pid, engine) = instance.strip_prefix("pid_")?.split_once('_')?;
    Some((pid.parse().ok()?, engine))
}

/// Process and size of one network event; `None` for traffic that never leaves this PC.
fn parse_net_event(id: u16, data: &[u8]) -> Option<(u32, u64)> {
    let addr_len = match id {
        10 | 11 | 42 | 43 => 4,  // TCP and UDP over IPv4, sent and received
        26 | 27 | 58 | 59 => 16, // the same over IPv6
        _ => return None,
    };
    let word = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let (pid, size) = (word(0)?, word(4)?);
    let to = data.get(8..8 + addr_len)?;
    let from = data.get(8 + addr_len..8 + 2 * addr_len)?;
    let loopback = to == from || (addr_len == 4 && (to[0] == 127 || from[0] == 127));
    (!loopback && pid != u32::MAX).then_some((pid, size as u64))
}

const THREAD_SIZE: usize = 0x88;
const THREADS_AT: usize = 0x100;

/// Walks the kernel's process list: pid -> bytes read and written on disks since it started.
fn parse_disk_totals(buf: &[u8]) -> HashMap<u32, u64> {
    let read = |at: usize, n: usize| -> Option<u64> {
        let mut raw = [0u8; 8];
        raw[..n].copy_from_slice(buf.get(at..at + n)?);
        Some(u64::from_le_bytes(raw))
    };
    let mut out = HashMap::new();
    let mut at = 0usize;
    while let (Some(next), Some(threads), Some(pid)) = (read(at, 4), read(at + 4, 4), read(at + 0x50, 8)) {
        let disk = at + THREADS_AT + threads as usize * THREAD_SIZE;
        // Never read past this process into the next one
        if next == 0 || disk + 16 <= at + next as usize {
            if let (Some(r), Some(w)) = (read(disk, 8), read(disk + 8, 8)) {
                out.insert(pid as u32, r.saturating_add(w));
            }
        }
        if next == 0 {
            break;
        }
        at += next as usize;
    }
    out
}

pub struct Reading {
    /// Bytes since each process started; `None` without administrator rights.
    pub disk: Option<HashMap<u32, u64>>,
    /// Bytes since the feed started; `None` while the feed is not running.
    pub net: Option<HashMap<u32, u64>>,
    pub gpu: Option<HashMap<u32, EngineLoad>>,
    /// "Local Usage" per process: too low for browsers and CUDA programs, see `share_vram`.
    pub gpu_vram: Option<HashMap<u32, u64>>,
    /// "Dedicated Usage" per process: far too high for the desktop (dwm).
    pub gpu_dedicated: Option<HashMap<u32, u64>>,
    /// VRAM in use on the whole card.
    pub gpu_card_used: Option<u64>,
    /// Resident shared GPU memory in bytes per process.
    pub gpu_shared: Option<HashMap<u32, u64>>,
    /// Programs that use the card only for computing (AI engines).
    pub gpu_compute: HashSet<u32>,
    pub disk_pct: Option<f32>,
    pub cpu_pct: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

#[cfg(windows)]
pub use win::{Pdh, UsageReader, stop_network};

pub const GPU_ENGINES: &str = r"\GPU Engine(*)\Utilization Percentage";
pub const GPU_VRAM_LOCAL: &str = r"\GPU Process Memory(*)\Local Usage";
pub const GPU_VRAM_SHARED: &str = r"\GPU Process Memory(*)\Non Local Usage";

pub const GPU_DEDICATED: &str = r"\GPU Process Memory(*)\Dedicated Usage";
pub const GPU_ADAPTER_VRAM: &str = r"\GPU Adapter Memory(*)\Dedicated Usage";

/// VRAM per program, adding up to no more than the card really uses.
///
/// "Local Usage" misses most of what a browser or a CUDA program holds. "Dedicated Usage" has it, but the
/// desktop (dwm) also counts the windows of all other programs there. So: everybody's dedicated memory,
/// scaled back when shared pieces are counted twice, and the desktop gets at most what is left.
pub(crate) fn share_vram(
    local: &HashMap<u32, u64>,
    dedicated: &HashMap<u32, u64>,
    desktop: &HashSet<u32>,
    card_used: u64,
) -> HashMap<u32, u64> {
    let programs: HashSet<u32> = local.keys().chain(dedicated.keys()).copied().filter(|p| !desktop.contains(p)).collect();
    let of = |m: &HashMap<u32, u64>, pid: u32| m.get(&pid).copied().unwrap_or(0);
    let sure: u64 = programs.iter().map(|p| of(local, *p)).sum();
    let extra: u64 = programs.iter().map(|p| of(dedicated, *p).saturating_sub(of(local, *p))).sum();
    let part = if extra == 0 { 0.0 } else { (card_used.saturating_sub(sure) as f64 / extra as f64).min(1.0) };
    let mut out: HashMap<u32, u64> = programs
        .into_iter()
        .map(|p| {
            let base = of(local, p);
            (p, base + (of(dedicated, p).saturating_sub(base) as f64 * part) as u64)
        })
        .collect();
    let mut left = card_used.saturating_sub(out.values().sum());
    for p in desktop {
        let own = of(local, *p).min(left);
        left -= own;
        out.insert(*p, own);
    }
    out
}

/// Sums PDH `pid_<N>_...` byte counters per process, ignoring totals and invalid readings.
pub(crate) fn parse_pid_bytes(values: &[(String, f64)]) -> HashMap<u32, u64> {
    let mut out = HashMap::new();
    for (instance, bytes) in values {
        if !bytes.is_finite() || *bytes <= 0.0 {
            continue;
        }
        let Some((pid, _)) = split_engine(instance) else { continue };
        let entry = out.entry(pid).or_insert(0u64);
        *entry = entry.saturating_add(bytes.round() as u64);
    }
    out
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::core::hardware::nvidia::NvidiaMonitor;
    use crate::core::logger;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Diagnostics::Etw::*;
    use windows_sys::Win32::System::Performance::*;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    use windows_sys::core::GUID;

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtQuerySystemInformation(class: i32, buf: *mut core::ffi::c_void, len: u32, needed: *mut u32) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// `class` 148 is the full list with disk counters; it needs administrator rights.
    pub(super) fn system_processes(class: i32) -> Option<Vec<u8>> {
        const TOO_SMALL: i32 = 0xC000_0004u32 as i32;
        let mut len = 1u32 << 20;
        for _ in 0..6 {
            let mut buf = vec![0u8; len as usize];
            let mut needed = 0u32;
            let status = unsafe { NtQuerySystemInformation(class, buf.as_mut_ptr().cast(), len, &mut needed) };
            if status == 0 {
                return Some(buf);
            }
            if status != TOO_SMALL {
                return None;
            }
            len = needed.max(len) + (256 << 10); // programs may start in between
        }
        None
    }

    /// A set of Windows performance counters that are measured together.
    pub struct Pdh(isize);

    impl Pdh {
        pub fn open() -> Option<Self> {
            let mut query = 0;
            (unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) } == 0).then_some(Self(query))
        }

        /// 0 when this PC does not have the counter.
        pub fn add(&self, path: &str) -> isize {
            let mut counter = 0;
            let ok = unsafe { PdhAddEnglishCounterW(self.0, wide(path).as_ptr(), 0, &mut counter) } == 0;
            if ok { counter } else { 0 }
        }

        pub fn collect(&self) {
            unsafe { PdhCollectQueryData(self.0) };
        }

        /// (instance name, value) for every instance of the counter.
        pub fn values(&self, counter: isize) -> Option<Vec<(String, f64)>> {
            if counter == 0 {
                return None;
            }
            const FORMAT: u32 = PDH_FMT_DOUBLE | 0x8000; // PDH_FMT_NOCAP100: no limit at 100
            let (mut bytes, mut count) = (0u32, 0u32);
            unsafe {
                let first = PdhGetFormattedCounterArrayW(counter, FORMAT, &mut bytes, &mut count, std::ptr::null_mut());
                if first != PDH_MORE_DATA {
                    return None;
                }
                // u64 storage keeps the structures aligned; the names live in the same block
                let mut buf = vec![0u64; bytes as usize / 8 + 1];
                let items = buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
                if PdhGetFormattedCounterArrayW(counter, FORMAT, &mut bytes, &mut count, items) != 0 {
                    return None;
                }
                let mut out = Vec::with_capacity(count as usize);
                for item in std::slice::from_raw_parts(items, count as usize) {
                    // 0 and 1 mean the value is valid
                    if item.FmtValue.CStatus > 1 || item.szName.is_null() {
                        continue;
                    }
                    let len = (0..512).take_while(|i| *item.szName.add(*i) != 0).count();
                    let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
                    out.push((name, item.FmtValue.Anonymous.doubleValue));
                }
                Some(out)
            }
        }
    }

    impl Drop for Pdh {
        fn drop(&mut self) {
            unsafe { PdhCloseQuery(self.0) };
        }
    }

    /// Performance counters for the graphics card and the disks.
    struct Counters {
        pdh: Pdh,
        gpu: isize,
        gpu_vram: isize,
        gpu_shared: isize,
        gpu_dedicated: isize,
        gpu_card: isize,
        disk_idle: isize,
    }

    impl Counters {
        fn open() -> Option<Self> {
            let pdh = Pdh::open()?;
            let gpu = pdh.add(GPU_ENGINES);
            let gpu_vram = pdh.add(GPU_VRAM_LOCAL);
            let gpu_shared = pdh.add(GPU_VRAM_SHARED);
            let gpu_dedicated = pdh.add(GPU_DEDICATED);
            let gpu_card = pdh.add(GPU_ADAPTER_VRAM);
            let disk_idle = pdh.add(r"\PhysicalDisk(*)\% Idle Time");
            pdh.collect();
            Some(Self { pdh, gpu, gpu_vram, gpu_shared, gpu_dedicated, gpu_card, disk_idle })
        }
    }

    #[derive(Default)]
    struct NetShared {
        bytes: Mutex<HashMap<u32, u64>>,
        running: AtomicBool,
        last_read_ms: AtomicU64,
    }

    fn now_ms() -> u64 {
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_millis() as u64
    }

    /// Microsoft-Windows-Kernel-Network
    const NET_PROVIDER: GUID = GUID::from_u128(0x7DD42A49_5329_4832_8DFD_43D979153A88);
    const NET_IDLE_MS: u64 = 10_000;

    /// Session settings with room for the name behind them, as Windows requires.
    fn session_properties() -> Vec<u64> {
        let size = std::mem::size_of::<EVENT_TRACE_PROPERTIES>();
        let mut buf = vec![0u64; (size + 512) / 8 + 1];
        let p = unsafe { &mut *buf.as_mut_ptr().cast::<EVENT_TRACE_PROPERTIES>() };
        p.Wnode.BufferSize = (size + 512) as u32;
        p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        p.Wnode.ClientContext = 1;
        p.BufferSize = 64; // KB
        p.MinimumBuffers = 4;
        p.MaximumBuffers = 32;
        p.FlushTimer = 1;
        p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        p.LoggerNameOffset = size as u32;
        buf
    }

    /// Ends the network feed. Harmless when it is not running.
    pub fn stop_network(session: &str) {
        let name = wide(session);
        let mut props = session_properties();
        unsafe {
            ControlTraceW(CONTROLTRACE_HANDLE { Value: 0 }, name.as_ptr(), props.as_mut_ptr().cast(), EVENT_TRACE_CONTROL_STOP);
        }
    }

    unsafe extern "system" fn on_event(record: *mut EVENT_RECORD) {
        let r = unsafe { &*record };
        let shared = unsafe { &*(r.UserContext as *const NetShared) };
        if r.UserData.is_null() {
            return;
        }
        let data = unsafe { std::slice::from_raw_parts(r.UserData as *const u8, r.UserDataLength as usize) };
        if let Some((pid, size)) = parse_net_event(r.EventHeader.EventDescriptor.Id, data) {
            if let Ok(mut b) = shared.bytes.lock() {
                *b.entry(pid).or_default() += size;
            }
        }
    }

    unsafe extern "system" fn on_buffer(log: *mut EVENT_TRACE_LOGFILEW) -> u32 {
        let shared = unsafe { &*((*log).Context as *const NetShared) };
        (now_ms().saturating_sub(shared.last_read_ms.load(Ordering::Relaxed)) < NET_IDLE_MS) as u32
    }

    /// Runs the feed until it is stopped or nobody reads it any more.
    fn run_network(session: &str, shared: &Arc<NetShared>) -> Result<(), String> {
        stop_network(session); // left over if the program was ended by force
        let mut name = wide(session);
        let mut props = session_properties();
        let started = Instant::now();
        unsafe {
            let mut handle = CONTROLTRACE_HANDLE { Value: 0 };
            let err = StartTraceW(&mut handle, name.as_ptr(), props.as_mut_ptr().cast());
            if err != 0 {
                return Err(format!("StartTrace error {err}"));
            }
            // 0x10 = IPv4, 0x20 = IPv6
            let err = EnableTraceEx2(handle, &NET_PROVIDER, EVENT_CONTROL_CODE_ENABLE_PROVIDER, 4, 0x30, 0, 0, std::ptr::null());
            if err != 0 {
                stop_network(session);
                return Err(format!("EnableTrace error {err}"));
            }
            let mut log: EVENT_TRACE_LOGFILEW = std::mem::zeroed();
            log.LoggerName = name.as_mut_ptr();
            log.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
            log.Anonymous2.EventRecordCallback = Some(on_event);
            log.BufferCallback = Some(on_buffer);
            log.Context = Arc::as_ptr(shared) as *mut core::ffi::c_void;
            let trace = OpenTraceW(&mut log);
            if trace.Value == u64::MAX {
                let err = std::io::Error::last_os_error();
                stop_network(session);
                return Err(format!("OpenTrace: {err}"));
            }
            shared.running.store(true, Ordering::SeqCst);
            logger::info("usage", "Network use per app: feed started");
            let err = ProcessTrace(&trace, 1, std::ptr::null(), std::ptr::null()); // returns when the feed ends
            shared.running.store(false, Ordering::SeqCst);
            CloseTrace(trace);
            stop_network(session);
            if started.elapsed() < Duration::from_secs(2) {
                return Err(format!("the feed ended at once (code {err})"));
            }
        }
        Ok(())
    }

    pub struct UsageReader {
        session: Option<&'static str>,
        net: Arc<NetShared>,
        net_thread: Option<std::thread::JoinHandle<()>>,
        counters: Option<Counters>,
        prev_times: Option<(u64, u64)>,
        engines: HashSet<Arc<str>>,
        nvidia: Option<NvidiaMonitor>,
        logged: bool,
    }

    impl UsageReader {
        /// Without a `session` name the network feed stays off.
        pub fn new(session: Option<&'static str>) -> Self {
            Self {
                session,
                net: Arc::default(),
                net_thread: None,
                counters: Counters::open(),
                prev_times: None,
                engines: HashSet::new(),
                nvidia: NvidiaMonitor::open().ok(),
                logged: false,
            }
        }

        fn read_network(&mut self) -> Option<HashMap<u32, u64>> {
            let session = self.session?;
            self.net.last_read_ms.store(now_ms(), Ordering::Relaxed);
            if self.net_thread.as_ref().is_none_or(|t| t.is_finished()) {
                let shared = Arc::clone(&self.net);
                let run = move || {
                    if let Err(e) = run_network(session, &shared) {
                        logger::warn("usage", format!("Network use per app is not available: {e}"));
                        std::thread::sleep(Duration::from_secs(60)); // retry calmly, not on every sample
                    }
                };
                self.net_thread = std::thread::Builder::new().name("tc-network".into()).spawn(run).ok();
            }
            if !self.net.running.load(Ordering::SeqCst) {
                return None;
            }
            self.net.bytes.lock().ok().map(|b| b.clone())
        }

        /// Forgets processes that ended, so a reused number starts clean.
        pub fn keep_only(&self, live: &HashSet<u32>) {
            if let Ok(mut b) = self.net.bytes.lock() {
                b.retain(|pid, _| live.contains(pid));
            }
        }

        fn read_gpu(&mut self) -> Option<HashMap<u32, EngineLoad>> {
            let values = self.counters.as_ref().and_then(|c| c.pdh.values(c.gpu))?;
            let mut out: HashMap<u32, EngineLoad> = HashMap::new();
            for (instance, pct) in values {
                if pct < 0.01 {
                    continue;
                }
                let Some((pid, engine)) = split_engine(&instance) else { continue };
                let engine = match self.engines.get(engine) {
                    Some(e) => Arc::clone(e),
                    None => {
                        let e: Arc<str> = engine.into();
                        self.engines.insert(Arc::clone(&e));
                        e
                    }
                };
                out.entry(pid).or_default().push((engine, pct as f32));
            }
            Some(out)
        }

        fn read_cpu(&mut self) -> f32 {
            let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut idle, mut kernel, mut user) = (zero, zero, zero);
            if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
                return 0.0;
            }
            let t = |f: &FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
            let (idle, all) = (t(&idle), t(&kernel) + t(&user)); // kernel time includes idle time
            let Some((idle0, all0)) = self.prev_times.replace((idle, all)) else { return 0.0 };
            let span = all.saturating_sub(all0);
            if span == 0 {
                return 0.0;
            }
            (100.0 - idle.saturating_sub(idle0) as f64 * 100.0 / span as f64).clamp(0.0, 100.0) as f32
        }

        pub fn read(&mut self) -> Reading {
            if let Some(c) = &self.counters {
                c.pdh.collect();
            }
            let disk_pct = self.counters.as_ref().and_then(|c| c.pdh.values(c.disk_idle)).map(|v| {
                let idle = v.iter().filter(|(n, _)| n != "_Total").map(|(_, p)| *p).fold(100.0, f64::min);
                (100.0 - idle).clamp(0.0, 100.0) as f32
            });
            let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
            mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            unsafe { GlobalMemoryStatusEx(&mut mem) };
            let per_pid = |counter: fn(&Counters) -> isize| {
                self.counters.as_ref().and_then(|c| c.pdh.values(counter(c))).map(|v| parse_pid_bytes(&v))
            };
            let gpu_vram = per_pid(|c| c.gpu_vram);
            let gpu_dedicated = per_pid(|c| c.gpu_dedicated);
            let gpu_shared = per_pid(|c| c.gpu_shared);
            let gpu_compute = self.nvidia.as_ref().and_then(|n| n.compute_only()).unwrap_or_default();
            let card = self.counters.as_ref().and_then(|c| c.pdh.values(c.gpu_card));
            let gpu_card_used = card.map(|v| v.iter().map(|(_, b)| *b).fold(0.0, f64::max) as u64);
            let r = Reading {
                disk: system_processes(148).map(|b| parse_disk_totals(&b)),
                net: self.read_network(),
                gpu: self.read_gpu(),
                gpu_vram,
                gpu_dedicated,
                gpu_card_used,
                gpu_shared,
                gpu_compute,
                disk_pct,
                cpu_pct: self.read_cpu(),
                mem_used: mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys),
                mem_total: mem.ullTotalPhys,
            };
            if !std::mem::replace(&mut self.logged, true) {
                let gpu = self.counters.as_ref().is_some_and(|c| c.gpu != 0);
                let vram = self.counters.as_ref().is_some_and(|c| c.gpu_vram != 0);
                logger::info("usage", format!("Per-app figures available: disk={} graphics={gpu} vram={vram}", r.disk.is_some()));
            }
            r
        }
    }

    impl Drop for UsageReader {
        fn drop(&mut self) {
            if let (Some(session), true) = (self.session, self.net.running.load(Ordering::SeqCst)) {
                stop_network(session);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn stop_network(_: &str) {}

#[cfg(not(windows))]
pub struct UsageReader;

#[cfg(not(windows))]
impl UsageReader {
    pub fn new(_: Option<&'static str>) -> Self { Self }
    pub fn keep_only(&self, _: &std::collections::HashSet<u32>) {}
    pub fn read(&mut self) -> Reading {
        Reading {
            disk: None,
            net: None,
            gpu: None,
            gpu_vram: None,
            gpu_dedicated: None,
            gpu_card_used: None,
            gpu_shared: None,
            gpu_compute: HashSet::new(),
            disk_pct: None,
            cpu_pct: 0.0,
            mem_used: 0,
            mem_total: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pid_memory_counters_sum_per_process_and_ignore_invalid() {
        let rows = vec![
            ("pid_42_luid_0x0_0x1_phys_0".into(), 1024.4),
            ("pid_42_luid_0x0_0x2_phys_0".into(), 2048.6),
            ("pid_7_luid_0x0_0x1_phys_0".into(), 512.0),
            ("pid_9_luid_0x0_0x1_phys_0".into(), 0.0),
            ("pid_10_luid_0x0_0x1_phys_0".into(), -5.0),
            ("pid_11_luid_0x0_0x1_phys_0".into(), f64::NAN),
            ("pid_12_luid_0x0_0x1_phys_0".into(), f64::INFINITY),
            ("_Total".into(), 99999.0),
            ("bad_name".into(), 500.0),
        ];
        assert_eq!(parse_pid_bytes(&rows), HashMap::from([(42, 3073), (7, 512)]));
    }

    /// Measured in MB on 2026-12-23: 4.4 GB of Opera was shown as 48 MB, the rest as "Driver, Windows and display".
    #[test]
    fn vram_per_program_adds_up_to_the_card() {
        const DWM: u32 = 9;
        let local = HashMap::from([(1, 48), (2, 4372), (DWM, 1027), (4, 2084)]);
        let dedicated = HashMap::from([(1, 4506), (2, 4372), (3, 1029), (DWM, 7158), (4, 2496)]);
        let v = share_vram(&local, &dedicated, &HashSet::from([DWM]), 12800);
        assert_eq!((v[&1], v[&2], v[&3], v[&4]), (4506, 4372, 1029, 2496));
        assert_eq!(v[&DWM], 397, "the desktop gets only what is left, not everybody's windows again");

        // Shared pieces counted twice: scaled back, but never below what is surely there
        let v = share_vram(&HashMap::from([(1, 100), (2, 500)]), &HashMap::from([(1, 1100), (2, 1500)]), &HashSet::new(), 1600);
        assert_eq!(v, HashMap::from([(1, 600), (2, 1000)]));
        let v = share_vram(&HashMap::from([(1, 100)]), &HashMap::from([(1, 900)]), &HashSet::new(), 50);
        assert_eq!(v[&1], 100);
    }

    #[test]
    fn graphics_use_is_the_busiest_engine_not_the_sum_of_all() {
        let name = "pid_12_luid_0x0_0xC8_phys_0_eng_3_engtype_3D";
        assert_eq!(split_engine(name), Some((12, "luid_0x0_0xC8_phys_0_eng_3_engtype_3D")));
        assert_eq!(split_engine("_Total"), None);
        let (a, b): (Arc<str>, Arc<str>) = ("3D".into(), "Video".into());
        let loads = [(a.clone(), 10.0), (b, 25.0), (a, 20.0)];
        assert_eq!(busiest_engine(loads.iter()), 30.0);
        assert_eq!(busiest_engine([].iter()), 0.0);
    }

    #[test]
    fn network_events_count_only_real_traffic() {
        let event = |pid: u32, size: u32, to: &[u8], from: &[u8]| {
            [&pid.to_le_bytes()[..], &size.to_le_bytes()[..], to, from, &[0u8; 4][..]].concat()
        };
        let lan = event(7, 1500, &[1, 1, 1, 1], &[192, 168, 1, 5]);
        assert_eq!(parse_net_event(11, &lan), Some((7, 1500)));
        assert_eq!(parse_net_event(12, &lan), None, "connection events carry no traffic");
        assert_eq!(parse_net_event(10, &event(7, 99, &[127, 0, 0, 1], &[127, 0, 0, 1])), None);
        let (v6a, v6b) = ([1u8; 16], [2u8; 16]);
        assert_eq!(parse_net_event(58, &event(9, 42, &v6a, &v6b)), Some((9, 42)));
        assert_eq!(parse_net_event(58, &event(9, 42, &v6a, &v6a)), None);
        assert_eq!(parse_net_event(10, &lan[..10]), None, "cut-off event");
    }

    #[test]
    fn disk_counters_are_read_after_the_threads() {
        let entry = |pid: u64, threads: usize, read: u64, written: u64, last: bool| {
            let mut e = vec![0u8; THREADS_AT + threads * THREAD_SIZE + 64];
            if !last {
                let len = e.len() as u32;
                e[..4].copy_from_slice(&len.to_le_bytes());
            }
            e[4..8].copy_from_slice(&(threads as u32).to_le_bytes());
            e[0x50..0x58].copy_from_slice(&pid.to_le_bytes());
            let at = THREADS_AT + threads * THREAD_SIZE;
            e[at..at + 8].copy_from_slice(&read.to_le_bytes());
            e[at + 8..at + 16].copy_from_slice(&written.to_le_bytes());
            e
        };
        let buf = [entry(4, 3, 100, 5, false), entry(88, 1, 7, 1, true)].concat();
        assert_eq!(parse_disk_totals(&buf), HashMap::from([(4, 105), (88, 8)]));
        assert!(parse_disk_totals(&[0u8; 10]).is_empty());
    }

    /// Windows gives the same list without disk counters to everybody: checks the entry layout for real.
    #[cfg(windows)]
    #[test]
    fn kernel_process_list_has_the_expected_layout() {
        let buf = win::system_processes(5).unwrap();
        let me = std::process::id() as u64;
        let (mut at, mut found) = (0usize, false);
        loop {
            let next = u32::from_le_bytes(buf[at..at + 4].try_into().unwrap()) as usize;
            found |= u64::from_le_bytes(buf[at + 0x50..at + 0x58].try_into().unwrap()) == me;
            if next == 0 {
                break;
            }
            at += next;
        }
        assert!(found);
    }
}
