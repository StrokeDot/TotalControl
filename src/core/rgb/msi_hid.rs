//! Native Windows USB HID driver for MSI Mystic Light 185-byte controllers (`VID_1462&PID_7D99`).
//! Exact `FeaturePacket_185` offsets verified against OpenRGB `MSIMotherboardCommon.h` & `MSIMotherboard185Controller.cpp`.
//! Zero kernel drivers required.

use crate::core::rgb::{RgbEffect, ZoneLightingConfig};

pub const MSI_USB_VID: u16 = 0x1462;
pub const MSI_7D99_PID: u16 = 0x7D99;
pub const REPORT_ID_185: u8 = 0x52;
pub const PACKET_185_LEN: usize = 185;

// Verified byte offsets inside `FeaturePacket_185`
pub const OFFSET_JRGB1: usize = 1; // 10 bytes (ZoneData)
pub const OFFSET_JRAINBOW1: usize = 31; // 11 bytes (RainbowZoneData = ZoneData + led_num)
pub const OFFSET_JRAINBOW2: usize = 42; // 11 bytes (RainbowZoneData = ZoneData + led_num)
pub const OFFSET_SAVE_DATA: usize = 184;

const MSI_COLOR_FLAG_USE_CUSTOM_COLOR: u8 = 1 << 7;

pub fn effect_to_msi_mode(effect: RgbEffect) -> u8 {
    match effect {
        RgbEffect::Off => 0,            // MSI_MODE_DISABLE
        RgbEffect::Static => 1,         // MSI_MODE_STATIC
        RgbEffect::Breathing => 2,      // MSI_MODE_BREATHING
        RgbEffect::Flashing => 3,       // MSI_MODE_FLASHING
        RgbEffect::Meteor => 7,         // MSI_MODE_METEOR
        RgbEffect::ColorShift => 22,    // MSI_MODE_COLOR_SHIFT
        RgbEffect::ColorWave => 23,     // MSI_MODE_COLOR_WAVE
        RgbEffect::SpectrumCycle => 25, // MSI_MODE_RAINBOW
        RgbEffect::RainbowWave => 26,   // MSI_MODE_RAINBOW_WAVE
    }
}

/// Maps UI speed 0..=100 to MSI 3-step speed (`0=Low`, `1=Medium`, `2=High`).
pub fn ui_speed_to_msi(speed_pct: u8) -> u8 {
    match speed_pct {
        0..=33 => 0,
        34..=66 => 1,
        _ => 2,
    }
}

/// Maps UI brightness 0..=100 to MSI 11-step brightness (`0..=10`).
pub fn ui_brightness_to_msi(brightness_pct: u8) -> u8 {
    ((brightness_pct.min(100) as f32 / 10.0).round() as u8).min(10)
}

