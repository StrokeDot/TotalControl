Written by: HENRY IV · Date: 2026-12-02

# HANDOFF-037
Date: 2026-12-02 · Written by: HENRY IV · Previous: HANDOFF-036

## What I did
- **Fixed stretched top-bar `Auto Cooling Active` pill overlapping `Total Control` (`v0.8.21`):**
  - Root cause in `v0.8.20`: placing `ui.with_layout(Layout::left_to_right(...))` inside `Frame::show` caused `egui` to allocate the entire remaining top-bar width for `Auto Cooling Active`, pushing `1 Driver Update` and `1 Alert` onto the left title.
  - Replaced `status_pill_impl` (`src/ui/logo.rs`) with exact measured text galley width (`painter.layout_no_wrap` + `allocate_exact_size(vec2(pill_w, 22.0))`), painting the glowing dot on the left and text on the right cleanly regardless of parent layout direction.
  - Added headless `egui` layout unit test `status_pills_stay_compact_and_non_overlapping_in_right_to_left_topbar` asserting compact width (`< 220 px`), right-side alignment, and zero overlap.
- **Verification & packaging (`v0.8.21`):** `cargo test` **59 passed, 0 failed, 0 warnings** (`0.19 s`), `cargo build --release` **0 warnings** (`requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.21.exe`, `5.37 MB`, `0.8.20` kept as rollback).

## Current state
NOT PUSHED: `d095bf7`..`4fc9d04` (`v0.8.1` through `v0.8.21`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- `v0.8.20` (`PID 33468`) is currently running; `dist/TotalControl-Setup-0.8.21.exe` (`5.37 MB`) is ready to install.
- Owner confirmed they want to proceed next with translating Total Control's interface into the native **`PC Pulse` Android app** (`https://github.com/StrokeDot/PCPulse`, `android/`) so the phone doesn't need Google Chrome.

## Decisions and why
- **Measured-galley `allocate_exact_size` for `status_pill` + headless `egui` RTL test:** eliminates `egui`'s `with_layout` width-expansion quirk permanently and verifies non-overlap in `0.19 s` during `cargo test`.

## Open problems
- Owner to install `v0.8.21`, confirm the top bar looks clean, and give OK to push `main` + publish GitHub Release `v0.8.21`.
- Next project: clone `StrokeDot/PCPulse` locally and redesign its Android app to match Total Control natively over port `8574`.

## Next steps
1. Owner quits running `v0.8.20` (`PID 33468`) via System Tray → `Quit Total Control` and installs `dist/TotalControl-Setup-0.8.21.exe`.
2. Push `main` to GitHub and publish GitHub Release `v0.8.21` (both `TotalControl-Setup-0.8.21.exe` and standalone `TotalControl.exe`) once owner gives explicit OK.
3. Move to `StrokeDot/PCPulse` Android app redesign (cloning locally and updating `D:\Programs\AI RECORDS\GITHUB-REPOS.md`).

## Key files
- `src/ui/logo.rs` — exact-galley `status_pill_impl` + `status_pills_stay_compact_and_non_overlapping_in_right_to_left_topbar` test
- `dist/TotalControl-Setup-0.8.21.exe` — ready installer (`0.8.20` kept as rollback)
