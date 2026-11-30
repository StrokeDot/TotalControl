Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-024
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-023

## What I did (exact files)
- Added **Smooth Tab Transitions + Gliding Active Sidebar Pill** (`src/ui/mod.rs`):
  - Active frosted-violet sidebar pill smoothly glides vertically (`sidebar_pill_y` → `sidebar_pill_rect`) behind the 3D icons & text when switching tabs, snapping & stopping repaints immediately once settled.
  - Content panel performs a silky `180 ms` cubic ease-out cross-fade + `9 px` gentle upward settle on every tab switch (sidebar, topbar, or Dashboard links), costing `0%` GPU once finished.
- Added **Low-GPU / Lite Mode (Laptop Friendly)** (`src/core/config.rs`, `src/ui/logo.rs`, `src/ui/dashboard.rs`, `src/ui/views.rs`, `src/ui/mod.rs`):
  - Added backwards-compatible `#[serde(default)] pub low_gpu_mode: bool` to `AppConfig` (defaults to `false`).
  - Built crisp 1 Hz static radial fan gauge (`paint_lite_fan_gauge` in `src/ui/logo.rs`) replacing 60 FPS GPU-rotated fans on Dashboard & Cooling pages when `low_gpu_mode` is ON.
  - Updated `choose_repaint_interval()` to lock strictly to `1 Hz` (`1000 ms`) whenever `low_gpu_mode` is ON (even while focused on Dashboard/Cooling), freeze sidebar aurora shimmer, and disable tab transitions so older laptops stay near `~0%` GPU.
  - Added Settings toggle in `src/ui/views.rs` with plain-English note confirming Auto-Sleep pauses animations automatically to `~0%` GPU whenever minimized, hidden to tray, or unfocused.
- Fixed the missing `→` (`□`) glyph in Settings (`views.rs:1552` → `->`) and cleaned up the 2 harmless compiler warnings (`dashboard.rs:1082`, `theme.rs:12`) — **0 warnings**.
- Expanded `adaptive_repaint_drops_to_1hz_when_idle_or_minimized` and `adaptive_repaint_stays_smooth_when_focused_on_animated_views` unit tests in `src/ui/mod.rs`.
- Bumped version to `0.8.8` in `Cargo.toml` and `installer/TotalControl.iss`.
- Verified: `cargo test` **46 passed, 0 failed**, `cargo build --release` **0 warnings** (`Embedded requireAdministrator manifest verified: True`), Inno Setup 6 compiled `dist/TotalControl-Setup-0.8.8.exe` (`5.52 MB`; kept `TotalControl-Setup-0.8.7.exe` as rollback, removed `0.8.6`).

## Current state
- **NOT PUSHED:** `d095bf7` (v0.8.1) .. `907a682` (v0.8.8 smooth tab transitions + Low-GPU Lite Mode).
- Latest installer ready for owner test: `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.8.exe` (rollback: `TotalControl-Setup-0.8.7.exe`).

## Decisions and why
- Used a subtle dissolving dark veil (`BG_DEEP` fading over `180 ms`) + `9 px` vertical settle for tab transitions instead of cloning offscreen render targets so it adds zero extra memory/GPU texture allocations and works cleanly across every egui widget.
- Replaced rotating fan textures in Lite Mode with a crisp 1 Hz radial progress arc (`paint_lite_fan_gauge`) showing live `%` at a glance with zero 60 FPS redraws.

## Open problems
- Owner has not yet visually tested `v0.8.8` tab transitions and Low-GPU Lite Mode.
- Local commits `v0.8.1`..`v0.8.8` remain unpushed pending owner OK.

## Next steps (in order)
1. Owner installs `dist/TotalControl-Setup-0.8.8.exe` and tests smooth tab switching + Low-GPU / Lite Mode toggle in Settings.
2. Once owner confirms OK, push `main` to GitHub (`StrokeDot/TotalControl`) and publish the matching GitHub Release (`TotalControl-Setup-<ver>.exe` + `TotalControl.exe`).
3. Test on wife's Acer laptop (try Low-GPU Lite Mode!) & test Phone Monitor pairing (`port 8574`).

## Key files
- `src/ui/mod.rs` (gliding sidebar pill, 180 ms tab fade/settle, `choose_repaint_interval` with `low_gpu_mode`)
- `src/ui/logo.rs` (`paint_lite_fan_gauge`)
- `src/core/config.rs` (`low_gpu_mode`), `src/ui/views.rs` (Settings toggle)
- `dist/TotalControl-Setup-0.8.8.exe`
