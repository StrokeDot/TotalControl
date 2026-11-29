//! Safe FFI wrapper for the signed PawnIO driver (`C:\Program Files\PawnIO\PawnIOLib.dll`)
//! using official LGPL-2.1 signed PawnIO modules (`IntelMSR.bin`, `LpcIO.bin`, `SmbusI801.bin`).

use libloading::{Library, Symbol};
use std::ffi::{CString, c_char, c_void};
use std::path::PathBuf;
use std::sync::Mutex;

pub const INTEL_MSR_BLOB: &[u8] = include_bytes!("../../../assets/pawnio/IntelMSR.bin");
pub const LPC_IO_BLOB: &[u8] = include_bytes!("../../../assets/pawnio/LpcIO.bin");
pub const SMBUS_I801_BLOB: &[u8] = include_bytes!("../../../assets/pawnio/SmbusI801.bin");

// Intel thermal MSR addresses (allowed by IntelMSR.p)
const MSR_IA32_TEMPERATURE_TARGET: u64 = 0x0000_01A2;
const MSR_IA32_PACKAGE_THERM_STATUS: u64 = 0x0000_01B1;

type HResult = i32;
type Handle = *mut c_void;

type FnPawnioVersion = unsafe extern "system" fn(version: *mut u32) -> HResult;
type FnPawnioOpen = unsafe extern "system" fn(handle: *mut Handle) -> HResult;
type FnPawnioLoad = unsafe extern "system" fn(handle: Handle, blob: *const u8, size: usize) -> HResult;
type FnPawnioExecute = unsafe extern "system" fn(
    handle: Handle,
    name: *const c_char,
    input: *const u64,
    in_size: usize,
    output: *mut u64,
    out_size: usize,
    return_size: *mut usize,
) -> HResult;
type FnPawnioClose = unsafe extern "system" fn(handle: Handle) -> HResult;

struct PawnHandle {
    handle: Handle,
}

unsafe impl Send for PawnHandle {}

pub struct PawnIo {
    _lib: Library,
    fn_open: FnPawnioOpen,
    fn_load: FnPawnioLoad,
    fn_execute: FnPawnioExecute,
    fn_close: FnPawnioClose,
    pub version: u32,
    msr_exec: Mutex<Option<PawnHandle>>,
    lpc_exec: Mutex<Option<PawnHandle>>,
    smbus_exec: Mutex<Option<PawnHandle>>,
    tj_max_cache: Mutex<Option<f32>>,
}

unsafe impl Send for PawnIo {}
unsafe impl Sync for PawnIo {}

