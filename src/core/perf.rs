//! Live figures for the Performance tab: processor, memory, disks, network connections, graphics card.
//! One background thread measures once a second while the window is visible. It only reads; fans and
//! lights are never touched from here.

use std::sync::Arc;

pub const SECONDS: usize = 60;
const MB: f64 = 1024.0 * 1024.0;

/// What does not change while the window is open.
#[derive(Debug, Clone, Default)]
pub struct Details {
    pub cpu_name: String,
    pub cpu_base_ghz: f32,
    pub cpu_sockets: usize,
    pub cpu_cores: usize,
    pub cpu_threads: usize,
    /// Bytes of L1, L2 and L3 cache.
    pub cpu_cache: [u64; 3],
    pub virtualization: bool,
    pub ram_sticks: usize,
    pub ram_speed: u32,
    pub ram_kind: String,
    pub ram_form: &'static str,
    pub gpu_driver: String,
    pub gpu_driver_date: String,
}

#[derive(Debug, Clone, Default)]
pub struct Cpu {
    pub pct: f32,
    pub ghz: Option<f32>,
    pub temp: Option<f32>,
    pub processes: u32,
    pub threads: u32,
    pub handles: u32,
    pub uptime_secs: u64,
}

/// Bytes.
#[derive(Debug, Clone, Default)]
pub struct Memory {
    pub used: u64,
    pub total: u64,
    pub committed: u64,
    pub commit_limit: u64,
    /// Recently used data, kept ready but given up as soon as a program needs the room.
    pub standby: u64,
    /// Waiting to be written to disk.
    pub modified: u64,
    pub free: u64,
    pub paged_pool: u64,
    pub nonpaged_pool: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Disk {
    pub number: u32,
    /// "C:", or several.
    pub letters: String,
    pub info: DiskInfo,
    pub active_pct: f32,
    pub read: f64,
    pub write: f64,
    pub response_ms: f64,
    pub temp: Option<f32>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub model: String,
    pub kind: &'static str,
    pub bytes: u64,
    /// Only built-in disks are asked for a temperature; USB sticks may not answer or wake up.
    built_in: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Net {
    pub index: u32,
    pub name: String,
    pub adapter: String,
    pub wireless: bool,
    pub link_bits: u64,
    pub ipv4: String,
    /// Bytes per second.
    pub sent: f64,
    pub received: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Gpu {
    pub name: String,
    pub pct: f32,
    pub engines: [f32; 4],
    pub dedicated: u64,
    pub dedicated_total: u64,
    pub shared: u64,
    pub shared_total: u64,
    pub temp: Option<f32>,
    pub power_w: Option<f32>,
}

/// Titles of `Gpu::engines`.
pub const ENGINES: [&str; 4] = ["3D", "Copy", "Video Encode", "Video Decode"];

#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub details: Arc<Details>,
    pub cpu: Cpu,
    pub memory: Memory,
    pub disks: Vec<Disk>,
    pub nets: Vec<Net>,
    pub gpu: Option<Gpu>,
}

/// "0 C: D:" -> (0, "C: D:")
fn split_disk(instance: &str) -> Option<(u32, String)> {
    let (number, letters) = instance.split_once(' ').unwrap_or((instance, ""));
    Some((number.parse().ok()?, letters.trim().to_string()))
}

/// Adds up every program per engine, then takes the busiest engine of each type.
fn engine_types<'a>(values: impl Iterator<Item = (&'a str, f64)>) -> [f32; 4] {
    let mut sums: std::collections::HashMap<&str, f64> = Default::default();
    for (instance, pct) in values {
        if let Some((_, engine)) = super::usage::split_engine(instance) {
            *sums.entry(engine).or_default() += pct;
        }
    }
    let mut out = [0.0f32; 4];
    for (engine, pct) in sums {
        let kind: String = engine.rsplit("engtype_").next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
        let at = match kind.to_ascii_lowercase().as_str() {
            "3d" => 0,
            "copy" => 1,
            k if k.starts_with("videoencode") => 2,
            k if k.starts_with("videodecode") => 3,
            _ => continue,
        };
        out[at] = out[at].max(pct.min(100.0) as f32);
    }
    out
}

