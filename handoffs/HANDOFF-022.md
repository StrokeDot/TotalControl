Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-022
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-021

## What I did (exact files)
- Completed live read-only thermal & process spike investigation on PANDORA (logged in `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-056.md` & `HANDOFF-057.md`): confirmed `MSI MAG CORELIQUID C240` (`APL242512V`, S/N `3067ZW2R1181310314002037`) blows room-temperature exhaust air while CPU hits `89–100°C` at `3.5–12.6%` CPU load (`4,000 RPM` pump) — owner is registering it with MSI for RMA.
- Implemented the owner's **Sustained-Heat Thermal Guard Protocol** in `src/core/engine.rs`:
  - Added `ThermalGuardState` per fan channel so brief spikes (`< 6 s` at `>= 95°C` or `< 3 s` at `>= 99°C`) leave fans completely steady instead of tripping an instant 1-second 100% slam.
  - When heat stays sustained (`6+` consecutive seconds at `>= 95°C`, or `3+` consecutive seconds at `>= 99°C`, or GPU `>= 86°C` for `4+` s), `step_towards` smoothly ramps duty up (`+12%/s`, `EMERGENCY_RAMP_STEP_PCT`) instead of slamming in 1 tick.
  - Added hysteresis hold/release (`< 88°C` for `4` consecutive seconds on CPU; `< 80°C` for `4` s on GPU) so fans never yo-yo `100% ↔ 55%`.
  - Updated `Steady*` mode descriptions in `CoolingMode::description`.
  - Updated and added automated unit tests (`thermal_emergency_ignores_brief_spikes_and_ramps_on_sustained_heat`, `critical_99c_engages_after_3_seconds_not_on_single_spike`, `steady_modes_hold_constant_speed_with_thermal_guard`).
- Bumped version to `0.8.6` in `Cargo.toml` and `installer/TotalControl.iss`.
- Verified: `cargo test` **45 passed, 0 failed**, `cargo build --release` **0 warnings** (`Embedded requireAdministrator manifest verified: True`), Inno Setup 6 compiled `dist/TotalControl-Setup-0.8.6.exe` (`5.44 MB`; kept `TotalControl-Setup-0.8.5.exe` as rollback, removed `0.8.4`).

## Current state
- **NOT PUSHED:** `d095bf7` (v0.8.1), `fda5a5f` (v0.8.2), `1673e46` (v0.8.3), `787933e` (v0.8.4), `666e914` (HANDOFF-020), `26d30f0` (v0.8.5), `2447649` (HANDOFF-021), `aec7b5d` (v0.8.6 Sustained-Heat Thermal Guard).
- Latest installer ready for owner test: `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.6.exe` (rollback: `TotalControl-Setup-0.8.5.exe`).

## Decisions and why
- Kept `ThermalGuardState` inside each `ChannelControllerState` (which ticks once per 1-second poll) so CPU/AIO and GPU channels track independent sustained streaks without multi-channel over-counting, and unit tests exercise the exact runtime state machine.
- Chose `+12%/s` smooth emergency ramp instead of an instant 1-tick jump to `100%` so even genuine sustained heat sounds controlled rather than jarring.

## Open problems
- Owner is locating the physical `CHK` code on the MAG CoreLiquid C240 radiator to finish MSI warranty registration / RMA.
- Owner has not yet tested `v0.8.6` live acoustics (plus `v0.8.5` industrial iconography & `v0.8.4` Sleep/Wake RAM RGB blackout).
- Local commits `v0.8.1`..`v0.8.6` remain unpushed pending owner OK.

## Next steps (in order)
1. Owner installs `dist/TotalControl-Setup-0.8.6.exe` and tests calmer fan behavior on brief spikes, `v0.8.5` iconography, and Sleep/Wake DDR5 RAM blackout.
2. Adjust any icon or cooling timing tweaks if requested.
3. Once owner confirms OK, push `main` to GitHub (`StrokeDot/TotalControl`) and publish the matching GitHub Release (`TotalControl-Setup-<ver>.exe` + `TotalControl.exe`).
4. Test on wife's Acer laptop & Phone Monitor pairing (`port 8574`).

## Key files
- `src/core/engine.rs` (`ThermalGuardState`, sustained-heat & hysteresis protocol)
- `dist/TotalControl-Setup-0.8.6.exe`
- `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-056.md`, `HANDOFF-057.md`
