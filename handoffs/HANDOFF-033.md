Written by: HENRY IV · Date: 2026-12-01

# HANDOFF-033
Date: 2026-12-01 · Written by: HENRY IV · Previous: HANDOFF-032

## What I did
- **Authored `specs/SPEC-002.md`** (agreed by owner on Q1/Q2/Q3) and implemented the full unified frosted-glass UI + functional upgrade in **`v0.8.17`**:
- **Live Performance System Consumption card (`src/ui/dashboard.rs`, `src/ui/mod.rs`):**
  - Replaced the 2×2 stat tiles beside the Live Performance chart with the owner's sleek recessed dark-glass stacked consumption card: **CPU** (`%`, model, threads + temp, smooth bar), **RAM** (`used / total GB`, smooth bar), and **GPU** (`%`, model, `VRAM GB`, smooth GPU load bar + nested slim clickable **VRAM** bar right underneath).
  - Added `perf_smooth: [f32; 4]` + `step_smooth_metrics()` (`src/ui/mod.rs`) so all 4 bars glide smoothly when usage changes (and snap immediately in Low-GPU Lite Mode so idle GPU stays at 0%). Every row (CPU, RAM, GPU, VRAM) is clickable to focus/solo its trace on the spline chart.
- **Direct Dashboard `Custom` fan sliders (`src/ui/dashboard.rs`, `src/ui/logo.rs`, `src/ui/mod.rs`):**
  - Added `interactive_fan_duty_slider()` (`src/ui/logo.rs`) and `set_custom_fan_duty()` / `clamp_custom_fan_percent()` (`src/ui/mod.rs`).
  - When `CoolingMode::Custom` is active, all 4 Dashboard fan bars become draggable sliders right on the Dashboard (AIO Pump safely clamped `65%–100%` with a floor marker; Radiator & GPU fans `0%–100%`), immediately updating hardware via `tc-hw-worker`.
  - Switching away from `Custom` (UI dropdown or System Tray menu) clears per-channel `manual_override` so automatic presets take back full control immediately.
- **Unified Left-Sidebar Frosted-Glass Aesthetic (`src/ui/logo.rs`, `src/ui/dashboard.rs`, `src/ui/theme.rs`):**
  - Added `card_header_title_3d()` & `phone_feature_row_3d()` so `Cooling (Fans)`, `Motherboard Lighting`, `RAM Lighting`, `Phone Monitor`, `Live Performance`, and all 4 Phone feature rows use the exact **3D frosted silver-violet sidebar icons** (`nav_*.png`).
  - Restyled `status_pill()` (replaces the flat teal `Auto Cooling Active` pill with frosted dark-navy glass, glowing dot, crisp neutral text, and subtle top sheen), `neon_toggle()` (frosted-violet glass sheen matching the sidebar pill), `paint_phone_bezel_glow()` / `phone_frame()` (`18 px` frosted violet-silver rim), and unified Motherboard & RAM card header control order (`[Toggle] · [Headers >/Full >]`).
- **Top Hardware Banner fine-tuning (`src/ui/dashboard.rs`):**
  - Adjusted Intel CPU icon to `34×34` and NVIDIA GPU icon to `68×40` (weights `[0.185, 0.170, 0.215, 0.210, 0.220]`) inside locked `BannerBandLayout`.
- **Verification & packaging (`v0.8.17`):** `cargo test` **55 passed, 0 failed, 0 warnings** (`0.18 s`, including new tests for AIO Pump custom clamp + smooth metric interpolation + banner alignment), `cargo build --release` (`requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.17.exe`, `5.53 MB`, `0.8.16` kept as rollback; `target\` = `3.24 GB`).

## Current state
NOT PUSHED: `d095bf7`..`b6b0ab7` (`v0.8.1` through `v0.8.17`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- `v0.8.16` (`PID 22156`) is currently running; `dist/TotalControl-Setup-0.8.17.exe` (`5.53 MB`) is ready to install and test.

## Decisions and why
- **See `specs/SPEC-002.md`** for agreed visual & interaction decisions (Option A 3-row + nested VRAM bar, direct Custom Dashboard sliders with 65% AIO floor, frosted-glass sidebar unification).
- **`list_ui.spacing_mut().item_spacing.y = 0.0` in the consumption panel:** guarantees exact vertical pixel budget (`163 px <= 166 px`) so bars can never overflow their card border.

## Open problems
- Owner to install and verify `v0.8.17` (unified look, Live Performance consumption bars, Custom fan sliders, smaller Intel / bigger GPU banner icons).
- GitHub `main` push + Release publish wait for owner's explicit OK.
- Wife's Acer laptop test and Phone Monitor Android check still pending.

## Next steps
1. Owner quits running `v0.8.16` (`PID 22156`) from System Tray → `Quit Total Control` and installs `dist/TotalControl-Setup-0.8.17.exe`.
2. Owner tests: unified frosted-glass look across headers/pills/switches/Phone card, smooth Live Performance consumption card (including clicking CPU/RAM/GPU/VRAM to focus chart), and switching Cooling Mode to **Custom** to drag fan bars directly.
3. Once owner gives OK, push `main` to GitHub and publish GitHub Release `v0.8.17` (attaching both `TotalControl-Setup-0.8.17.exe` and standalone `TotalControl.exe`).

## Key files
- `specs/SPEC-002.md` — agreed spec for unified UI, consumption card & Custom sliders
- `src/ui/logo.rs` — `interactive_fan_duty_slider`, frosted `status_pill`, frosted `neon_toggle`, `card_header_title_3d`, `phone_feature_row_3d`, refined `paint_phone_bezel_glow`
- `src/ui/dashboard.rs` — stacked System Consumption panel, Custom Dashboard fan sliders, 3D card headers, unified Motherboard/RAM switches, `34×34` CPU / `68×40` GPU banner
- `src/ui/mod.rs` — `perf_smooth`, `step_smooth_metrics`, `set_custom_fan_duty`, `clamp_custom_fan_percent`, auto-clear overrides on preset switch
- `dist/TotalControl-Setup-0.8.17.exe` — ready installer (`0.8.16` kept as rollback)
