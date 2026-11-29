Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-005
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-004

## What I did
- **Motherboard SMBIOS Type 17 RAM auto-detection** ([win_sys.rs](file:///d:/Programs/TotalControl/src/core/hardware/win_sys.rs), [hardware/mod.rs](file:///d:/Programs/TotalControl/src/core/hardware/mod.rs), [config.rs](file:///d:/Programs/TotalControl/src/core/config.rs), [main.rs](file:///d:/Programs/TotalControl/src/main.rs)):
  - Added pure-Rust `GetSystemFirmwareTable(RSMB)` parser (`parse_smbios_ram_sticks` + `detect_installed_ram_sticks`) returning ONLY physically populated DIMM modules with real slot name, manufacturer, part number, capacity, DDR type, and speed.
  - Verified live on PANDORA: `2x32 GB DDR5-4800 (Team Group Inc UD5-6000)` in `DIMMA2` and `DIMMB2` (NOT G.Skill Trident Z5, and NOT 4 sticks).
  - Replaced manual `2x32 GB / 4 Sticks` buttons with automatic `Profile::sync_ram_stick_count(detected_count)` so the UI offers strictly what the motherboard reports — no more, no less.
- **Fixed RAM stick color picking & ENE SMBus hardware driver** ([logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs), [ene_ram.rs](file:///d:/Programs/TotalControl/src/core/rgb/ene_ram.rs), [rgb/mod.rs](file:///d:/Programs/TotalControl/src/core/rgb/mod.rs), [ui/mod.rs](file:///d:/Programs/TotalControl/src/ui/mod.rs), [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs), [views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs)):
  - Fixed `live_zone_color()` where `Flashing` (and rainbow modes) ignored `cfg.color` and rendered rainbow instead.
  - Added `apply_picked_color()` + `neon_color_picker_row()` (full RGB picker + 6 instant neon swatches) that automatically switches rainbow-only effects (`SpectrumCycle`, `RainbowWave`, `ColorShift`, `Off`) to `Static` when picking a color so the change is immediately visible.
  - Added 1-click `"Enable Live RGB"` button directly inside the Motherboard & RAM lighting cards/pages (conflict-guarded against `Mystic_Light_Service` / `LightKeeperService`) plus throttled live hardware apply on change.
  - Upgraded `ene_ram.rs` to OpenRGB's full safe ENE DRAM scan list (`0x70..=0x77, 0x4F, 0x66, 0x67, 0x39..=0x3D`), exact `0xA0..=0xAF` signature verification + Micron check + dynamic `0x1C02` LED count + OpenRGB apply sequence (`DIRECT=0` + `APPLY`, `MODE`/`SPEED`/`DIR` + `APPLY`, `R,B,G` colors + `APPLY`).
- **Mockup-faithful dark-neon UI upgrade (`v0.3.0`)** ([logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs), [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs), [views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs), [charts.rs](file:///d:/Programs/TotalControl/src/ui/charts.rs), [icons.rs](file:///d:/Programs/TotalControl/src/ui/icons.rs), [ui/mod.rs](file:///d:/Programs/TotalControl/src/ui/mod.rs)):
  - Replaced flat 2D vertical RAM bars with **3D isometric angled glowing DDR5 RAM sticks** stacked in perspective (showing ONLY detected sticks `DIMMA2` & `DIMMB2`), directly clickable with animated cyan-to-pink outline and sweeping diffuser pulse.
  - Upgraded Motherboard Lighting visual to deep architectural dark-metallic scene with diagonal luminous VRM light strip & glowing center logo block.
  - Added custom `neon_slider()` (purple-to-pink glowing track + white glowing thumb knob), bottom-left sidebar aurora wave, vertical dividers + CPU/GPU/RAM/Shield icons on top strip, glowing smartphone bezel with top speaker notch for Phone Monitor, area-filled neon Live Performance curves, and 4-across horizontal neon stat tiles.

## Current state
NOT PUSHED: `d2d6e57`, `d970273`, `81239d1`, `bb72cd9`, `e0d5385`, `05b2f2a`, `ce38cf7` (+ this handoff commit).
- `cargo test`: **25 passed, 0 failed, 0 warnings** (includes live SMBIOS Type 17 test & `apply_picked_color`/`Flashing` test).
- `cargo build --release`: succeeded cleanly in 15.0s, **0 warnings**.
- Installed binary: `d:\Programs\TotalControl\TotalControl.exe` (v0.3.0, **7.19 MB**; NOT launched per testing rules).
- Backups next to it: `TotalControl-0.2.0-backup.exe` (7.15 MB) and `TotalControl-0.1.0-backup.exe` (6.95 MB).
- `target\` size: **1.35 GB** (well under 5 GB limit).
- Services on PANDORA right now: `Mystic_Light_Service` Stopped, `LightKeeperService` Stopped, `FanControl.Service` Running, `MSI_Center_Service` Running (no PC changes made).

## Decisions and why
- Used Win32 `GetSystemFirmwareTable(RSMB)` instead of WMI/PowerShell so RAM hardware detection is pure Rust, <1 ms, requires zero admin rights, and automatically adapts if the owner adds sticks later.
- Kept Safe Monitor Mode (`enable_rgb_control: false`) as default on fresh install, but surfaced a conflict-safe 1-click `"Enable Live RGB"` button directly in the RAM & Motherboard cards so the owner can immediately test real hardware lighting without digging into Settings.

## Open problems
- Need owner's live elevated test of `v0.3.0` to verify:
  1. New 3D angled RAM sticks & mockup-aligned visual polish.
  2. Clicking `"Enable Live RGB"` while elevated actually changes the physical Team Group `UD5-6000` DDR5 sticks' colors over ENE SMBus (or reports exact `ram_detail` diagnostic if `UD5-6000` uses a different controller / needs cold-boot `0x77` remap).
- Hardware fan cutover (`FanControl.Service` & `MSI_Center_Service` retirement) and GitHub repo/release remain paused until owner approves.

## Next steps (in order)
1. Review owner's visual & live RAM RGB hardware test results on `TotalControl.exe` v0.3.0 (elevated).
2. If physical Team Group `UD5-6000` sticks do not respond to ENE `0x70..=0x77` scan, inspect elevated `--diagnostics` output (check whether sticks sit unmapped at `0x77` or use a different SMBus address/chip) and refine the driver.
3. Once owner confirms UI + live RGB + live fan takeover, stop/disable conflicting services (with explicit OK + `D:\Programs\AI RECORDS\PC\handoffs\` entry), package Windows installer, and push to GitHub when asked.

## Key files
- [win_sys.rs](file:///d:/Programs/TotalControl/src/core/hardware/win_sys.rs) — SMBIOS Type 17 RAM stick detector
- [ene_ram.rs](file:///d:/Programs/TotalControl/src/core/rgb/ene_ram.rs) — OpenRGB-matched ENE SMBus RAM RGB driver
- [logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs) — 3D angled RAM sticks, motherboard scene, neon sliders, color picker & `live_zone_color`
- [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs) — Mockup-aligned main dashboard
- [views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs) — Dedicated Lighting, Cooling, Performance, Phone, Drivers & Settings pages