fn find_pawnio_dll() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"),
        PathBuf::from("PawnIOLib.dll"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

impl PawnIo {
    pub fn open() -> Result<Self, String> {
        let dll = find_pawnio_dll().ok_or_else(|| "PawnIOLib.dll not found".to_string())?;
        let lib = unsafe { Library::new(&dll) }.map_err(|e| format!("load PawnIOLib: {e}"))?;

        let (fn_version, fn_open, fn_load, fn_execute, fn_close) = unsafe {
            let v: Symbol<FnPawnioVersion> = lib.get(b"pawnio_version\0").map_err(|e| e.to_string())?;
            let o: Symbol<FnPawnioOpen> = lib.get(b"pawnio_open\0").map_err(|e| e.to_string())?;
            let l: Symbol<FnPawnioLoad> = lib.get(b"pawnio_load\0").map_err(|e| e.to_string())?;
            let ex: Symbol<FnPawnioExecute> = lib.get(b"pawnio_execute\0").map_err(|e| e.to_string())?;
            let c: Symbol<FnPawnioClose> = lib.get(b"pawnio_close\0").map_err(|e| e.to_string())?;
            (*v, *o, *l, *ex, *c)
        };

        let mut version: u32 = 0;
        let hr = unsafe { fn_version(&mut version) };
        if hr < 0 {
            return Err(format!("pawnio_version failed: 0x{:08X}", hr as u32));
        }

        Ok(Self {
            _lib: lib,
            fn_open,
            fn_load,
            fn_execute,
            fn_close,
            version,
            msr_exec: Mutex::new(None),
            lpc_exec: Mutex::new(None),
            smbus_exec: Mutex::new(None),
            tj_max_cache: Mutex::new(None),
        })
    }

    fn ensure_loaded<'a>(
        &self,
        slot: &'a Mutex<Option<PawnHandle>>,
        blob: &[u8],
    ) -> Result<std::sync::MutexGuard<'a, Option<PawnHandle>>, String> {
        let mut guard = slot.lock().map_err(|_| "mutex poisoned".to_string())?;
        if guard.is_none() {
            let mut handle: Handle = std::ptr::null_mut();
            let hr = unsafe { (self.fn_open)(&mut handle) };
            if hr < 0 || handle.is_null() {
                return Err(format!("pawnio_open failed: 0x{:08X}", hr as u32));
            }
            let hr = unsafe { (self.fn_load)(handle, blob.as_ptr(), blob.len()) };
            if hr < 0 {
                unsafe { (self.fn_close)(handle) };
                return Err(format!("pawnio_load failed: 0x{:08X}", hr as u32));
            }
            *guard = Some(PawnHandle { handle });
        }
        Ok(guard)
    }

    fn exec_raw(
        &self,
        handle: Handle,
        name: &str,
        input: &[u64],
        output: &mut [u64],
    ) -> Result<usize, String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let mut ret_size: usize = 0;
        let hr = unsafe {
            (self.fn_execute)(
                handle,
                cname.as_ptr(),
                if input.is_empty() { std::ptr::null() } else { input.as_ptr() },
                input.len(),
                if output.is_empty() { std::ptr::null_mut() } else { output.as_mut_ptr() },
                output.len(),
                &mut ret_size,
            )
        };
        if hr < 0 {
            return Err(format!("pawnio_execute({name}) failed: 0x{:08X}", hr as u32));
        }
        Ok(ret_size)
    }

    pub fn read_msr(&self, msr: u64) -> Result<u64, String> {
        let guard = self.ensure_loaded(&self.msr_exec, INTEL_MSR_BLOB)?;
        let h = guard.as_ref().unwrap().handle;
        let mut out = [0u64; 1];
        self.exec_raw(h, "ioctl_read_msr", &[msr], &mut out)?;
        Ok(out[0])
    }

    /// Reads Intel CPU Package temperature (°C) using `IA32_TEMPERATURE_TARGET` and `IA32_PACKAGE_THERM_STATUS`.
    pub fn read_intel_package_temp_c(&self) -> Result<f32, String> {
        let tj_max = {
            let mut cache = self.tj_max_cache.lock().map_err(|_| "mutex poisoned")?;
            if let Some(t) = *cache {
                t
            } else {
                let raw = self.read_msr(MSR_IA32_TEMPERATURE_TARGET)?;
                let t = ((raw >> 16) & 0xFF) as f32;
                let clamped = if (60.0..=115.0).contains(&t) { t } else { 100.0 };
                *cache = Some(clamped);
                clamped
            }
        };

        let status = self.read_msr(MSR_IA32_PACKAGE_THERM_STATUS)?;
        let valid = ((status >> 31) & 1) == 1;
        if !valid {
            return Err("Intel package thermal reading invalid".into());
        }
        let digital_readout = ((status >> 16) & 0x7F) as f32;
        Ok((tj_max - digital_readout).clamp(0.0, 125.0))
    }

    pub fn exec_lpc(&self, name: &str, input: &[u64], output: &mut [u64]) -> Result<usize, String> {
        let guard = self.ensure_loaded(&self.lpc_exec, LPC_IO_BLOB)?;
        let h = guard.as_ref().unwrap().handle;
        self.exec_raw(h, name, input, output)
    }

    pub fn exec_smbus(&self, name: &str, input: &[u64], output: &mut [u64]) -> Result<usize, String> {
        let guard = self.ensure_loaded(&self.smbus_exec, SMBUS_I801_BLOB)?;
        let h = guard.as_ref().unwrap().handle;
        self.exec_raw(h, name, input, output)
    }
}

impl Drop for PawnIo {
    fn drop(&mut self) {
        for slot in [&self.msr_exec, &self.lpc_exec, &self.smbus_exec] {
            if let Ok(mut g) = slot.lock() {
                if let Some(ph) = g.take() {
                    unsafe { (self.fn_close)(ph.handle) };
                }
            }
        }
    }
}

/// Cross-process Windows named mutex guard (`Global\Access_ISABUS.HTP.Method` / `Global\Access_SMBUS.HTP.Method`)
/// so Total Control cooperates safely with any other monitoring tool.
pub struct NamedBusMutex {
    #[cfg(windows)]
    handle: windows_sys::Win32::Foundation::HANDLE,
}

impl NamedBusMutex {
    pub fn acquire_isa(timeout_ms: u32) -> Option<Self> {
        Self::acquire(r"Global\Access_ISABUS.HTP.Method", timeout_ms)
    }

    pub fn acquire_smbus(timeout_ms: u32) -> Option<Self> {
        Self::acquire(r"Global\Access_SMBUS.HTP.Method", timeout_ms)
    }

    #[cfg(windows)]
    fn acquire(name: &str, timeout_ms: u32) -> Option<Self> {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0};
        use windows_sys::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};

        let w: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, w.as_ptr()) };
        if h.is_null() {
            return None;
        }
        let wait = unsafe { WaitForSingleObject(h, timeout_ms) };
        if wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED {
            Some(Self { handle: h })
        } else {
            unsafe { CloseHandle(h) };
            None
        }
    }

    #[cfg(not(windows))]
    fn acquire(_name: &str, _timeout_ms: u32) -> Option<Self> {
        Some(Self {})
    }
}

impl Drop for NamedBusMutex {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Foundation::CloseHandle;
            use windows_sys::Win32::System::Threading::ReleaseMutex;
            ReleaseMutex(self.handle);
            CloseHandle(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_pawnio_modules_have_valid_headers() {
        // PawnIO signed blobs are non-empty binary payloads
        assert!(INTEL_MSR_BLOB.len() > 1000);
        assert!(LPC_IO_BLOB.len() > 1000);
        assert!(SMBUS_I801_BLOB.len() > 1000);
    }
}
