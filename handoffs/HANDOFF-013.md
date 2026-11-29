Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-013
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-012

## What I did
- Fixed all 3 exact visual/UX issues reported from the owner's v0.7.1 screenshots:
  1. **`src/ui/views.rs` (Drivers & BIOS layout bug):** `ui.allocate_ui(...)` inside `ui.horizontal_top(...)` inherits `egui`'s horizontal layout, which caused the BIOS Installed/Latest headers to collide horizontally and caused every Hardware Driver card's rows to stack left-to-right off-screen. Replaced every horizontal child allocation with `ui.allocate_ui_with_layout(..., egui::Layout::top_down(egui::Align::Min), ...)` + explicit `ui.vertical(...)` wrappers so BIOS boxes stack cleanly and the 2-column Hardware Driver cards render properly side-by-side with zero overlap or clipping.
  2. **`src/ui/logo.rs` (Hero logo presentation):** Removed the two hard solid circles drawn behind the `TC` logo in `paint_logo_image()` so the crisp neon `TC` triangle sits cleanly on the dark glass hero banner just like the owner's mockup.
  3. **`src/ui/views.rs` (Cooling page `Enable Auto Cooling` banner):** Added a clear top status & action banner to `render_cooling_page()` matching the Dashboard Cooling card — tells you if `FanControl.Service` is still running, shows a prominent **`Enable Auto Cooling`** button once `FanControl.Service` is stopped, and shows **`Auto Cooling Active`** + **`Pause & Restore BIOS`** when running.
- Confirmed from owner's v0.7.1 screenshots that the **live Drivers & BIOS online checks WORKED 100% live**: detected `BIOS A.D0 -> A.H0` (Sep 1, 2026 · 10.2 MB), `Wired Internet (Ethernet)` update (`1125.30.508.2026 -> 1125.31.50.603`), `3 updates available`, and `Graphics Card (621.40)` / `Audio` / `System Power & Security` `Up to Date`!
- Installed locally at `d:\Programs\TotalControl\TotalControl.exe` (**v0.7.2**, 7.79 MB; backed up v0.7.1 to `TotalControl-0.7.1-backup.exe`, kept `TotalControl-0.7.0-backup.exe`).

## Current state
- **NOT PUSHED:** `64104ae` (v0.7.2) + earlier local commits on `main` (no remote configured yet).
- `cargo test`: **31 passed, 0 failed, 0 warnings**.
- `cargo build --release`: **0 warnings** (16.05 s).
- `TotalControl.exe` (v0.7.2) is installed locally and NOT running.
- `FanControl.Service` is STILL `Running / Automatic` (which is why CPU hit `99°C` in screenshot #2 and why `Enable Auto Cooling` had not appeared yet).

## Decisions and why
- Always use `ui.allocate_ui_with_layout(..., egui::Layout::top_down(egui::Align::Min), ...)` whenever allocating card columns inside `ui.horizontal_top(...)` in `egui` — `allocate_ui` inherits horizontal layout direction and causes inner widgets to collide sideways.

## Open problems
- Owner still needs to run `Stop-Service FanControl.Service; Set-Service FanControl.Service -StartupType Manual; Get-Service FanControl.Service` in **Terminal (Admin)** so `Enable Auto Cooling` activates and drops the `99°C` CPU temp. Once run, immediately write `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md`.

## Next steps (in order)
1. Owner runs the 1-line `Stop-Service FanControl.Service` command in **Terminal (Admin)**.
2. Owner launches **v0.7.2** as Administrator, clicks **`Enable Auto Cooling`** (now clearly visible on BOTH the Dashboard Cooling card AND the top of the Cooling (Fans) page!), and checks:
   - CPU temp drops well below `99°C` as `AIO Pump` ramps safely to `≥ 72%`
   - Clean hero logo (no circles behind it)
   - Clean 2-column Drivers & BIOS card layout with zero overlapping text
3. Verify `FanControl.Service` is `Stopped / Manual` and immediately record `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md`.

## Key files
- `d:\Programs\TotalControl\src\ui\views.rs`
- `d:\Programs\TotalControl\src\ui\logo.rs`
- `d:\Programs\TotalControl\TotalControl.exe` (v0.7.2)
