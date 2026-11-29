Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-008
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-007

## What I did
- **Fixed inaccurate `100%` / `30%` frozen fan gauges & bars (`v0.5.1`)** ([dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs), [views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs), [logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs)):
  - **Root cause found:** Dashboard Cooling card was rendering `fan.target_percent` (our unapplied auto curve target, which sat at `100%` on CPU/Pump and `30%` on GPU while `FanControl.Service` was in control!) instead of `fan.current_percent` (the **real live hardware PWM %** read directly from `NCT6687D` `0x160..0x167` and NVIDIA `NVML` — e.g. `45%` & `40%` on GPU Fan 1/2).
  - Switched both Dashboard Cooling cards and the Cooling page bars to display **`fan.current_percent`** (real live hardware PWM %) so every fan's `%` and bar moves accurately with real hardware effort.
  - Stopped showing red `Thermal Boost 100%` in Monitor Only mode (`enable_fan_control == false` or `FanControl.Service` running); now only shows when Total Control is actively driving fans.
  - Added the live `cpu_temp_source` tag in the Cooling footer (`CPU XX°C (<source>)`) so we can immediately see whether CPU temp came from `Intel Package MSR (0x1B1)` or `NCT6687D EC Fallback`.
  - Refined `fan_angular_velocity_rad_s(rpm)` (`(rpm/1000)^1.25 * 1.9`, clamped `0.65..8.0` rad/s) so a calm `1,100 RPM` fan visibly spins >2× slower than a high-effort `2,400 RPM` fan at 60 FPS and scales smoothly as RPM changes.
  - Fixed `2,414 RPM100%` touching text by adding clean spacing between RPM and `%`.

## Current state
NOT PUSHED: `d2d6e57` .. `c0d6feb` (+ this handoff commit).
- `cargo test`: **26 passed, 0 failed, 0 warnings** (includes `>2x` RPM angular-velocity contrast check).
- `cargo build --release`: succeeded in 16.0s, **0 warnings**.
- Installed binary: `d:\Programs\TotalControl\TotalControl.exe` (**v0.5.1**, 7.37 MB; NOT launched).
- Backups kept next to it: `TotalControl-0.5.0-backup.exe` (7.37 MB) and `TotalControl-0.4.0-backup.exe` (7.20 MB); pruned `0.3.0`.
- `target\` size: **1.44 GB** (well under 5 GB limit).

## Decisions and why
- Displaying real hardware `current_percent` (actual motherboard/GPU PWM %) instead of unapplied `target_percent` guarantees the Cooling bars and `%` readouts always match what the fans are actually doing right now — both in Monitor Only mode and once Total Control takes over.

## Open problems
- Awaiting owner's check of `v0.5.1`:
  1. Confirm the 4 fan percentages/bars now move accurately with real hardware PWM/RPM and the spin speed visibly differs by RPM/effort.
  2. Check what `cpu_temp_source` prints at the bottom of the Cooling card (`Intel Package MSR (0x1B1)` vs `NCT6687D EC Fallback`) if CPU temp still spikes near 90°C.
  3. Confirm Layer 1 (4 fans + SVG clickable 2-stick RAM) looks good before moving to Layer 2.

## Next steps (in order)
1. Get owner's feedback on `v0.5.1` fan accuracy + RPM-driven 60 FPS spin + SVG RAM interaction.
2. Move to Layer 2 (next visual layer the owner selects, e.g., Motherboard studio visual / Phone card / Hero banner).
3. After UI layers are approved: safe live fan cutover, service cleanup (with explicit OK + PC handoff), Windows installer, and GitHub push when asked.

## Key files
- [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs) — Real `current_percent` live PWM readout & bar, spacing fix, Monitor-Only status fix
- [logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs) — Non-linear RPM-proportional 60 FPS `fan_angular_velocity_rad_s`
- [views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs) — Cooling page showing `Live XX% (Target YY%)`
