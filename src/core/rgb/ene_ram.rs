//! ENE SMBus DDR5/DDR4 RAM RGB controller (TeamGroup T-Force Delta, G.Skill, Corsair/Aura ENE)
//! over signed PawnIO `SmbusI801.bin`.
//! Protocol verified against OpenRGB `ENESMBusController.h/.cpp`, `ENESMBusControllerDetect.cpp`
//! & `ENESMBusInterface_i2c_smbus.cpp`.

use crate::core::hardware::pawnio::{NamedBusMutex, PawnIo};
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};

const I2C_SMBUS_WRITE: u64 = 0;
const I2C_SMBUS_READ: u64 = 1;
const I2C_SMBUS_BYTE_DATA: u64 = 2;
const I2C_SMBUS_WORD_DATA: u64 = 3;

/// Full safe ENE DRAM SMBus candidate list from OpenRGB `ENESMBusControllerDetect.cpp`
/// (never touches SPD EEPROM addresses `0x50..=0x57`).
pub const ENE_RAM_ADDRESSES: [u8; 16] = [
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77,
    0x4F, 0x66, 0x67, 0x39, 0x3A, 0x3B, 0x3C, 0x3D,
];

pub const ENE_REG_DEVICE_NAME: u16 = 0x1000;
pub const ENE_REG_MICRON_CHECK: u16 = 0x1030;
pub const ENE_REG_CONFIG_TABLE: u16 = 0x1C00;
pub const ENE_CONFIG_LED_COUNT: u16 = 0x02;

pub const ENE_REG_COLORS_EFFECT_V1: u16 = 0x8010;
pub const ENE_REG_DIRECT: u16 = 0x8020;
pub const ENE_REG_MODE: u16 = 0x8021;
pub const ENE_REG_SPEED: u16 = 0x8022;
pub const ENE_REG_DIRECTION: u16 = 0x8023;
pub const ENE_REG_APPLY: u16 = 0x80A0;
pub const ENE_REG_COLORS_EFFECT_V2: u16 = 0x8160;

pub const ENE_APPLY_VAL: u8 = 0x01;
pub const ENE_SAVE_VAL: u8 = 0xAA;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EneRamModule {
    pub addr: u8,
    pub device_name: String,
    pub led_count: u8,
    pub is_v2: bool,
}

pub fn effect_to_ene_mode(effect: RgbEffect) -> u8 {
    match effect {
        RgbEffect::Off => 0,           // ENE_MODE_OFF
        RgbEffect::Static => 1,        // ENE_MODE_STATIC
        RgbEffect::Breathing => 2,     // ENE_MODE_BREATHING
        RgbEffect::Flashing => 3,      // ENE_MODE_FLASHING
        RgbEffect::SpectrumCycle => 4, // ENE_MODE_SPECTRUM_CYCLE
        RgbEffect::RainbowWave => 5,   // ENE_MODE_RAINBOW
        RgbEffect::ColorWave => 11,    // ENE_MODE_SPECTRUM_CYCLE_WAVE
        RgbEffect::ColorShift => 6,    // ENE_MODE_SPECTRUM_CYCLE_BREATHING
        RgbEffect::Meteor => 7,        // ENE_MODE_CHASE_FADE
    }
}

/// ENE speed register: `0x04` = slowest, `0x00` = fastest.
pub fn ui_speed_to_ene(speed_pct: u8) -> u8 {
    match speed_pct {
        0..=20 => 4,
        21..=40 => 3,
        41..=60 => 2,
        61..=80 => 1,
        _ => 0,
    }
}

/// Scales RGB color by UI brightness (0..=100) since ENE hardware modes encode brightness in RGB channels.
pub fn scale_rgb(color: [u8; 3], brightness_pct: u8) -> [u8; 3] {
    let f = brightness_pct.min(100) as f32 / 100.0;
    [
        (color[0] as f32 * f).round() as u8,
        (color[1] as f32 * f).round() as u8,
        (color[2] as f32 * f).round() as u8,
    ]
}

/// ENE 16-bit register address byte-swapped for SMBus command `0x00` word write.
pub fn encode_ene_reg_word(reg: u16) -> u16 {
    ((reg << 8) & 0xFF00) | ((reg >> 8) & 0x00FF)
}

/// Resolves whether an ENE device version string uses V2 (`0x8160`) or V1 (`0x8010`) effect color registers.
pub fn is_ene_v2_device(device_name: &str) -> bool {
    device_name.starts_with("AUDA")
        || (device_name.starts_with("AUMA") && !device_name.starts_with("AUMA0-E8K4"))
}

