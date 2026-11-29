Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-009
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-008

## What I did
- **Verified exact physical fan mapping from owner's FanControl config** (`C:\Program Files (x86)\FanControl\Configurations\userConfig.json`, read-only):
  - `CPU Fan` (`CPU_FAN1` / `/lpc/nct6687d/control/0`): **AIO water pump** (stops below 36%, `2,311 RPM` at 40%, max `4,000 RPM` at 100%) — currently locked by FanControl to Manual `40%` (`2,400 RPM`).
  - `Pump Fan` (`PUMP_FAN1` / `/lpc/nct6687d/control/1`): **Radiator / case fans** (`520 RPM` at 10%, max `1,970 RPM` at 100%) — currently locked by FanControl to Manual `45%` (`1,125 RPM`).
  - `GPU Fan 1` (`45%`, `1,631 RPM`) & `GPU Fan 2` (`40%`, `1,460 RPM`) — currently locked by FanControl to Manual `45%` & `40%`.
  - Confirmed `CPU 91°C` in owner's screenshot came genuinely from `Intel Package MSR (0x1B1)` (likely exacerbated by FanControl holding the AIO pump at a fixed 40% just above its 36% stall threshold and radiator fans fixed at 45%).
- **Fixed right-edge horizontal overflow, VRAM tile clipping, bottom clipping & fan RPM/% spacing (`v0.5.2`)** ([dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs)):
  - Zeroed outer `item_spacing.x` inside the Middle 3-column `ui.horizontal_top` and Live Performance `ui.horizontal_top` containers so `egui` stops double-counting `item_spacing` around `add_space()`, eliminating the ~40 px right-edge overflow that clipped the Phone bezel and `VRAM` tile.
  - Slightly compacted Live Performance chart/tile height (`78 px`) so the bottom status pills fit cleanly without bottom clipping.
  - Adjusted fan wheel to `56×56` px and tightened inner margins so `2,400 RPM` and `40%` have crisp separation.
- **Installed `v0.5.2` locally** after owner closed the running v0.5.1 window:
  - Backed up `v0.5.1` to `TotalControl-0.5.1-backup.exe` (7.37 MB), pruned `0.4.0`, installed `TotalControl.exe` (`v0.5.2`, 7.37 MB; NOT launched).

## Current state
NOT PUSHED: `d2d6e57` .. `eaaf3f7` (+ this handoff commit).
- `cargo test`: **26 passed, 0 failed, 0 warnings**.
- `cargo build --release`: clean, **0 warnings**.
- Installed binary: `d:\Programs\TotalControl\TotalControl.exe` (**v0.5.2**, 7.37 MB; NOT launched).
- Backups kept next to it: `TotalControl-0.5.1-backup.exe` and `TotalControl-0.5.0-backup.exe`.
- `target\` size: **1.44 GB** (well under 5 GB limit).

## Decisions and why
- Zeroing `item_spacing.x` on explicit-width `horizontal_top` rows gives exact deterministic pixel budgets across all window sizes so right-hand cards (Phone bezel and `VRAM` tile) never clip against the scrollbar or card border.
- Noted critical hardware safety detail for future fan cutover: `CPU_FAN1` is the AIO pump (stalls `< 36%`, max `4,000 RPM`), so when Total Control takes over fan control we must enforce a safe pump minimum (~60–70%+) and label channels clearly (`AIO Pump (CPU_FAN1)` / `Radiator Fans (PUMP_FAN1)` or editable names).

## Open problems
- Awaiting owner's visual confirmation that the right-edge red-box overflow and bottom clipping are completely gone in `v0.5.2`, then ready for the next UI layer (e.g., Motherboard studio visual / Hero banner / Fan auto-curve cutover).

## Next steps (in order)
1. Confirm `v0.5.2` layout looks clean with zero right-edge or bottom clipping.
2. Continue layer-by-layer polish on whatever layer the owner picks next (or address the AIO pump / radiator fan auto-cooling setup so the CPU runs much cooler once ready for fan takeover).
3. After UI layers & hardware takeover are approved: retire conflicting services (with explicit OK + `D:\Programs\AI RECORDS\PC\handoffs\` entry), build Windows installer, and push to GitHub when asked.

## Key files
- [dashboard.rs](file:///d:/Programs/TotalControl/src/ui/dashboard.rs) — Exact-budget Middle 3-column & Live Performance horizontal layouts + clean fan card spacing
- [logo.rs](file:///d:/Programs/TotalControl/src/ui/logo.rs) — 60 FPS GPU-rotated fans & clickable SVG-look 2-stick RAM
- [userConfig.json](file:///C:/Program%20Files%20(x86)/FanControl/Configurations/userConfig.json) — Reference calibration read-only showing `CPU_FAN1` = 4,000 RPM AIO pump (stalls <36%) & `PUMP_FAN1` = 1,970 RPM fans
