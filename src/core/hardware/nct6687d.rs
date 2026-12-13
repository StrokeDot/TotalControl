//! Nuvoton NCT6687D Super I/O EC-space fan & temperature driver over signed PawnIO `LpcIO.bin`.
//! Register map verified against LibreHardwareMonitor's `Nct677X.cs` for MSI PRO B760M-A WIFI (`MS-7D99`).

use crate::core::hardware::pawnio::{NamedBusMutex, PawnIo};
use std::thread;
use std::time::{Duration, Instant};

const EC_PAGE_OFFSET: u16 = 0x04;
const EC_INDEX_OFFSET: u16 = 0x05;
const EC_DATA_OFFSET: u16 = 0x06;
const EC_PAGE_RELEASE: u8 = 0xFF;

const NCT6687D_CHIP_ID_HI: u8 = 0xD5;
const NCT6687D_CHIP_ID_LO_MASK: u8 = 0xF0;
const NCT6687D_CHIP_ID_LO_VAL: u8 = 0x90; // 0xD59x = NCT6687D

// Full 16-channel RPM register table from LibreHardwareMonitor Nct677X.cs (lines 559-574)
const FAN_RPM_REGS: [u16; 16] = [
    0x140, 0x142, 0x144, 0x146, 0x148, 0x14A, 0x14C, 0x14E,
    0x150, 0x152, 0x154, 0x156, 0x158, 0x15A, 0x15C, 0x15E,
];
const FAN_PWM_OUT_REGS: [u16; 16] = [
    0x160, 0x161, 0x162, 0x163, 0x164, 0x165, 0x166, 0x167,
    0xE00, 0xE01, 0xE02, 0xE03, 0xE04, 0xE05, 0xE06, 0xE07,
];
const FAN_PWM_CMD_REGS: [u16; 8] = [0xA28, 0xA29, 0xA2A, 0xA2B, 0xA2C, 0xA2D, 0xA2E, 0xA2F];
const FAN_CONTROL_MODE_REG: u16 = 0xA00;
const FAN_PWM_REQUEST_REG: u16 = 0xA01;
const FAN_CFG_REQUEST: u8 = 0x80;
const FAN_CFG_COMPLETE: u8 = 0x40;

const TEMP_CPU_EC_REG: u16 = 0x100;
const TEMP_SYSTEM_REG: u16 = 0x102;
const TEMP_MOS_VRM_REG: u16 = 0x104;
const TEMP_PCH_REG: u16 = 0x106;

pub const FAN_NAMES: [&str; 16] = [
    "AIO Pump",
    "Radiator Fans",
    "System Fan #1",
    "System Fan #2",
    "System Fan #3",
    "System Fan #4",
    "System Fan #5",
    "System Fan #6",
    "System Fan #6 (Alt)",
    "System Fan #5 (Alt)",
    "System Fan #4 (Alt)",
    "System Fan #3 (Alt)",
    "System Fan #2 (Alt)",
    "System Fan #1 (Alt)",
    "Aux Fan #1",
    "Aux Fan #2",
];