fn smbus_write_word(pawn: &PawnIo, addr: u8, cmd: u8, word: u16) -> Result<(), String> {
    let input = [
        addr as u64,
        I2C_SMBUS_WRITE,
        cmd as u64,
        I2C_SMBUS_WORD_DATA,
        word as u64,
    ];
    pawn.exec_smbus("ioctl_smbus_xfer", &input, &mut [])?;
    Ok(())
}

fn smbus_write_byte(pawn: &PawnIo, addr: u8, cmd: u8, val: u8) -> Result<(), String> {
    let input = [
        addr as u64,
        I2C_SMBUS_WRITE,
        cmd as u64,
        I2C_SMBUS_BYTE_DATA,
        val as u64,
    ];
    pawn.exec_smbus("ioctl_smbus_xfer", &input, &mut [])?;
    Ok(())
}

fn smbus_read_byte(pawn: &PawnIo, addr: u8, cmd: u8) -> Result<u8, String> {
    let input = [addr as u64, I2C_SMBUS_READ, cmd as u64, I2C_SMBUS_BYTE_DATA];
    let mut out = [0u64; 1];
    pawn.exec_smbus("ioctl_smbus_xfer", &input, &mut out)?;
    Ok((out[0] & 0xFF) as u8)
}

fn ene_read_reg(pawn: &PawnIo, addr: u8, reg: u16) -> Result<u8, String> {
    smbus_write_word(pawn, addr, 0x00, encode_ene_reg_word(reg))?;
    smbus_read_byte(pawn, addr, 0x81)
}

fn ene_write_reg(pawn: &PawnIo, addr: u8, reg: u16, val: u8) -> Result<(), String> {
    smbus_write_word(pawn, addr, 0x00, encode_ene_reg_word(reg))?;
    smbus_write_byte(pawn, addr, 0x01, val)
}

/// Exact OpenRGB `TestForENESMBusController` signature check:
/// 1. Direct SMBus registers `0xA0..=0xAF` must read back `0x00..=0x0F`.
/// 2. `0x1030` must NOT be `"Micron"`.
/// 3. Reads `0x1000` firmware string & `0x1C02` LED count.
fn probe_single_ene_addr(pawn: &PawnIo, addr: u8) -> Option<EneRamModule> {
    // Fast check: first verify 0xA0 == 0x00 before doing all 16 registers
    if smbus_read_byte(pawn, addr, 0xA0).ok()? != 0x00 {
        return None;
    }
    for offset in 1u8..16u8 {
        if smbus_read_byte(pawn, addr, 0xA0 + offset).ok()? != offset {
            return None;
        }
    }

    // Check Micron exclusion string at 0x1030
    let mut micron_buf = [0u8; 6];
    for (i, b) in micron_buf.iter_mut().enumerate() {
        *b = ene_read_reg(pawn, addr, ENE_REG_MICRON_CHECK + i as u16).ok()?;
    }
    if &micron_buf == b"Micron" {
        return None;
    }

    // Read 16-byte device version string at 0x1000
    let mut name_bytes = [0u8; 16];
    for (i, b) in name_bytes.iter_mut().enumerate() {
        *b = ene_read_reg(pawn, addr, ENE_REG_DEVICE_NAME + i as u16).ok()?;
    }
    let end = name_bytes.iter().position(|&b| b == 0).unwrap_or(name_bytes.len());
    let device_name = String::from_utf8_lossy(&name_bytes[..end]).trim().to_string();

    let is_v2 = is_ene_v2_device(&device_name);
    let raw_leds = ene_read_reg(pawn, addr, ENE_REG_CONFIG_TABLE + ENE_CONFIG_LED_COUNT).unwrap_or(0);
    let led_count = if (1..=32).contains(&raw_leds) {
        raw_leds
    } else if is_v2 {
        8
    } else {
        5
    };

    Some(EneRamModule {
        addr,
        device_name: if device_name.is_empty() {
            "ENE-DRAM".to_string()
        } else {
            device_name
        },
        led_count,
        is_v2,
    })
}

/// Safe read-only probe of ENE DRAM SMBus controllers on Intel I801.
pub fn probe_ene_dimms(pawn: &PawnIo) -> Vec<EneRamModule> {
    let Some(_lock) = NamedBusMutex::acquire_smbus(200) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for addr in ENE_RAM_ADDRESSES {
        if let Some(m) = probe_single_ene_addr(pawn, addr) {
            found.push(m);
        }
    }
    found
}

