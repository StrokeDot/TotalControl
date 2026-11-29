Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-003
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-002

## What I did (exact files)
- Confirmed via LibreHardwareMonitor (`LpcIO.cs` & `Nct677X.cs`) that `NCT6687D` uses chip ID `0xD592`, LDN `0x0B`, BAR `0x60`, big-endian RPM registers across all 16 slots (`0x140..0x15E`), and PWM output registers (`0x160..0x167`, `0xE00..0xE07`).
- Upgraded dynamic real-hardware fan detection (`src/core/hardware/nct6687d.rs`, `src/core/hardware/mod.rs`, `src/core/config.rs`):
  - Scans all 16 `NCT6687D` fan headers and all `NVML` GPU fans, showing only physically detected/spinning fans (removed static placeholder defaults).
  - Added EC CPU fallback temp + PCH/Chipset temp (`0x106`) alongside VRM (`0x104`) and Motherboard (`0x102`).
- Added Windows elevation detection & 1-click **"Relaunch as Administrator"** (`src/core/hardware/win_sys.rs`, `src/ui/dashboard.rs`, `src/ui/views.rs`):
  - Read-only `--diagnostics` proved `PawnIO` (`v0x20000`) returns `0x80070005` (`E_ACCESSDENIED`) when non-elevated; relaunching elevated unlocks `IntelMSR` CPU temp, `NCT6687D` motherboard fans, and `SmbusI801` G.Skill DDR5 RAM RGB.
- Added per-header MSI Motherboard RGB targeting (`src/core/rgb/msi_hid.rs`, `src/core/rgb/mod.rs`, `src/ui/mod.rs`, `src/ui/views.rs`):
  - Supports **All Headers Synced** OR individual `JRGB1`, `JARGB_V2_1`, `JARGB_V2_2` control on `MS-7D99` (`VID_1462&PID_7D99`) with unit test verifying untouched headers are preserved.
  - Verified RTX 4070 Ti SUPER (`SUBSYS_513D1462`) has no Mystic Light RGB MCU, so controllable RGB hardware is `MS-7D99` + `G.Skill Trident Z5 DDR5`.
- Updated `specs/SPEC-001.md` (Q3 settled: extra MSI Center modules dropped) and cleaned up all compiler warnings (0 warnings, 20/20 tests pass).
- Rebuilt optimized `TotalControl.exe` (`6.95 MB`), backed up previous build to `TotalControl-0.1.0-backup.exe`, installed straight to `d:\Programs\TotalControl\TotalControl.exe` (not launched).

## Current state
NOT PUSHED: `d2d6e57`, `d970273`, `81239d1`, plus this session's commit (local `main` only).
- **Important PC service note:** After the owner attempted to open MSI Center, `MSI_Center_Service` is currently `Running`/`Automatic` while `Mystic_Light_Service` and `LightKeeperService` are `Stopped`/`Automatic`. `FanControl.Service` is `Running`/`Automatic`.
- `TotalControl.exe` (`6.95 MB`) is ready for the owner to test safely (defaults to Safe Monitor Mode — zero writes until Takeover toggles are enabled).

## Decisions and why
- Kept runtime "Relaunch as Administrator" button instead of forcing `requireAdministrator` manifest yet so the owner can inspect the UI with or without UAC, then click one button to verify full `PawnIO` (`NCT6687D` + `IntelMSR` + `SmbusI801`) detection.
- Scanned all 16 `NCT6687D` fan channels (`0x140..0x15E`) so any motherboard SYS_FAN header variant on `PRO B760M-A WIFI` is detected automatically.

## Open problems
- Owner hasn't yet run `TotalControl.exe` elevated to verify the live `NCT6687D` fan list and `SmbusI801` G.Skill DDR5 RAM probe on hardware.
- `MSI_Center_Service` should be disabled again (and logged in `D:\Programs\AI RECORDS\PC\handoffs\`) once the owner gives OK.

## Next steps (in order)
1. Owner opens `TotalControl.exe` (and clicks **Relaunch as Administrator**) in Safe Monitor Mode to confirm every actual fan (CPU/Pump/Case/GPU), CPU temp, GPU temp, and RAM RGB detection shows up accurately and the dark-neon UI matches their vision.
2. Disable `MSI_Center_Service` again (with owner OK + PC handoff entry) and, once Total Control's fan & RGB takeover are verified, cleanly retire FanControl and Mystic Light.
3. Add native Windows tray minimize + Start-with-Windows Scheduled Task (silent elevated launch) once core testing passes.

## Key files
- `d:\Programs\TotalControl\TotalControl.exe` (6.95 MB) & `TotalControl-0.1.0-backup.exe`
- `src/core/hardware/nct6687d.rs` — full 16-header NCT6687D probe & PWM controller
- `src/core/rgb/msi_hid.rs` — per-header & synced MS-7D99 185-byte HID controller
- `src/core/hardware/win_sys.rs` — elevation detection & UAC relaunch helper
