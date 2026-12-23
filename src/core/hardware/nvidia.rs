//! Native NVIDIA NVML dynamic wrapper (`nvml.dll`) for RTX 4070 Ti SUPER telemetry and fan control.
//! Zero subprocess spawning (`nvidia-smi` is never invoked).

use libloading::{Library, Symbol};
use std::collections::HashSet;
use std::ffi::{CStr, c_char, c_uint, c_void};

type NvmlReturn = c_uint;
type NvmlDevice = *mut c_void;

const NVML_SUCCESS: NvmlReturn = 0;
const NVML_TEMP_GPU: c_uint = 0;

#[repr(C)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

#[repr(C)]
struct NvmlFanSpeedInfo {
    version: c_uint,
    fan: c_uint,
    speed: c_uint,
}

/// `nvmlProcessInfo_t`, the layout of the `_v3` calls.
#[repr(C)]
#[derive(Clone, Copy)]
struct NvmlProcessInfo {
    pid: c_uint,
    used_memory: u64,
    gpu_instance: c_uint,
    compute_instance: c_uint,
}

type FnGetProcesses = unsafe extern "C" fn(device: NvmlDevice, count: *mut c_uint, infos: *mut NvmlProcessInfo) -> NvmlReturn;
type FnInitV2 = unsafe extern "C" fn() -> NvmlReturn;
type FnShutdown = unsafe extern "C" fn() -> NvmlReturn;
type FnGetHandle = unsafe extern "C" fn(index: c_uint, device: *mut NvmlDevice) -> NvmlReturn;
type FnGetName = unsafe extern "C" fn(device: NvmlDevice, name: *mut c_char, len: c_uint) -> NvmlReturn;
type FnGetUtil = unsafe extern "C" fn(device: NvmlDevice, util: *mut NvmlUtilization) -> NvmlReturn;
type FnGetMem = unsafe extern "C" fn(device: NvmlDevice, mem: *mut NvmlMemory) -> NvmlReturn;
type FnGetTemp = unsafe extern "C" fn(device: NvmlDevice, sensor: c_uint, temp: *mut c_uint) -> NvmlReturn;
type FnGetPower = unsafe extern "C" fn(device: NvmlDevice, power_mw: *mut c_uint) -> NvmlReturn;
type FnGetNumFans = unsafe extern "C" fn(device: NvmlDevice, num: *mut c_uint) -> NvmlReturn;
type FnGetFanSpeedV2 = unsafe extern "C" fn(device: NvmlDevice, fan: c_uint, speed: *mut c_uint) -> NvmlReturn;
type FnGetFanRpm = unsafe extern "C" fn(device: NvmlDevice, info: *mut NvmlFanSpeedInfo) -> NvmlReturn;
type FnSetFanSpeedV2 = unsafe extern "C" fn(device: NvmlDevice, fan: c_uint, speed: c_uint) -> NvmlReturn;
type FnSetDefaultFanV2 = unsafe extern "C" fn(device: NvmlDevice, fan: c_uint) -> NvmlReturn;