/// The top of a chart that has no natural maximum: the next 1, 2 or 5 above the highest value.
pub fn nice_top(max: f64, least: f64) -> f64 {
    let max = max.max(least);
    let unit = 10f64.powf(max.log10().floor());
    [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * unit).find(|t| *t >= max * 0.999).unwrap_or(max)
}

pub fn gib(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (MB * 1024.0))
}

/// "4.5/16.0 GB"
pub fn gib_of(used: u64, total: u64) -> String {
    format!("{:.1}/{}", used as f64 / (MB * 1024.0), gib(total))
}

/// "11-28-2026" -> "28 Nov 2026"; anything else stays as it is.
fn readable_date(date: &str) -> String {
    chrono::NaiveDate::parse_from_str(date, "%m-%d-%Y").map_or(date.to_string(), |d| d.format("%-d %b %Y").to_string())
}

pub fn mib(bytes: u64) -> String {
    format!("{:.0} MB", bytes as f64 / MB)
}

#[cfg(all(windows, test))]
pub use win::Sampler;
#[cfg(windows)]
pub use win::start;

#[cfg(windows)]
mod win {
    use super::*;
    use crate::core::hardware::{nvidia::NvidiaMonitor, pawnio::PawnIo, win_sys};
    use crate::core::logger;
    use crate::core::usage::{GPU_ENGINES, Pdh};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Sender;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, GetUnicastIpAddressTable, MIB_IF_TABLE2, MIB_UNICASTIPADDRESS_TABLE,
    };
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};
    use windows_sys::Win32::System::SystemInformation::{GetLogicalProcessorInformationEx, GetTickCount64};
    use windows_sys::Win32::System::Threading::IsProcessorFeaturePresent;

    /// A disk opened without any right to read or change what is on it: only questions about the disk.
    struct DiskHandle(HANDLE);

    impl DiskHandle {
        fn open(number: u32) -> Option<Self> {
            let path: Vec<u16> = format!(r"\\.\PhysicalDrive{number}").encode_utf16().chain(Some(0)).collect();
            let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
            let h = unsafe { CreateFileW(path.as_ptr(), 0, share, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
            (h != INVALID_HANDLE_VALUE).then_some(Self(h))
        }

        fn ask(&self, code: u32, question: &[u32]) -> Option<Vec<u8>> {
            let mut out = vec![0u8; 1024];
            let mut got = 0u32;
            let ok = unsafe {
                DeviceIoControl(
                    self.0,
                    code,
                    question.as_ptr().cast(),
                    std::mem::size_of_val(question) as u32,
                    out.as_mut_ptr().cast(),
                    out.len() as u32,
                    &mut got,
                    std::ptr::null_mut(),
                )
            };
            (ok != 0).then(|| {
                out.truncate(got as usize);
                out
            })
        }

        /// IOCTL_STORAGE_QUERY_PROPERTY
        fn property(&self, id: u32) -> Option<Vec<u8>> {
            self.ask(0x002D_1400, &[id, 0, 0])
        }

        fn info(&self) -> DiskInfo {
            let mut info = DiskInfo { kind: "Disk", ..Default::default() };
            if let Some(d) = self.property(0).filter(|d| d.len() >= 32) {
                let u32_at = |at: usize| u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) as usize;
                let text = |at: usize| {
                    let raw = if at == 0 { &[][..] } else { d.get(at..).unwrap_or(&[]) };
                    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
                    String::from_utf8_lossy(&raw[..end]).trim().to_string()
                };
                info.model = format!("{} {}", text(u32_at(12)), text(u32_at(16))).trim().to_string();
                let spins = self.property(7).and_then(|p| p.get(8).copied()) == Some(1);
                (info.kind, info.built_in) = match u32_at(28) {
                    7 => ("Removable (USB)", false),
                    17 => ("SSD (NVMe)", true),
                    _ if spins => ("Hard disk", true),
                    11 => ("SSD (SATA)", true),
                    _ => ("Disk", false),
                };
            }
            // IOCTL_DISK_GET_DRIVE_GEOMETRY_EX
            if let Some(size) = self.ask(0x0007_00A0, &[]).and_then(|g| g.get(24..32).map(|b| b.try_into().unwrap())) {
                info.bytes = u64::from_le_bytes(size);
            }
            info
        }

        fn temperature(&self) -> Option<f32> {
            let d = self.property(52)?;
            let count = u16::from_le_bytes(d.get(12..14)?.try_into().ok()?);
            let celsius = i16::from_le_bytes(d.get(26..28)?.try_into().ok()?);
            (count > 0 && (1..=120).contains(&celsius)).then_some(celsius as f32)
        }
    }

    impl Drop for DiskHandle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    fn text(raw: &[u16]) -> String {
        String::from_utf16_lossy(&raw[..raw.iter().position(|c| *c == 0).unwrap_or(raw.len())])
    }

    fn ipv4_addresses() -> HashMap<u32, String> {
        const AF_INET: u16 = 2;
        let mut out = HashMap::new();
        let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = std::ptr::null_mut();
        unsafe {
            if GetUnicastIpAddressTable(AF_INET, &mut table) == 0 && !table.is_null() {
                let rows = std::ptr::addr_of!((*table).Table).cast();
                for row in std::slice::from_raw_parts::<windows_sys::Win32::NetworkManagement::IpHelper::MIB_UNICASTIPADDRESS_ROW>(
                    rows,
                    (*table).NumEntries as usize,
                ) {
                    let ip = std::net::Ipv4Addr::from(u32::from_be(row.Address.Ipv4.sin_addr.S_un.S_addr));
                    out.insert(row.InterfaceIndex, ip.to_string());
                }
                FreeMibTable(table.cast());
            }
        }
        out
    }

    /// Connected physical adapters with their byte totals in `sent` and `received`.
    fn connections() -> Vec<Net> {
        const ETHERNET: u32 = 6;
        const WIFI: u32 = 71;
        let ips = ipv4_addresses();
        let mut out = Vec::new();
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        unsafe {
            if GetIfTable2(&mut table) == 0 && !table.is_null() {
                let rows = std::ptr::addr_of!((*table).Table).cast();
                for row in std::slice::from_raw_parts::<windows_sys::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2>(
                    rows,
                    (*table).NumEntries as usize,
                ) {
                    // Bit 0: real hardware; bit 1: a filter layered on top of it
                    let flags = row.InterfaceAndOperStatusFlags._bitfield & 0b11;
                    if flags != 1 || row.OperStatus != 1 || !matches!(row.Type, ETHERNET | WIFI) {
                        continue;
                    }
                    out.push(Net {
                        index: row.InterfaceIndex,
                        name: text(&row.Alias),
                        adapter: text(&row.Description),
                        wireless: row.Type == WIFI,
                        link_bits: row.ReceiveLinkSpeed,
                        ipv4: ips.get(&row.InterfaceIndex).cloned().unwrap_or_default(),
                        sent: row.OutOctets as f64,
                        received: row.InOctets as f64,
                    });
                }
                FreeMibTable(table.cast());
            }
        }
        out.sort_by_key(|n| n.index);
        out
    }

    fn base_mhz() -> u32 {
        use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (mut mhz, mut size) = (0u32, 4u32);
        unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                wide(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0").as_ptr(),
                wide("~MHz").as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&mut mhz as *mut u32).cast(),
                &mut size,
            );
        }
        // Windows reports 3418 for a 3.4 GHz processor
        (mhz + 50) / 100 * 100
    }

    /// Sockets, cores and cache sizes.
    fn processor_layout() -> (usize, usize, [u64; 3]) {
        const ALL: i32 = 0xFFFF;
        let mut len = 0u32;
        unsafe { GetLogicalProcessorInformationEx(ALL, std::ptr::null_mut(), &mut len) };
        let mut buf = vec![0u64; len as usize / 8 + 1];
        let (mut sockets, mut cores, mut cache) = (0, 0, [0u64; 3]);
        if len == 0 || unsafe { GetLogicalProcessorInformationEx(ALL, buf.as_mut_ptr().cast(), &mut len) } == 0 {
            return (sockets, cores, cache);
        }
        let bytes: Vec<u8> = buf.iter().flat_map(|v| v.to_le_bytes()).take(len as usize).collect();
        let u32_at = |at: usize| bytes.get(at..at + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()));
        let mut at = 0;
        while at + 16 <= bytes.len() {
            match u32_at(at) {
                0 => cores += 1,
                2 => {
                    if let Some(sum) = cache.get_mut((bytes[at + 8] as usize).wrapping_sub(1)) {
                        *sum += u32_at(at + 12) as u64;
                    }
                }
                3 => sockets += 1,
                _ => {}
            }
            match u32_at(at + 4) as usize {
                0 => break,
                size => at += size,
            }
        }
        (sockets, cores, cache)
    }

    /// (name, own memory, shared memory) of the biggest real graphics card, as DirectX reports it.
    fn graphics_card() -> Option<(String, u64, u64)> {
        use std::ffi::c_void;
        type Obj = *mut *const [*const c_void; 16];
        const FACTORY1: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x770aae78_f26f_4dba_a829_253c83d1b387);
        let system = std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into());
        unsafe {
            let lib = libloading::Library::new(format!(r"{system}\System32\dxgi.dll")).ok()?;
            type Create = unsafe extern "system" fn(*const windows_sys::core::GUID, *mut Obj) -> i32;
            let create: libloading::Symbol<Create> = lib.get(b"CreateDXGIFactory1\0").ok()?;
            let mut factory: Obj = std::ptr::null_mut();
            if create(&FACTORY1, &mut factory) < 0 || factory.is_null() {
                return None;
            }
            type Enum = unsafe extern "system" fn(Obj, u32, *mut Obj) -> i32;
            type Desc = unsafe extern "system" fn(Obj, *mut [u64; 39]) -> i32;
            type Release = unsafe extern "system" fn(Obj) -> u32;
            let method = |o: Obj, i: usize| (**o)[i];
            let mut best: Option<(String, u64, u64)> = None;
            for i in 0..8 {
                let mut card: Obj = std::ptr::null_mut();
                if std::mem::transmute::<*const c_void, Enum>(method(factory, 12))(factory, i, &mut card) < 0 || card.is_null() {
                    break;
                }
                // Name: 256 bytes, four numbers, then the memory sizes at byte 272, 280 and 288; flags at 304
                let mut d = [0u64; 39];
                let ok = std::mem::transmute::<*const c_void, Desc>(method(card, 10))(card, &mut d) >= 0;
                std::mem::transmute::<*const c_void, Release>(method(card, 2))(card);
                let software = d[38] & 2 != 0;
                if ok && !software && best.as_ref().is_none_or(|b| d[34] > b.1) {
                    let name = std::slice::from_raw_parts(d.as_ptr().cast::<u16>(), 128);
                    best = Some((text(name), d[34], d[36]));
                }
            }
            std::mem::transmute::<*const c_void, Release>(method(factory, 2))(factory);
            best
        }
    }

    fn virtualization_on() -> bool {
        // While Windows' own hypervisor uses it, the first flag (PF_VIRT_FIRMWARE_ENABLED) reads as off
        #[cfg(target_arch = "x86_64")]
        #[allow(unused_unsafe)]
        let in_use = unsafe { std::arch::x86_64::__cpuid(1) }.ecx & (1 << 31) != 0;
        #[cfg(not(target_arch = "x86_64"))]
        let in_use = false;
        in_use || unsafe { IsProcessorFeaturePresent(21) } != 0
    }

    fn details() -> Details {
        let id = win_sys::read_system_identity();
        let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000";
        let driver = |v| win_sys::read_reg_string(class, v).unwrap_or_default();
        let (cpu_sockets, cpu_cores, cpu_cache) = processor_layout();
        Details {
            cpu_name: id.cpu_name.trim().to_string(),
            cpu_base_ghz: base_mhz() as f32 / 1000.0,
            cpu_sockets,
            cpu_cores,
            cpu_cache,
            virtualization: virtualization_on(),
            cpu_threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
            ram_sticks: id.ram_sticks.len(),
            ram_speed: id.ram_sticks.first().map_or(0, |s| s.speed_mts),
            ram_kind: id.ram_sticks.first().map_or(String::new(), |s| s.memory_type.clone()),
            ram_form: match id.ram_sticks.first() {
                Some(s) if s.is_sodimm => "SODIMM",
                Some(_) => "DIMM",
                None => "",
            },
            gpu_driver: driver("DriverVersion"),
            gpu_driver_date: readable_date(&driver("DriverDate")),
        }
    }

    pub struct Sampler {
        details: Arc<Details>,
        pdh: Option<Pdh>,
        /// cpu use, cpu speed %, cpu base MHz, disk idle, read, write, response, gpu engines, dedicated, shared,
        /// modified memory, free memory
        counters: [isize; 12],
        card: Option<(String, u64, u64)>,
        pawn: Option<PawnIo>,
        nvidia: Option<NvidiaMonitor>,
        disks: HashMap<u32, (DiskHandle, DiskInfo, Option<f32>)>,
        nets: HashMap<u32, (f64, f64)>,
        at: Instant,
        ticks: u32,
    }

    impl Sampler {
        pub fn new() -> Self {
            let pdh = Pdh::open();
            let counters = pdh.as_ref().map_or([0; 12], |p| {
                [
                    r"\Processor Information(*)\% Processor Time",
                    r"\Processor Information(*)\% Processor Performance",
                    r"\Processor Information(*)\Processor Frequency",
                    r"\PhysicalDisk(*)\% Idle Time",
                    r"\PhysicalDisk(*)\Disk Read Bytes/sec",
                    r"\PhysicalDisk(*)\Disk Write Bytes/sec",
                    r"\PhysicalDisk(*)\Avg. Disk sec/Transfer",
                    GPU_ENGINES,
                    r"\GPU Adapter Memory(*)\Dedicated Usage",
                    r"\GPU Adapter Memory(*)\Shared Usage",
                    r"\Memory\Modified Page List Bytes",
                    r"\Memory\Free & Zero Page List Bytes",
                ]
                .map(|path| p.add(path))
            });
            if let Some(p) = &pdh {
                p.collect();
            }
            // The processor's temperature needs administrator rights
            let pawn = PawnIo::open().ok().filter(|p| p.read_intel_package_temp_c().is_ok());
            let nvidia = NvidiaMonitor::open().ok();
            logger::info(
                "perf",
                format!("Performance sources: processor temperature={} nvidia={}", pawn.is_some(), nvidia.is_some()),
            );
            Self {
                details: Arc::new(details()),
                pdh,
                counters,
                card: graphics_card(),
                pawn,
                nvidia,
                disks: HashMap::new(),
                nets: HashMap::new(),
                at: Instant::now(),
                ticks: 0,
            }
        }

        fn values(&self, i: usize) -> Vec<(String, f64)> {
            self.pdh.as_ref().and_then(|p| p.values(self.counters[i])).unwrap_or_default()
        }

        fn read_disks(&mut self) -> Vec<Disk> {
            let [read, write, response] = [4, 5, 6].map(|i| self.values(i).into_iter().collect::<HashMap<_, _>>());
            let mut out: Vec<Disk> = Vec::new();
            for (instance, idle) in self.values(3) {
                let Some((number, letters)) = split_disk(&instance) else { continue };
                if !self.disks.contains_key(&number) {
                    let Some(h) = DiskHandle::open(number) else { continue };
                    let info = h.info();
                    self.disks.insert(number, (h, info, None));
                }
                let Some((handle, info, temp)) = self.disks.get_mut(&number) else { continue };
                if info.built_in && self.ticks % 5 == 0 {
                    *temp = handle.temperature();
                }
                let of = |m: &HashMap<String, f64>| m.get(&instance).copied().unwrap_or(0.0).max(0.0);
                out.push(Disk {
                    number,
                    letters,
                    info: info.clone(),
                    active_pct: (100.0 - idle).clamp(0.0, 100.0) as f32,
                    read: of(&read),
                    write: of(&write),
                    response_ms: of(&response) * 1000.0,
                    temp: *temp,
                });
            }
            // Let go of unplugged disks, so a new one with the same number is asked again
            self.disks.retain(|n, _| out.iter().any(|d| d.number == *n));
            out.sort_by_key(|d| d.number);
            out
        }

        fn read_nets(&mut self, seconds: f64) -> Vec<Net> {
            let mut nets = connections();
            let totals: HashMap<u32, (f64, f64)> = nets.iter().map(|n| (n.index, (n.sent, n.received))).collect();
            for n in &mut nets {
                let (sent, received) = self.nets.get(&n.index).copied().unwrap_or((n.sent, n.received));
                n.sent = (n.sent - sent).max(0.0) / seconds;
                n.received = (n.received - received).max(0.0) / seconds;
            }
            self.nets = totals;
            nets
        }

        fn read_gpu(&self) -> Option<Gpu> {
            let values = self.values(7);
            let engines = engine_types(values.iter().map(|(n, v)| (n.as_str(), *v)));
            // The adapter with the most memory in use is the real card, not Windows' software one
            let most = |i| self.values(i).into_iter().map(|(_, v)| v as u64).max().unwrap_or(0);
            let nv = self.nvidia.as_ref().and_then(|n| n.sample().ok());
            if nv.is_none() && values.is_empty() {
                return None;
            }
            let card = self.card.as_ref();
            let bytes = |mb: Option<f32>| mb.map(|m| (m as f64 * MB) as u64);
            Some(Gpu {
                name: nv.as_ref().map(|n| n.name.clone()).or(card.map(|c| c.0.clone())).unwrap_or("Graphics card".into()),
                pct: engines.iter().copied().fold(0.0, f32::max),
                engines,
                dedicated: most(8),
                dedicated_total: nv.as_ref().and_then(|n| bytes(n.vram_total_mb)).or(card.map(|c| c.1)).unwrap_or(0),
                shared: most(9),
                shared_total: card.map_or(0, |c| c.2),
                temp: nv.as_ref().and_then(|n| n.temp_c),
                power_w: nv.as_ref().and_then(|n| n.power_w),
            })
        }

        pub fn sample(&mut self) -> Snapshot {
            if let Some(p) = &self.pdh {
                p.collect();
            }
            let seconds = self.at.elapsed().as_secs_f64().max(0.05);
            self.at = Instant::now();
            let total = |i| self.values(i).into_iter().find(|(n, _)| n == "_Total").map(|(_, v)| v);
            let mut p: PERFORMANCE_INFORMATION = unsafe { std::mem::zeroed() };
            p.cb = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
            unsafe { K32GetPerformanceInfo(&mut p, p.cb) };
            let bytes = |pages: usize| (pages * p.PageSize) as u64;
            let cpu = Cpu {
                pct: total(0).unwrap_or(0.0).clamp(0.0, 100.0) as f32,
                ghz: total(1).zip(total(2)).map(|(pct, mhz)| (pct * mhz / 100_000.0) as f32),
                temp: self.pawn.as_ref().and_then(|p| p.read_intel_package_temp_c().ok()).map(|t| t.0),
                processes: p.ProcessCount,
                threads: p.ThreadCount,
                handles: p.HandleCount,
                uptime_secs: unsafe { GetTickCount64() } / 1000,
            };
            // One unnamed instance
            let single = |i| self.values(i).first().map_or(0, |(_, v)| *v as u64);
            let free = single(11).min(bytes(p.PhysicalAvailable));
            let memory = Memory {
                used: bytes(p.PhysicalTotal.saturating_sub(p.PhysicalAvailable)),
                total: bytes(p.PhysicalTotal),
                committed: bytes(p.CommitTotal),
                commit_limit: bytes(p.CommitLimit),
                standby: bytes(p.PhysicalAvailable) - free,
                modified: single(10),
                free,
                paged_pool: bytes(p.KernelPaged),
                nonpaged_pool: bytes(p.KernelNonpaged),
            };
            let snapshot = Snapshot {
                details: Arc::clone(&self.details),
                disks: self.read_disks(),
                nets: self.read_nets(seconds),
                gpu: self.read_gpu(),
                cpu,
                memory,
            };
            self.ticks = self.ticks.wrapping_add(1);
            snapshot
        }
    }

    /// Measures every second until the receiving side is gone; waits while `paused` is set.
    pub fn start(paused: Arc<AtomicBool>, tx: Sender<Snapshot>, ready: impl Fn() + Send + 'static) {
        let run = move || {
            let mut sampler = Sampler::new();
            loop {
                std::thread::sleep(Duration::from_millis(1000));
                if paused.load(Ordering::Relaxed) {
                    continue;
                }
                if tx.send(sampler.sample()).is_err() {
                    return;
                }
                ready();
            }
        };
        if let Err(e) = std::thread::Builder::new().name("tc-performance".into()).spawn(run) {
            logger::error("perf", format!("Could not start measuring: {e}"));
        }
    }
}

