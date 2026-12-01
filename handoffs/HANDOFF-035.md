Written by: HENRY IV · Date: 2026-12-02

# HANDOFF-035
Date: 2026-12-02 · Written by: HENRY IV · Previous: HANDOFF-034

## What I did
- **Root-caused & fixed collapsed `16×38 px` window capsule at top-left `(0, 0)` when restoring/maximizing from System Tray (`v0.8.19`):**
  - Owner screenshot showed Total Control actively rendering (`0.6% CPU`, `8.1% GPU`) inside a tiny `~16×38 px` zero-client-area Windows 11 rounded capsule at `(0, 0)` after booting with `--minimized`, closing `[X]` to tray, and restoring/maximizing while a fullscreen game (`longshot.exe`) was running.
  - Root cause: `TrayCommand::ShowWindow` unconditionally sent `ViewportCommand::Minimized(false)` even when the window was non-minimized/maximized (causing `winit::WindowFlags::apply_diff` to overwrite live `GWL_STYLE` via `SetWindowLongW` + `SWP_FRAMECHANGED`), `restore_main_window_async` didn't preserve `SW_SHOWMAXIMIZED` when `IsZoomed`, and neither `tray.rs` nor `App::update` ever checked/repaired a collapsed (`< 800×520`) or off-screen window rect.
  - **Fix in `src/core/tray.rs`:**
    - Added pure `repaired_window_rect(win_rect, work_area)` + `repair_window_geometry_async()` (with unit test `window_rect_guard_repairs_collapsed_and_offscreen_windows`): detects collapsed (`< 800×520`) or off-screen rects and restores centered `1320×840` (clamped to `92%` of monitor work area on smaller laptops) via `ShowWindowAsync(SW_RESTORE)` + `SetWindowPos(SWP_ASYNCWINDOWPOS | SWP_SHOWWINDOW)`.
    - Updated `restore_main_window_async()` to log exact `iconic`/`zoomed`/`pos`/`size` state before restore, preserve `SW_SHOWMAXIMIZED` when zoomed, and run `repair_window_geometry_async()`.
    - Exposed `SystemTray::repair_collapsed_window_if_needed()`.
  - **Fix in `src/ui/mod.rs`:**
    - On `TrayCommand::ShowWindow`, only send `ViewportCommand::Minimized(false)` if `vp.minimized == Some(true)`.
    - Added live visible-frame self-heal: if `!minimized && !hidden_to_tray` and `inner_rect < 600×400` (debounced 1.5 s), logs `[WARN] [ui] Detected collapsed visible window`, resets `Maximized(false)` + `InnerSize(1320×840)` + `Focus`, and invokes `tray.repair_collapsed_window_if_needed()`.
- **Verification & packaging (`v0.8.19`):** `cargo test` **58 passed, 0 failed, 0 warnings** (`0.19 s`), `cargo build --release` **0 warnings** (`requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.19.exe`, `5.37 MB`, `0.8.18` kept as rollback; `target\` = `3.37 GB`).

## Current state
NOT PUSHED: `d095bf7`..`a0e3d51` (`v0.8.1` through `v0.8.19`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- `v0.8.18` (`PID 13484`) is still running in the collapsed state; owner to quit via System Tray → `Quit Total Control` and install `dist/TotalControl-Setup-0.8.19.exe`.
- Note: `AGENTS.md` has a local sync diff from `sync-rules.ps1` (left unstaged).

## Decisions and why
- **Dual-layer bounds guard (tray-thread Win32 `GetWindowRect` + main-thread `inner_rect` self-heal):** catches both stale-style tray restore collapse and external fullscreen-game / 4K DPI collapse while visible, and logs exact pre-restore geometry for future diagnostics.

## Open problems
- Owner to verify `v0.8.19` tray restore, maximize, and un-minimize behavior.
- GitHub `main` push + Release publish wait for owner's explicit OK.

## Next steps
1. Owner quits running `v0.8.18` (`PID 13484`) via System Tray → `Quit Total Control` and installs `dist/TotalControl-Setup-0.8.19.exe`.
2. Owner tests close `[X]` → tray restore, maximize `[□]` → close `[X]` → tray restore, and minimize `[_]` → restore.
3. Once owner gives OK, push `main` to GitHub and publish GitHub Release `v0.8.19` (attaching both `TotalControl-Setup-0.8.19.exe` and standalone `TotalControl.exe`).

## Key files
- `src/core/tray.rs` — `repaired_window_rect`, `repair_window_geometry_async`, `restore_main_window_async` (`SW_SHOWMAXIMIZED` + geometry logging), `repair_collapsed_window_if_needed`
- `src/ui/mod.rs` — conditional `Minimized(false)` on restore + live collapsed-window self-heal guard
- `dist/TotalControl-Setup-0.8.19.exe` — ready installer (`0.8.18` kept as rollback)
