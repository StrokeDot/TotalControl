Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-010
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-009

## What I did
- **Verified `NCT6687D` `set_fan_duty()` & `NVML` `set_fan_duty()` byte-for-byte** against LibreHardwareMonitor's `LHM_Nct677X.cs` before enabling live hardware fan control.
- **Built safe AIO Pump & automatic temperature-reactive cooling (`v0.6.0`):**
  - Added dedicated `preset_pump_curve(mode)` in [engine.rs](file:///d:/Programs/TotalControl/src/core/engine.rs) and enforced a **hard 65% minimum floor** on `nct6687d/0` (`CPU_FAN1` = AIO Pump, stalls <36%, max 4,000 RPM) in [hardware/mod.rs](file:///d:/Programs/TotalControl/src/core/hardware/mod.rs):
    - Quiet: `40°C → 65%`, `62°C → 78%`, `78°C → 100%`
    - Balanced: `40°C → 72%`, `58°C → 86%`, `75°C → 100%`
    - Performance: `35°C → 82%`, `55°C → 95%`, `70°C → 100%`
  - **Critical bug caught & fixed by new unit test (`aio_pump_never_drops_below_safe_floor`):** in `step_towards()`, `stop_pct == 0.0` previously computed `effective_stop = start_pct - 1.0`, which could have shut off a non-zero-floor pump! Fixed so zero-RPM stop is ONLY allowed when `min_pct == 0.0 && stop_pct > 0.0`.
  - Renamed default motherboard labels accurately in [nct6687d.rs](file:///d:/Programs/TotalControl/src/core/hardware/nct6687d.rs): `AIO Pump` (`CPU_FAN1`) and `Radiator Fans` (`PUMP_FAN1`).
  - Added `last_written_pwm` change-detection in [nct6687d.rs](file:///d:/Programs/TotalControl/src/core/hardware/nct6687d.rs) so the 100 ms EC config handshake only runs when PWM actually changes (keeping UI silky 60 FPS!).
  - Added 1-click **"Enable Auto Cooling"** button inside the Cooling card ([dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs), [ui/mod.rs](file:///d:/Programs/TotalControl/src/ui/mod.rs)) when `FanControl.Service` is stopped, plus clean BIOS/GPU restore when toggling Live Fan Control OFF ([views.rs](file:///d:/Programs/TotalControl/src/ui/views.rs)).
- **Installed `v0.6.0` locally** (`TotalControl.exe`, 7.37 MB, backed up `v0.5.2` → `TotalControl-0.5.2-backup.exe`; GUI NOT launched).
- **Read `D:\Programs\AI RECORDS\PC\RULES.md` + `HANDOFF-046.md` and recorded FanControl "before" state:**
  - `FanControl.Service`: `Running`, `StartType = Automatic` (PID `5724`)
  - `FanControl.exe`: not running
  - Scheduled Task `FanControl`: `Ready`

## Current state
NOT PUSHED: `d2d6e57` .. `78c0fa2` (+ this handoff commit).
- `cargo test`: **27 passed, 0 failed, 0 warnings**.
- `cargo build --release`: clean in 18.4s, **0 warnings**.
- Installed binary: `d:\Programs\TotalControl\TotalControl.exe` (**v0.6.0**, 7.37 MB; NOT launched).
- Backups kept next to it: `TotalControl-0.5.2-backup.exe` and `TotalControl-0.5.1-backup.exe`.
- `FanControl.Service` is still `Running` (`Automatic`) — waiting for owner to run the reversible Terminal (Admin) stop command (agent sandbox cannot UAC-elevate), after which `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md` will be written immediately.

## Decisions and why
- Hard-floored `AIO Pump` (`nct6687d/0`) at `>= 65%` and blocked zero-RPM stop whenever `min_pct > 0` so the AIO liquid pump can never stall even in Quiet mode.
- Kept FanControl installed and reversible (`Stop-Service` + `Manual` start type) for this test instead of uninstalling, per `PC\RULES.md` minimal-change rule.

## Open problems
- Waiting for owner to run the Terminal (Admin) command to stop `FanControl.Service`, test Total Control v0.6.0 live auto-cooling, and confirm how CPU temp & all 4 fans respond!

## Next steps (in order)
1. As soon as owner stops `FanControl.Service`, verify via `Get-Service FanControl.Service` and immediately create `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md`.
2. Review owner's live auto-cooling test results (AIO Pump, Radiator Fans, GPU Fans 1 & 2 ramping smoothly with temperature, and whether CPU temp drops significantly once AIO pump & radiator fans are no longer pinned at 40–45%!).
3. Continue remaining UI polish layers, installer packaging, and GitHub push when requested.

## Key files
- [engine.rs](file:///d:/Programs/TotalControl/src/core/engine.rs) — `preset_pump_curve` + zero-stop safety guard + `aio_pump_never_drops_below_safe_floor` test
- [nct6687d.rs](file:///d:/Programs/TotalControl/src/core/hardware/nct6687d.rs) — Change-only EC PWM writes + `AIO Pump` / `Radiator Fans` labels
- [hardware/mod.rs](file:///d:/Programs/TotalControl/src/core/hardware/mod.rs) — 65% pump hard floor + `last_fan_error` reporting
- [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs) — 1-click `"Enable Auto Cooling"` button when FanControl is stopped