/// Applies RGB mode, speed, and color to all detected ENE DDR5/DDR4 RAM modules over Intel I801 SMBus.
/// Supports either synced lighting (`sync_all = true`) or independent per-stick colors/effects.
pub fn apply_ene_ram_sticks(
    pawn: &PawnIo,
    cached_modules: &[EneRamModule],
    synced_cfg: &ZoneLightingConfig,
    per_stick: &[ZoneLightingConfig],
    sync_all: bool,
    save_to_dimm: bool,
) -> Result<usize, String> {
    let _lock = NamedBusMutex::acquire_smbus(300)
        .ok_or_else(|| "Timed out acquiring SMBus mutex (another app may be holding SMBus)".to_string())?;

    let modules: Vec<EneRamModule> = if !cached_modules.is_empty() {
        cached_modules.to_vec()
    } else {
        let mut discovered = Vec::new();
        for addr in ENE_RAM_ADDRESSES {
            if let Some(m) = probe_single_ene_addr(pawn, addr) {
                discovered.push(m);
            }
        }
        discovered
    };

    if modules.is_empty() {
        return Err(
            "No ENE SMBus RAM RGB modules responded on Intel I801 (ensure Total Control is running as Administrator and Mystic_Light_Service is stopped)."
                .into(),
        );
    }

    let mut applied = 0usize;
    for (idx, module) in modules.iter().enumerate() {
        let cfg = if sync_all {
            synced_cfg
        } else {
            per_stick.get(idx).unwrap_or(synced_cfg)
        };
        let mode = if cfg.enabled {
            effect_to_ene_mode(cfg.effect)
        } else {
            0
        };
        let speed = ui_speed_to_ene(cfg.speed);
        let rgb = if cfg.enabled {
            scale_rgb(cfg.color, cfg.brightness)
        } else {
            [0, 0, 0]
        };

        let color_base = if module.is_v2 {
            ENE_REG_COLORS_EFFECT_V2
        } else {
            ENE_REG_COLORS_EFFECT_V1
        };
        let led_count = module.led_count.clamp(1, 32);

        // Exact OpenRGB ENESMBusController sequence:
        // 1. Select hardware effect engine (Direct = 0) + Apply
        ene_write_reg(pawn, module.addr, ENE_REG_DIRECT, 0)?;
        ene_write_reg(pawn, module.addr, ENE_REG_APPLY, ENE_APPLY_VAL)?;

        // 2. Write Mode, Speed, Direction + Apply
        ene_write_reg(pawn, module.addr, ENE_REG_MODE, mode)?;
        ene_write_reg(pawn, module.addr, ENE_REG_SPEED, speed)?;
        ene_write_reg(pawn, module.addr, ENE_REG_DIRECTION, 0)?;
        ene_write_reg(pawn, module.addr, ENE_REG_APPLY, ENE_APPLY_VAL)?;

        // 3. Write per-LED colors in ENE byte order (R, B, G) + Apply
        for led in 0..led_count {
            let base = color_base + (led as u16 * 3);
            ene_write_reg(pawn, module.addr, base, rgb[0])?;
            ene_write_reg(pawn, module.addr, base + 1, rgb[2])?;
            ene_write_reg(pawn, module.addr, base + 2, rgb[1])?;
        }
        ene_write_reg(pawn, module.addr, ENE_REG_APPLY, ENE_APPLY_VAL)?;

        if save_to_dimm {
            ene_write_reg(pawn, module.addr, ENE_REG_APPLY, ENE_SAVE_VAL)?;
        }
        applied += 1;
    }

    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ene_register_word_swap_and_speed_mapping() {
        assert_eq!(encode_ene_reg_word(0x8021), 0x2180);
        assert_eq!(encode_ene_reg_word(0x80A0), 0xA080);
        assert_eq!(encode_ene_reg_word(0x1000), 0x0010);

        assert_eq!(ui_speed_to_ene(0), 4);
        assert_eq!(ui_speed_to_ene(50), 2);
        assert_eq!(ui_speed_to_ene(100), 0);

        assert_eq!(scale_rgb([200, 100, 50], 50), [100, 50, 25]);
        assert_eq!(effect_to_ene_mode(RgbEffect::SpectrumCycle), 4);
        assert_eq!(effect_to_ene_mode(RgbEffect::RainbowWave), 5);
        assert_eq!(effect_to_ene_mode(RgbEffect::Static), 1);
        assert_eq!(effect_to_ene_mode(RgbEffect::Flashing), 3);

        assert!(is_ene_v2_device("AUDA0-E6K5-0101"));
        assert!(!is_ene_v2_device("DIMM_LED-0103"));
        assert!(!is_ene_v2_device("DIMM_LED-0102"));
        assert!(!is_ene_v2_device("AUMA0-E8K4-0101"));
    }
}