#[derive(Debug, Clone)]
pub struct NvidiaFanSample {
    pub duty_percent: u32,
    pub rpm: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct NvidiaSample {
    pub name: String,
    pub usage_pct: Option<f32>,
    pub vram_used_mb: Option<f32>,
    pub vram_total_mb: Option<f32>,
    pub temp_c: Option<f32>,
    pub power_w: Option<f32>,
    pub fans: Vec<NvidiaFanSample>,
}

pub struct NvidiaMonitor {
    _lib: Library,
    device: NvmlDevice,
    fan_count: u32,
    fn_shutdown: FnShutdown,
    fn_get_name: FnGetName,
    fn_get_util: FnGetUtil,
    fn_get_mem: FnGetMem,
    fn_get_temp: FnGetTemp,
    fn_get_power: FnGetPower,
    fn_get_fan_v2: Option<FnGetFanSpeedV2>,
    fn_get_fan_rpm: Option<FnGetFanRpm>,
    fn_set_fan_v2: Option<FnSetFanSpeedV2>,
    fn_set_default_fan_v2: Option<FnSetDefaultFanV2>,
    fn_compute: Option<FnGetProcesses>,
    fn_graphics: Option<FnGetProcesses>,
}

unsafe impl Send for NvidiaMonitor {}
unsafe impl Sync for NvidiaMonitor {}

impl NvidiaMonitor {
    pub fn open() -> Result<Self, String> {
        let lib = unsafe { Library::new("nvml.dll") }
            .or_else(|_| unsafe { Library::new(r"C:\Windows\System32\nvml.dll") })
            .map_err(|e| format!("load nvml.dll: {e}"))?;

        unsafe {
            let init: Symbol<FnInitV2> = lib.get(b"nvmlInit_v2\0").map_err(|e| e.to_string())?;
            let shutdown: Symbol<FnShutdown> = lib.get(b"nvmlShutdown\0").map_err(|e| e.to_string())?;
            let get_handle: Symbol<FnGetHandle> = lib.get(b"nvmlDeviceGetHandleByIndex_v2\0").map_err(|e| e.to_string())?;
            let get_name: Symbol<FnGetName> = lib.get(b"nvmlDeviceGetName\0").map_err(|e| e.to_string())?;
            let get_util: Symbol<FnGetUtil> = lib.get(b"nvmlDeviceGetUtilizationRates\0").map_err(|e| e.to_string())?;
            let get_mem: Symbol<FnGetMem> = lib.get(b"nvmlDeviceGetMemoryInfo\0").map_err(|e| e.to_string())?;
            let get_temp: Symbol<FnGetTemp> = lib.get(b"nvmlDeviceGetTemperature\0").map_err(|e| e.to_string())?;
            let get_power: Symbol<FnGetPower> = lib.get(b"nvmlDeviceGetPowerUsage\0").map_err(|e| e.to_string())?;

            let get_num_fans: Option<FnGetNumFans> = lib.get::<FnGetNumFans>(b"nvmlDeviceGetNumFans\0").ok().map(|s| *s);
            let get_fan_v2: Option<FnGetFanSpeedV2> = lib.get::<FnGetFanSpeedV2>(b"nvmlDeviceGetFanSpeed_v2\0").ok().map(|s| *s);
            let get_fan_rpm: Option<FnGetFanRpm> = lib.get::<FnGetFanRpm>(b"nvmlDeviceGetFanSpeedRPM\0").ok().map(|s| *s);
            let set_fan_v2: Option<FnSetFanSpeedV2> = lib.get::<FnSetFanSpeedV2>(b"nvmlDeviceSetFanSpeed_v2\0").ok().map(|s| *s);
            let set_default_fan_v2: Option<FnSetDefaultFanV2> = lib.get::<FnSetDefaultFanV2>(b"nvmlDeviceSetDefaultFanSpeed_v2\0").ok().map(|s| *s);

            let compute = lib.get::<FnGetProcesses>(b"nvmlDeviceGetComputeRunningProcesses_v3\0").ok().map(|s| *s);
            let graphics = lib.get::<FnGetProcesses>(b"nvmlDeviceGetGraphicsRunningProcesses_v3\0").ok().map(|s| *s);

            if init() != NVML_SUCCESS {
                return Err("nvmlInit_v2 failed".into());
            }
            let mut device: NvmlDevice = std::ptr::null_mut();
            if get_handle(0, &mut device) != NVML_SUCCESS || device.is_null() {
                shutdown();
                return Err("nvmlDeviceGetHandleByIndex_v2(0) failed".into());
            }
            let mut fan_count: u32 = 2;
            if let Some(f) = get_num_fans {
                let mut n = 0u32;
                if f(device, &mut n) == NVML_SUCCESS && n > 0 {
                    fan_count = n.min(4);
                }
            }

            let fn_shutdown = *shutdown;
            let fn_get_name = *get_name;
            let fn_get_util = *get_util;
            let fn_get_mem = *get_mem;
            let fn_get_temp = *get_temp;
            let fn_get_power = *get_power;

            Ok(Self {
                _lib: lib,
                device,
                fan_count,
                fn_shutdown,
                fn_get_name,
                fn_get_util,
                fn_get_mem,
                fn_get_temp,
                fn_get_power,
                fn_get_fan_v2: get_fan_v2,
                fn_get_fan_rpm: get_fan_rpm,
                fn_set_fan_v2: set_fan_v2,
                fn_set_default_fan_v2: set_default_fan_v2,
                fn_compute: compute,
                fn_graphics: graphics,
            })
        }
    }