/// Encodes a 10-byte MSI `ZoneData` block.
pub fn encode_zone_data(cfg: &ZoneLightingConfig) -> [u8; 10] {
    let effective = if cfg.enabled { cfg.effect } else { RgbEffect::Off };
    let mode = effect_to_msi_mode(effective);
    let speed = ui_speed_to_msi(cfg.speed) & 0x03;
    let bright = if cfg.enabled {
        ui_brightness_to_msi(cfg.brightness) & 0x1F
    } else {
        0
    };
    let speed_and_bright = speed | (bright << 2);
    let color_flags = if effective.uses_custom_color() {
        MSI_COLOR_FLAG_USE_CUSTOM_COLOR
    } else {
        0
    };

    [
        mode,
        cfg.color[0],
        cfg.color[1],
        cfg.color[2],
        speed_and_bright,
        cfg.color2[0],
        cfg.color2[1],
        cfg.color2[2],
        color_flags,
        0,
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsiHeaderTarget {
    AllHeaders,
    Jrgb1,
    JargbV2_1,
    JargbV2_2,
}

impl MsiHeaderTarget {
    pub const ALL: [MsiHeaderTarget; 4] = [
        MsiHeaderTarget::AllHeaders,
        MsiHeaderTarget::Jrgb1,
        MsiHeaderTarget::JargbV2_1,
        MsiHeaderTarget::JargbV2_2,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MsiHeaderTarget::AllHeaders => "All Headers Synced (JRGB1 + JARGB_V2_1/2)",
            MsiHeaderTarget::Jrgb1 => "JRGB1 (12V 4-pin RGB)",
            MsiHeaderTarget::JargbV2_1 => "JARGB_V2_1 (5V 3-pin ARGB #1)",
            MsiHeaderTarget::JargbV2_2 => "JARGB_V2_2 (5V 3-pin ARGB #2)",
        }
    }
}

/// Updates selected header(s) (`JRGB1`, `JARGB_V2_1`, `JARGB_V2_2`, or all three)
/// inside an existing 185-byte feature packet while preserving all other board bytes.
pub fn patch_feature_packet_185_target(
    packet: &mut [u8; PACKET_185_LEN],
    cfg: &ZoneLightingConfig,
    target: MsiHeaderTarget,
    save_to_flash: bool,
) {
    packet[0] = REPORT_ID_185;
    let zone = encode_zone_data(cfg);

    if matches!(target, MsiHeaderTarget::AllHeaders | MsiHeaderTarget::Jrgb1) {
        packet[OFFSET_JRGB1..OFFSET_JRGB1 + 10].copy_from_slice(&zone);
    }
    if matches!(target, MsiHeaderTarget::AllHeaders | MsiHeaderTarget::JargbV2_1) {
        packet[OFFSET_JRAINBOW1..OFFSET_JRAINBOW1 + 10].copy_from_slice(&zone);
        if packet[OFFSET_JRAINBOW1 + 10] == 0 {
            packet[OFFSET_JRAINBOW1 + 10] = 100;
        }
    }
    if matches!(target, MsiHeaderTarget::AllHeaders | MsiHeaderTarget::JargbV2_2) {
        packet[OFFSET_JRAINBOW2..OFFSET_JRAINBOW2 + 10].copy_from_slice(&zone);
        if packet[OFFSET_JRAINBOW2 + 10] == 0 {
            packet[OFFSET_JRAINBOW2 + 10] = 100;
        }
    }
    packet[OFFSET_SAVE_DATA] = if save_to_flash { 1 } else { 0 };
}

#[cfg(test)]
pub fn patch_feature_packet_185(
    packet: &mut [u8; PACKET_185_LEN],
    cfg: &ZoneLightingConfig,
    save_to_flash: bool,
) {
    patch_feature_packet_185_target(packet, cfg, MsiHeaderTarget::AllHeaders, save_to_flash);
}

#[cfg(windows)]
fn open_ms7d99_hid_handle(writable: bool) -> Option<windows_sys::Win32::Foundation::HANDLE> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, SP_DEVICE_INTERFACE_DATA,
        SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList,
        SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDD_ATTRIBUTES, HidD_GetAttributes, HidD_GetHidGuid,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let mut hid_guid = unsafe { std::mem::zeroed() };
    unsafe { HidD_GetHidGuid(&mut hid_guid) };

    let dev_info = unsafe {
        SetupDiGetClassDevsW(
            &hid_guid,
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    };
    if dev_info == -1isize {
        return None;
    }

    let mut index = 0u32;
    let mut found = None;

    loop {
        let mut iface: SP_DEVICE_INTERFACE_DATA = unsafe { std::mem::zeroed() };
        iface.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        if unsafe { SetupDiEnumDeviceInterfaces(dev_info, std::ptr::null(), &hid_guid, index, &mut iface) } == 0 {
            break;
        }
        index += 1;

        let mut required = 0u32;
        unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface,
                std::ptr::null_mut(),
                0,
                &mut required,
                std::ptr::null_mut(),
            );
        }
        if required == 0 || required > 4096 {
            continue;
        }
        let mut buf = vec![0u8; required as usize];
        let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
        unsafe {
            (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface,
                detail,
                required,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) == 0
            {
                continue;
            }
            let path_ptr = std::ptr::addr_of!((*detail).DevicePath) as *const u16;
            let access = if writable { GENERIC_READ | GENERIC_WRITE } else { 0 };
            let h = CreateFileW(
                path_ptr,
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                continue;
            }
            let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
            attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
            if HidD_GetAttributes(h, &mut attrs) != 0
                && attrs.VendorID == MSI_USB_VID
                && attrs.ProductID == MSI_7D99_PID
            {
                found = Some(h);
                break;
            }
            CloseHandle(h);
        }
    }

    unsafe { SetupDiDestroyDeviceInfoList(dev_info) };
    found
}

