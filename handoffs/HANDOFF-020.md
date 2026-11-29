Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-020
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-019

## What I did (exact files)
- Investigated why DDR5 RAM RGB stayed lit during Windows Sleep on PANDORA (`powercfg /a` confirmed `Standby (S3)` Suspend-to-RAM keeps the single 5V DIMM rail powered with no separate LED sleep pin).
- Added thread-safe Sleep/Wake & Startup RGB blackout/restore controller (`SleepRgbController`, `SleepRgbSnapshot`, `blackout_zone_config`) in `src/core/rgb/mod.rs` with 2 new unit tests (`blackout_config_turns_off_both_ene_and_msi_without_flash_write`, `sleep_rgb_controller_respects_safety_guards_and_deduplicates_wake`).
- Shared `PawnIo` as `Option<Arc<PawnIo>>` in `src/core/hardware/mod.rs` (`pawnio_arc()`) so the Win32 power-event thread can run synchronous SMBus writes safely.
- Added `WM_POWERBROADCAST` + `RegisterSuspendResumeNotification` (covers both `S3` Desktops and `S0ix` Modern Standby Laptops) in `src/core/tray.rs`:
  - `PBT_APMSUSPEND`: synchronously writes `Mode = Off` + `[0, 0, 0]` (volatile only, zero DIMM/motherboard flash wear) before Windows cuts power.
  - `PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`: deduplicated (3 s window), waits ~1.2 s for Intel I801 SMBus / USB HID to settle (with 1 automatic retry), restores active RGB profile, and sends `TrayCommand::SystemResumed` to refresh fans/sensors.
- Added `turn_off_rgb_on_sleep: bool` (defaults to `true`, backwards-compatible with older `config.json`) in `src/core/config.rs` + migration test.
- Wired `SleepRgbController`, `apply_rgb_on_startup` (now runs asynchronously on launch so window opens with zero delay), and `TrayCommand::SystemResumed` in `src/ui/mod.rs`.
- Added Settings checkbox **"Turn off DDR5 RAM & Motherboard RGB when PC goes to Sleep (auto-restores on Wake)"** in `src/ui/views.rs`.
- Silenced minor unused-field warning on `DriverInstallResult` in `src/core/driver_checker.rs` (0 compiler warnings).
- Bumped version to `0.8.4` in `Cargo.toml` and `installer/TotalControl.iss`, added `Win32_System_Power` feature in `Cargo.toml`.
- Built & verified `v0.8.4`: `cargo test` **43 passed, 0 failed**, `cargo build --release` clean (`Embedded requireAdministrator manifest verified: True`), Inno Setup 6 compiled `dist/TotalControl-Setup-0.8.4.exe` (`5.44 MB`, keeping `TotalControl-Setup-0.8.3.exe` as rollback; removed `0.8.2`). `target/` size: `2.44 GB`.

## Current state
- **NOT PUSHED:** `d095bf7` (v0.8.1), `fda5a5f` (v0.8.2), `1673e46` (v0.8.3 + HANDOFF-019), `787933e` (v0.8.4 Sleep/Wake & Startup RGB).
- Latest installer ready for owner test: `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.4.exe` (rollback: `TotalControl-Setup-0.8.3.exe`).
- Owner installed `v0.8.3` into `C:\Program Files\Total Control` and noted UI still needs some improvements ("need improvoments but we are going there") — specifics not shared yet.

## Decisions and why
- Ran `on_suspend_sync()` **synchronously inside `WM_POWERBROADCAST(PBT_APMSUSPEND)`** instead of posting to `egui::Context` because a tray-hidden window may not tick before S3 cuts power; Windows waits up to 2 s for `PBT_APMSUSPEND` to return, and volatile ENE SMBus + MSI HID `Off` writes complete in ~30–60 ms.
- Registered `RegisterSuspendResumeNotification` in addition to top-level `WM_POWERBROADCAST` so Sleep/Wake works on both S3 desktops (PANDORA) and Modern Standby laptops (wife's Acer).
- Never writes `ENE_SAVE_VAL (0xAA)` or MSI `save_to_flash` on sleep/wake to avoid flash/EEPROM wear.

## Open problems
- Owner has not yet tested `v0.8.4` real S3 Sleep/Wake on PANDORA (especially verifying that both DDR5 sticks turn dark on Sleep and restore cleanly ~1.2 s after Wake).
- Owner's list of `v0.8.3` UI improvements is still pending.
- Local commits `v0.8.1`..`v0.8.4` are unpushed pending owner OK.

## Next steps (in order)
1. Owner installs `dist/TotalControl-Setup-0.8.4.exe` and tests Sleep → DDR5 RAM lights turn off → Wake → colors & fans restore automatically.
2. Gather owner's `v0.8.3`/`v0.8.4` UI improvement list and implement those refinements.
3. After owner's explicit OK, push `main` to GitHub (`StrokeDot/TotalControl`) and publish the matching GitHub Release with `TotalControl-Setup-<ver>.exe` + `TotalControl.exe`.
4. Test on wife's Acer laptop & test Phone Monitor pairing (`port 8574`).

## Key files
- `src/core/rgb/mod.rs` (`SleepRgbController`, `SleepRgbSnapshot`, `blackout_zone_config`)
- `src/core/tray.rs` (`WM_POWERBROADCAST`, `RegisterSuspendResumeNotification`)
- `src/core/config.rs` (`turn_off_rgb_on_sleep`)
- `src/ui/mod.rs`, `src/ui/views.rs` (startup RGB apply, wake fan refresh, Settings toggle)
- `dist/TotalControl-Setup-0.8.4.exe`