    pub fn sample(&self) -> Result<NvidiaSample, String> {
        let mut name_buf = [0i8; 96];
        let name = unsafe {
            if (self.fn_get_name)(self.device, name_buf.as_mut_ptr(), name_buf.len() as u32) == NVML_SUCCESS {
                CStr::from_ptr(name_buf.as_ptr()).to_string_lossy().into_owned()
            } else {
                "NVIDIA GPU".to_string()
            }
        };

        let mut util = NvmlUtilization { gpu: 0, memory: 0 };
        let usage_pct = unsafe {
            if (self.fn_get_util)(self.device, &mut util) == NVML_SUCCESS {
                Some(util.gpu as f32)
            } else {
                None
            }
        };

        let mut mem = NvmlMemory { total: 0, free: 0, used: 0 };
        let (vram_used_mb, vram_total_mb) = unsafe {
            if (self.fn_get_mem)(self.device, &mut mem) == NVML_SUCCESS {
                (
                    Some((mem.used as f64 / 1_048_576.0) as f32),
                    Some((mem.total as f64 / 1_048_576.0) as f32),
                )
            } else {
                (None, None)
            }
        };

        let mut temp: u32 = 0;
        let temp_c = unsafe {
            if (self.fn_get_temp)(self.device, NVML_TEMP_GPU, &mut temp) == NVML_SUCCESS {
                Some(temp as f32)
            } else {
                None
            }
        };

        let mut power_mw: u32 = 0;
        let power_w = unsafe {
            if (self.fn_get_power)(self.device, &mut power_mw) == NVML_SUCCESS {
                Some((power_mw as f32 / 100.0).round() / 10.0)
            } else {
                None
            }
        };

        let mut fans = Vec::with_capacity(self.fan_count as usize);
        for idx in 0..self.fan_count {
            let mut duty = 0u32;
            if let Some(f) = self.fn_get_fan_v2 {
                unsafe { let _ = f(self.device, idx, &mut duty); }
            }
            let rpm = self.fn_get_fan_rpm.and_then(|f| {
                // NVML_FAN_SPEED_INFO_V1 = (1 << 24) | sizeof(NvmlFanSpeedInfo)
                let mut info = NvmlFanSpeedInfo {
                    version: (1u32 << 24) | (std::mem::size_of::<NvmlFanSpeedInfo>() as u32),
                    fan: idx,
                    speed: 0,
                };
                if unsafe { f(self.device, &mut info) } == NVML_SUCCESS {
                    Some(info.speed)
                } else {
                    None
                }
            });
            fans.push(NvidiaFanSample {
                duty_percent: duty,
                rpm,
            });
        }

        Ok(NvidiaSample {
            name,
            usage_pct,
            vram_used_mb,
            vram_total_mb,
            temp_c,
            power_w,
            fans,
        })
    }

    /// Programs that use the card only for computing (AI engines), not for drawing.
    pub fn compute_only(&self) -> Option<HashSet<u32>> {
        let list = |f: FnGetProcesses| -> Option<HashSet<u32>> {
            let mut buf = [NvmlProcessInfo { pid: 0, used_memory: 0, gpu_instance: 0, compute_instance: 0 }; 512];
            let mut count = buf.len() as c_uint;
            let ok = unsafe { f(self.device, &mut count, buf.as_mut_ptr()) } == NVML_SUCCESS;
            ok.then(|| buf.iter().take(count as usize).map(|p| p.pid).collect())
        };
        let (compute, graphics) = (list(self.fn_compute?)?, list(self.fn_graphics?)?);
        Some(compute.difference(&graphics).copied().collect())
    }

    pub fn set_fan_duty(&self, fan_index: u32, percent: u32) -> Result<(), String> {
        let f = self
            .fn_set_fan_v2
            .ok_or_else(|| "nvmlDeviceSetFanSpeed_v2 unavailable".to_string())?;
        let rc = unsafe { f(self.device, fan_index, percent.min(100)) };
        if rc == NVML_SUCCESS {
            Ok(())
        } else {
            Err(format!("nvmlDeviceSetFanSpeed_v2 failed: code {rc}"))
        }
    }

    pub fn restore_all_defaults(&self) {
        if let Some(f) = self.fn_set_default_fan_v2 {
            for idx in 0..self.fan_count {
                unsafe { let _ = f(self.device, idx); }
            }
        }
    }
}

impl Drop for NvidiaMonitor {
    fn drop(&mut self) {
        unsafe { let _ = (self.fn_shutdown)(); }
    }
}