#[derive(Debug, Clone)]
pub struct NctFanReading {
    pub index: usize,
    pub default_name: &'static str,
    pub rpm: u32,
    pub duty_percent: f32,
    pub controllable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NctSensorReadings {
    pub ec_cpu_temp_c: Option<f32>,
    pub system_temp_c: Option<f32>,
    pub vrm_temp_c: Option<f32>,
    pub pch_temp_c: Option<f32>,
    pub fans: Vec<NctFanReading>,
}

pub struct Nct6687d {
    pub base_port: u16,
    saved_mode_bits: [Option<u8>; 8],
    saved_pwm_cmd: [Option<u8>; 8],
    last_written_pwm: [Option<u8>; 8],
    drift_ticks: [u8; 8],
}

/// Polls (≈1 s each) the live PWM may differ from our written value before we re-write it.
const DRIFT_TICKS_BEFORE_REWRITE: u8 = 3;

/// True when the live PWM output is more than ~10% away from the byte we wrote.
pub(crate) fn readback_drifted(written_pwm: u8, live_percent: f32) -> bool {
    (pwm_byte_to_percent(written_pwm) - live_percent).abs() > 10.0
}

impl Nct6687d {
    /// Probes LPC slots 0 (`0x2E`) and 1 (`0x4E`) for an NCT6687D Super I/O chip (read-only probe).
    pub fn probe(pawn: &PawnIo) -> Result<Self, String> {
        let _lock = NamedBusMutex::acquire_isa(100)
            .ok_or_else(|| "Timed out acquiring ISA bus mutex".to_string())?;

        for slot in [0u64, 1u64] {
            let port = if slot == 0 { 0x2Eu64 } else { 0x4Eu64 };
            pawn.exec_lpc("ioctl_select_slot", &[slot], &mut [])?;
            // Enter Nuvoton extended function mode: write 0x87 twice to register port
            pawn.exec_lpc("ioctl_pio_outb", &[port, 0x87], &mut [])?;
            pawn.exec_lpc("ioctl_pio_outb", &[port, 0x87], &mut [])?;

            let mut id_out = [0u64; 1];
            let ok = pawn.exec_lpc("ioctl_superio_inw", &[0x20], &mut id_out).is_ok();
            let chip_id = id_out[0] as u16;
            let hi = (chip_id >> 8) as u8;
            let lo = (chip_id & 0xFF) as u8;

            if ok && hi == NCT6687D_CHIP_ID_HI && (lo & NCT6687D_CHIP_ID_LO_MASK) == NCT6687D_CHIP_ID_LO_VAL {
                // Select LDN 0x0B (EC / Hardware Monitor) and read base address register 0x60
                pawn.exec_lpc("ioctl_superio_outb", &[0x07, 0x0B], &mut [])?;
                let mut bar_out = [0u64; 1];
                pawn.exec_lpc("ioctl_superio_inw", &[0x60], &mut bar_out)?;
                let base_port = (bar_out[0] as u16) & 0xFFF8;

                // Register BARs inside LpcIO so pio_inb/pio_outb are permitted on this BAR
                pawn.exec_lpc("ioctl_find_bars", &[], &mut [])?;
                // Exit extended function mode
                let _ = pawn.exec_lpc("ioctl_pio_outb", &[port, 0xAA], &mut []);

                if base_port >= 0x100 && base_port != 0xFFF8 {
                    return Ok(Self {
                        base_port,
                        saved_mode_bits: [None; 8],
                        saved_pwm_cmd: [None; 8],
                        last_written_pwm: [None; 8],
                        drift_ticks: [0; 8],
                    });
                }
            }
            let _ = pawn.exec_lpc("ioctl_pio_outb", &[port, 0xAA], &mut []);
        }

        Err("NCT6687D Super I/O not found (requires PawnIO + admin rights)".into())
    }