pub fn is_ms7d99_present() -> bool {
    #[cfg(windows)]
    {
        if let Some(h) = open_ms7d99_hid_handle(false) {
            unsafe { windows_sys::Win32::Foundation::CloseHandle(h) };
            return true;
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn apply_ms7d99_lighting(
    cfg: &ZoneLightingConfig,
    target: MsiHeaderTarget,
    save_to_flash: bool,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Devices::HumanInterfaceDevice::{HidD_GetFeature, HidD_SetFeature};
        use windows_sys::Win32::Foundation::CloseHandle;

        let h = open_ms7d99_hid_handle(true)
            .ok_or_else(|| "MSI MS-7D99 USB HID device (1462:7D99) not found or busy".to_string())?;

        let mut packet = [0u8; PACKET_185_LEN];
        packet[0] = REPORT_ID_185;
        // Read current state first so untouched zones/flags remain intact
        let _ = unsafe { HidD_GetFeature(h, packet.as_mut_ptr() as *mut _, PACKET_185_LEN as u32) };

        patch_feature_packet_185_target(&mut packet, cfg, target, save_to_flash);

        let ok = unsafe { HidD_SetFeature(h, packet.as_mut_ptr() as *mut _, PACKET_185_LEN as u32) };
        unsafe { CloseHandle(h) };
        if ok != 0 {
            Ok(())
        } else {
            Err("HidD_SetFeature failed on MS-7D99".into())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (cfg, target, save_to_flash);
        Err("MSI HID control requires Windows".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_185_byte_packet_at_exact_openrgb_offsets() {
        let mut pkt = [0u8; PACKET_185_LEN];
        let cfg = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::Static,
            speed: 50,      // Medium -> 1
            brightness: 80, // Level 8 -> 8 << 2 = 32 -> 33 total
            color: [34, 211, 238],
            color2: [168, 85, 247],
        };
        patch_feature_packet_185(&mut pkt, &cfg, false);

        assert_eq!(pkt[0], 0x52);
        // JRGB1 at offset 1
        assert_eq!(pkt[OFFSET_JRGB1], 1); // MSI_MODE_STATIC
        assert_eq!(&pkt[OFFSET_JRGB1 + 1..OFFSET_JRGB1 + 4], &[34, 211, 238]);
        assert_eq!(pkt[OFFSET_JRGB1 + 4], 1 | (8 << 2));
        assert_eq!(pkt[OFFSET_JRGB1 + 8], 0x80); // USE_CUSTOM_COLOR
        // JARGB_V2_1 at offset 31 + default LED count 100
        assert_eq!(pkt[OFFSET_JRAINBOW1], 1);
        assert_eq!(pkt[OFFSET_JRAINBOW1 + 10], 100);
        // JARGB_V2_2 at offset 42
        assert_eq!(pkt[OFFSET_JRAINBOW2], 1);
        assert_eq!(pkt[OFFSET_JRAINBOW2 + 10], 100);
        // Save byte at 184
        assert_eq!(pkt[OFFSET_SAVE_DATA], 0);
    }

    #[test]
    fn single_header_patch_preserves_other_headers() {
        let mut pkt = [0u8; PACKET_185_LEN];
        pkt[OFFSET_JRGB1] = 2; // existing Breathing on JRGB1
        pkt[OFFSET_JRAINBOW2] = 26; // existing RainbowWave on JARGB_V2_2
        let cfg = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::Static,
            speed: 50,
            brightness: 100,
            color: [10, 20, 30],
            color2: [0, 0, 0],
        };
        patch_feature_packet_185_target(&mut pkt, &cfg, MsiHeaderTarget::JargbV2_1, false);
        assert_eq!(pkt[OFFSET_JRGB1], 2, "JRGB1 must stay untouched");
        assert_eq!(pkt[OFFSET_JRAINBOW1], 1, "JARGB_V2_1 must update to Static");
        assert_eq!(pkt[OFFSET_JRAINBOW2], 26, "JARGB_V2_2 must stay untouched");
    }

    #[test]
    fn disabled_zone_sets_mode_disable_and_zero_brightness() {
        let cfg = ZoneLightingConfig {
            enabled: false,
            effect: RgbEffect::RainbowWave,
            speed: 100,
            brightness: 100,
            color: [255, 0, 0],
            color2: [0, 0, 255],
        };
        let z = encode_zone_data(&cfg);
        assert_eq!(z[0], 0); // MSI_MODE_DISABLE
        assert_eq!(z[4] >> 2, 0); // brightness 0
    }
}