#[cfg(not(windows))]
pub fn start(_: Arc<std::sync::atomic::AtomicBool>, _: std::sync::mpsc::Sender<Snapshot>, _: impl Fn() + Send + 'static) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_names_are_split() {
        assert_eq!(split_disk("0 C:"), Some((0, "C:".into())));
        assert_eq!(split_disk("2 E: F:"), Some((2, "E: F:".into())));
        assert_eq!(split_disk("3"), Some((3, String::new())));
        assert_eq!(split_disk("_Total"), None);
    }

    #[test]
    fn graphics_parts_add_programs_but_not_different_engines() {
        let v = [
            ("pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D", 10.0),
            ("pid_2_luid_0x0_0x1_phys_0_eng_0_engtype_3D", 15.0),
            ("pid_2_luid_0x0_0x1_phys_0_eng_8_engtype_3D", 5.0),
            ("pid_2_luid_0x0_0x1_phys_0_eng_4_engtype_VideoDecode", 7.0),
        ];
        assert_eq!(engine_types(v.into_iter()), [25.0, 0.0, 0.0, 7.0]);
    }

    #[test]
    fn driver_dates_are_readable() {
        assert_eq!(readable_date("11-28-2026"), "28 Nov 2026");
        assert_eq!(readable_date(""), "");
    }

    #[test]
    fn chart_tops_are_round() {
        assert_eq!(nice_top(3.2, 1.0), 5.0);
        assert_eq!(nice_top(0.0, 100.0), 100.0);
        assert_eq!(nice_top(120.0, 1.0), 200.0);
    }

    /// Read-only look at this PC: `cargo test live_performance -- --ignored --nocapture`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn live_performance() {
        let mut s = win::Sampler::new();
        for _ in 0..2 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let t = std::time::Instant::now();
            let mut snap = s.sample();
            let took = t.elapsed();
            snap.nets.iter_mut().for_each(|n| n.ipv4 = format!("({} characters)", n.ipv4.len()));
            println!("{took:?} {snap:#?}");
        }
    }
}