    fn read_ec_byte(&self, pawn: &PawnIo, address: u16) -> Result<u8, String> {
        let page = (address >> 8) as u64;
        let index = (address & 0xFF) as u64;
        let page_port = (self.base_port + EC_PAGE_OFFSET) as u64;
        let idx_port = (self.base_port + EC_INDEX_OFFSET) as u64;
        let data_port = (self.base_port + EC_DATA_OFFSET) as u64;

        let deadline = Instant::now() + Duration::from_millis(250);
        let mut out = [0u64; 1];
        loop {
            pawn.exec_lpc("ioctl_pio_inb", &[page_port], &mut out)?;
            if (out[0] as u8) == EC_PAGE_RELEASE || Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        if (out[0] as u8) != EC_PAGE_RELEASE {
            pawn.exec_lpc("ioctl_pio_outb", &[page_port, EC_PAGE_RELEASE as u64], &mut [])?;
        }

        pawn.exec_lpc("ioctl_pio_outb", &[page_port, page], &mut [])?;
        pawn.exec_lpc("ioctl_pio_outb", &[idx_port, index], &mut [])?;
        pawn.exec_lpc("ioctl_pio_inb", &[data_port], &mut out)?;
        let val = out[0] as u8;
        let _ = pawn.exec_lpc("ioctl_pio_outb", &[page_port, EC_PAGE_RELEASE as u64], &mut []);
        Ok(val)
    }

    fn write_ec_byte(&self, pawn: &PawnIo, address: u16, value: u8) -> Result<(), String> {
        let page = (address >> 8) as u64;
        let index = (address & 0xFF) as u64;
        let page_port = (self.base_port + EC_PAGE_OFFSET) as u64;
        let idx_port = (self.base_port + EC_INDEX_OFFSET) as u64;
        let data_port = (self.base_port + EC_DATA_OFFSET) as u64;

        let deadline = Instant::now() + Duration::from_millis(250);
        let mut out = [0u64; 1];
        loop {
            pawn.exec_lpc("ioctl_pio_inb", &[page_port], &mut out)?;
            if (out[0] as u8) == EC_PAGE_RELEASE || Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        if (out[0] as u8) != EC_PAGE_RELEASE {
            pawn.exec_lpc("ioctl_pio_outb", &[page_port, EC_PAGE_RELEASE as u64], &mut [])?;
        }

        pawn.exec_lpc("ioctl_pio_outb", &[page_port, page], &mut [])?;
        pawn.exec_lpc("ioctl_pio_outb", &[idx_port, index], &mut [])?;
        pawn.exec_lpc("ioctl_pio_outb", &[data_port, value as u64], &mut [])?;
        let _ = pawn.exec_lpc("ioctl_pio_outb", &[page_port, EC_PAGE_RELEASE as u64], &mut []);
        Ok(())
    }

    pub fn read_sensors(&self, pawn: &PawnIo) -> NctSensorReadings {
        let Some(_lock) = NamedBusMutex::acquire_isa(50) else {
            return NctSensorReadings::default();
        };

        let read_temp = |reg: u16| -> Option<f32> {
            let hi = self.read_ec_byte(pawn, reg).ok()? as i8 as f32;
            let lo = self.read_ec_byte(pawn, reg + 1).ok()?;
            let t = hi + 0.5 * ((lo >> 7) & 1) as f32;
            if (1.0..=125.0).contains(&t) { Some(t) } else { None }
        };

        let mut fans = Vec::with_capacity(16);
        for i in 0..16 {
            let hi = self.read_ec_byte(pawn, FAN_RPM_REGS[i]).unwrap_or(0);
            let lo = self.read_ec_byte(pawn, FAN_RPM_REGS[i] + 1).unwrap_or(0);
            let rpm = decode_nct6687_rpm(hi, lo);
            let pwm_raw = self.read_ec_byte(pawn, FAN_PWM_OUT_REGS[i]).unwrap_or(0);
            let duty_percent = pwm_byte_to_percent(pwm_raw);
            fans.push(NctFanReading {
                index: i,
                default_name: FAN_NAMES[i],
                rpm,
                duty_percent,
                controllable: i < 8,
            });
        }

        NctSensorReadings {
            ec_cpu_temp_c: read_temp(TEMP_CPU_EC_REG),
            system_temp_c: read_temp(TEMP_SYSTEM_REG),
            vrm_temp_c: read_temp(TEMP_MOS_VRM_REG),
            pch_temp_c: read_temp(TEMP_PCH_REG),
            fans,
        }
    }

    /// Sets manual PWM duty (0–100%) on fan channel `0..8`, saving original BIOS mode on first write.
    /// Skips redundant 100ms EC config handshakes when the target PWM byte has not changed.
    pub fn set_fan_duty(&mut self, pawn: &PawnIo, index: usize, percent: f32) -> Result<(), String> {
        if index >= 8 {
            return Err("Fan index out of controllable range (0..8)".into());
        }
        let pwm = percent_to_pwm_byte(percent);
        if self.last_written_pwm[index] == Some(pwm) {
            return Ok(());
        }
        let _lock = NamedBusMutex::acquire_isa(100)
            .ok_or_else(|| "Timed out acquiring ISA bus mutex".to_string())?;

        let bit_mask = 1u8 << index;
        if self.saved_mode_bits[index].is_none() {
            // The motherboard's own state is always "automatic" (0). Reading it here would take the
            // "manual" left by a Total Control that was cut off for the original.
            let orig_cmd = self.read_ec_byte(pawn, FAN_PWM_CMD_REGS[index])?;
            self.saved_mode_bits[index] = Some(0);
            self.saved_pwm_cmd[index] = Some(orig_cmd);
        }

        self.write_ec_byte(pawn, FAN_PWM_REQUEST_REG, FAN_CFG_REQUEST)?;
        thread::sleep(Duration::from_millis(50));

        let mode = self.read_ec_byte(pawn, FAN_CONTROL_MODE_REG)?;
        self.write_ec_byte(pawn, FAN_CONTROL_MODE_REG, mode | bit_mask)?;
        self.write_ec_byte(pawn, FAN_PWM_CMD_REGS[index], pwm)?;

        self.write_ec_byte(pawn, FAN_PWM_REQUEST_REG, FAN_CFG_COMPLETE)?;
        thread::sleep(Duration::from_millis(50));
        self.last_written_pwm[index] = Some(pwm);
        Ok(())
    }

    /// Forgets which PWM bytes we already wrote, so the next `set_fan_duty` really writes again.
    /// Needed after Sleep/Hibernate: the board firmware takes the fans back (often to full speed)
    /// while our cache still says "already set", so nothing was re-applied until the mode changed.
    pub fn invalidate_write_cache(&mut self) {
        self.last_written_pwm = [None; 8];
        self.drift_ticks = [0; 8];
    }

    /// Compares the live PWM output with what we last wrote. If it stays far off for a few polls
    /// (firmware took the channel back), the cache for that channel is cleared so it is re-written.
    pub fn note_readback(&mut self, index: usize, live_percent: f32) {
        if index >= 8 {
            return;
        }
        let Some(written) = self.last_written_pwm[index] else {
            self.drift_ticks[index] = 0;
            return;
        };
        if readback_drifted(written, live_percent) {
            self.drift_ticks[index] = self.drift_ticks[index].saturating_add(1);
            if self.drift_ticks[index] >= DRIFT_TICKS_BEFORE_REWRITE {
                self.last_written_pwm[index] = None;
                self.drift_ticks[index] = 0;
            }
        } else {
            self.drift_ticks[index] = 0;
        }
    }

    /// Puts every channel that is still on manual back on automatic, whoever set it.
    /// Returns the manual channels before and after, one bit each.
    pub fn hand_back(&mut self, pawn: &PawnIo) -> Result<(u8, u8), String> {
        let lock = NamedBusMutex::acquire_isa(2000).ok_or_else(|| "Timed out acquiring ISA bus mutex".to_string())?;
        let before = self.read_ec_byte(pawn, FAN_CONTROL_MODE_REG)?;
        for i in (0..8).filter(|i| before & (1 << i) != 0) {
            self.saved_mode_bits[i] = Some(0);
            self.saved_pwm_cmd[i] = Some(self.read_ec_byte(pawn, FAN_PWM_CMD_REGS[i])?);
        }
        drop(lock);
        self.restore_all_defaults(pawn);
        let _lock = NamedBusMutex::acquire_isa(2000).ok_or_else(|| "Timed out acquiring ISA bus mutex".to_string())?;
        Ok((before, self.read_ec_byte(pawn, FAN_CONTROL_MODE_REG)?))
    }

    pub fn restore_all_defaults(&mut self, pawn: &PawnIo) {
        let Some(_lock) = NamedBusMutex::acquire_isa(150) else {
            return;
        };
        for i in 0..8 {
            if let (Some(orig_bit), Some(orig_cmd)) = (self.saved_mode_bits[i], self.saved_pwm_cmd[i]) {
                let bit_mask = 1u8 << i;
                if let Ok(mode) = self.read_ec_byte(pawn, FAN_CONTROL_MODE_REG) {
                    let restored = (mode & !bit_mask) | orig_bit;
                    let _ = self.write_ec_byte(pawn, FAN_CONTROL_MODE_REG, restored);
                    let _ = self.write_ec_byte(pawn, FAN_PWM_REQUEST_REG, FAN_CFG_REQUEST);
                    thread::sleep(Duration::from_millis(50));
                    let _ = self.write_ec_byte(pawn, FAN_PWM_CMD_REGS[i], orig_cmd);
                    let _ = self.write_ec_byte(pawn, FAN_PWM_REQUEST_REG, FAN_CFG_COMPLETE);
                    thread::sleep(Duration::from_millis(50));
                }
                self.saved_mode_bits[i] = None;
                self.saved_pwm_cmd[i] = None;
            }
            self.last_written_pwm[i] = None;
        }
    }
}

pub fn decode_nct6687_rpm(hi: u8, lo: u8) -> u32 {
    let raw = ((hi as u32) << 8) | (lo as u32);
    if raw == 0xFFFF || raw == 0xFFF8 || raw < 100 {
        0
    } else {
        raw
    }
}

pub fn percent_to_pwm_byte(percent: f32) -> u8 {
    ((percent.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8
}

pub fn pwm_byte_to_percent(pwm: u8) -> f32 {
    ((pwm as f32 / 255.0) * 1000.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pwm_conversion_bounds() {
        assert_eq!(percent_to_pwm_byte(0.0), 0);
        assert_eq!(percent_to_pwm_byte(50.0), 128);
        assert_eq!(percent_to_pwm_byte(100.0), 255);
        assert_eq!(percent_to_pwm_byte(140.0), 255);
        assert!((pwm_byte_to_percent(128) - 50.2).abs() < 0.2);
    }

    #[test]
    fn rpm_decoder_filters_disconnected_sentinels() {
        assert_eq!(decode_nct6687_rpm(0xFF, 0xFF), 0);
        assert_eq!(decode_nct6687_rpm(0x00, 0x00), 0);
        assert_eq!(decode_nct6687_rpm(0x05, 0x8C), 1420);
    }

    fn test_chip() -> Nct6687d {
        Nct6687d {
            base_port: 0xA20,
            saved_mode_bits: [None; 8],
            saved_pwm_cmd: [None; 8],
            last_written_pwm: [None; 8],
            drift_ticks: [0; 8],
        }
    }

    #[test]
    fn resume_invalidates_cached_pwm_so_fans_are_rewritten() {
        // Bug 2026-12-01: after Sleep the board ran fans at 100% but our cache said 40% was
        // already written, so nothing was re-applied until the user re-clicked a mode.
        let mut chip = test_chip();
        chip.last_written_pwm[1] = Some(percent_to_pwm_byte(40.0));
        chip.invalidate_write_cache();
        assert_eq!(chip.last_written_pwm, [None; 8]);
    }

    #[test]
    fn firmware_takeover_is_detected_from_readback_after_three_polls() {
        let mut chip = test_chip();
        chip.last_written_pwm[1] = Some(percent_to_pwm_byte(40.0));
        chip.note_readback(1, 100.0);
        chip.note_readback(1, 100.0);
        assert!(chip.last_written_pwm[1].is_some(), "two polls are not enough (ramp tolerance)");
        chip.note_readback(1, 100.0);
        assert!(chip.last_written_pwm[1].is_none(), "third poll must force a re-write");
    }

    #[test]
    fn readback_close_to_written_value_keeps_cache() {
        let mut chip = test_chip();
        chip.last_written_pwm[0] = Some(percent_to_pwm_byte(75.0));
        for _ in 0..10 {
            chip.note_readback(0, 74.0);
        }
        chip.note_readback(0, 100.0);
        chip.note_readback(0, 75.0); // a single blip resets the counter
        chip.note_readback(0, 100.0);
        chip.note_readback(0, 100.0);
        assert!(chip.last_written_pwm[0].is_some());
        assert!(!readback_drifted(percent_to_pwm_byte(55.0), 60.0));
        assert!(readback_drifted(percent_to_pwm_byte(55.0), 100.0));
    }
}
