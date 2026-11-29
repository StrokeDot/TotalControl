Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-015
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-014

## What I did (exact files)
- Verified PANDORA BIOS update **`A.D0 → A.H0`** (`08/25/2026`) live on `PRO B760M-A WIFI (MS-7D99)` and logged the PC change in `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-048.md`.
- Researched `i7-14700KF + MSI PRO B760M-A WIFI + AIO` high-temp / loud-fan reports on Reddit (`r/MSI_Gaming`, `r/overclocking`, `r/buildapc`) and checked Windows Power Plan (`Balanced`, min 5% / max 100%).
- Built and installed **Total Control v0.7.4** (`d:\Programs\TotalControl\TotalControl.exe`, 8,179,712 bytes, SHA-256 verified; backups kept: `TotalControl-0.7.3-backup.exe`, `TotalControl-0.7.2-backup.exe`):
  - `src/core/engine.rs`: Added 3 flat constant-speed **Steady** modes (`SteadySilent` 40% Radiator / 72% Pump, `SteadyBalanced` 55% / 82%, `SteadyCool` 72% / 92%) with `95°C` thermal safety guard; genuinely lowered `Quiet (Auto)` curve (`44%@75°C`, `56%@84°C`); raised `EMERGENCY_CPU_TEMP_C` from `92°C` to `95°C` so brief 14th-gen spikes don't hijack Quiet/Steady modes; added automatic `last_mode` detection + `mode_snap_ticks = 3` (`35%/tick` fast transition) + `on_mode_changed()` so clicking any preset changes fan speed immediately. Added 2 unit tests (`switching_to_quiet_drops_fan_speed_immediately`, `steady_modes_hold_constant_speed_with_thermal_guard`).
  - `src/core/hardware/mod.rs`: Exposed `notify_cooling_mode_changed()`.
  - `src/ui/mod.rs`: Added `set_cooling_mode()` (updates active profile, snaps engine, polls/writes hardware immediately, and shows clear toast feedback).
  - `src/ui/dashboard.rs` & `src/ui/views.rs`: Wired Dashboard Cooling dropdown, Active Profile switcher, and Cooling page preset rows (**Auto (Temp-Driven)** + **Steady (No Revving)** + live mode description) to immediate apply.
  - `Cargo.toml` / `Cargo.lock`: Bumped version `0.7.3 → 0.7.4`.

## Current state
**NOT PUSHED:** local `main` commits through `a24bd25` (no remote configured yet).
- **Verified:** `cargo test` **34 passed, 0 failed, 0 warnings**; `cargo build --release` **0 warnings** (18.99 s).
- **Installed locally:** `d:\Programs\TotalControl\TotalControl.exe` is **v0.7.4** (not launched). Rollback: replace with `TotalControl-0.7.3-backup.exe`.
- **BIOS:** `A.H0` (`08/25/2026`) active on PANDORA (`PC\handoffs\HANDOFF-048.md`).
- **Active investigation:** Fixing PANDORA's persistently high i7-14700KF temperatures ("since ever") — moving to systematic BIOS (`CPU Lite Load` + `IA CEP` + PL1/PL2) and/or AIO coldplate check.

## Decisions and why
- Kept existing `CoolingMode` enum variant names (`Quiet`, `Balanced`, `Performance`, `Custom`) untouched and appended `SteadySilent`, `SteadyBalanced`, `SteadyCool` so existing `%LOCALAPPDATA%\TotalControl\config.json` loads with zero migration issues.
- Raised `EMERGENCY_CPU_TEMP_C` to `95°C` (i7-14700KF TjMax is `100°C`) so normal 92°C spikes don't override `Quiet`/`Steady` modes to 100%, while still preserving hard thermal protection.

## Open problems
- i7-14700KF on PANDORA has run hot ("since ever"): need to test MSI BIOS `CPU Lite Load` (e.g. Mode 9 → 7/6 + `IA CEP` Disabled) and verify idle vs load temps; if idle at <5% CPU still sits >65–70°C, inspect AIO mount/paste/pump physically.
- Phone Monitor pairing on port `8574`, optional LAN/Bluetooth driver updates, and final GitHub repo + installer + in-app updater test remain for later.

## Next steps (in order)
1. Owner launches **Total Control v0.7.4** (Run as Administrator) to test **Steady Silent / Balanced / Cool** and instant **Quiet (Auto)** response, and reports current idle CPU temp & CPU %.
2. Guide owner step-by-step through the MSI BIOS **`CPU Lite Load` + `IA CEP` + Power Limits** fix (with `PC\handoffs\HANDOFF-049.md` after any BIOS tweak) and verify temp drop; if idle is still high at <5% load, walk through the quick physical AIO check (tube heat check / coldplate mount & paste).
3. Only after owner's explicit OK: disable MSI services (if requested), build installer, push to GitHub, and verify in-app updater.

## Key files
- `src/core/engine.rs` — `CoolingMode` (Auto + Steady), instant mode-change snap, 95°C guard, 34 unit tests
- `src/ui/mod.rs`, `src/ui/dashboard.rs`, `src/ui/views.rs` — immediate `set_cooling_mode()` & 2-row Auto/Steady preset UI
- `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-048.md` — BIOS `A.D0 → A.H0` record
