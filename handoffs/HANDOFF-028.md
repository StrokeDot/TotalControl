Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-028
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-027

## What I did
- **Added Rotating Error, Panic & Diagnostics Logger (`src/core/logger.rs`, `src/core/mod.rs`, `src/main.rs`, `src/ui/views.rs`):**
  - Writes timestamped `INFO`/`WARN`/`ERROR`/`PANIC` records to `%APPDATA%\TotalControl\logs\totalcontrol.log` with automatic 1 MB rotation to `totalcontrol.prev.log` (capped at `<= 2 MB` total).
  - Installed global `std::panic::set_hook` at process entry in `src/main.rs` so panics in the GUI release build (`windows_subsystem = "windows"`) are always captured with thread name, file:line, and message.
  - Added automatic logging for startup/hardware backends, tray hide/restore, power suspend/resume, Thermal Guard engage/disengage (with exact CPU/GPU temps & fan RPMs), fan write errors, RGB/driver/updater/Phone Server errors, and a `> 500 ms` slow-frame / slow-hardware-poll watchdog.
  - Added an **Open Error Log** button right next to **Open Config Folder** in Settings (`src/ui/views.rs`).
- **Fixed System Tray Restore White Screen & UI Freeze Deadlock (`src/core/tray.rs`, `src/ui/mod.rs`):**
  - Root cause: `restore_main_window_win32()` was calling synchronous Win32 `ShowWindow(SW_SHOW)` / `ShowWindow(SW_RESTORE)` BOTH cross-thread from the tray thread AND re-entrantly from inside `eframe::App::update()`, AND double-clicking the tray fired both `WM_LBUTTONUP` + `WM_LBUTTONDBLCLK` in < 50 ms — racing `winit`'s `WndProc` & OpenGL swapchain and freezing the window into a white unresponsive screen (which also stalled fan control / spiked CPU).
  - Fix: Removed synchronous `ShowWindow` calls completely from both the tray thread and inside `update()`. The tray thread now debounces rapid double-clicks (`should_debounce_show`, `350 ms`), grants non-blocking `AllowSetForegroundWindow`, queues `TrayCommand::ShowWindow`, and wakes `winit` asynchronously via `egui_ctx.request_repaint()`. The main thread renders a fresh dark UI frame first and lets `eframe`/`winit` execute `Visible(true)` -> `Minimized(false)` -> `Focus` safely after `update()` returns.
  - Overrode `eframe::App::clear_color` to always return `theme::BG_DEEP` so the OpenGL swapchain never clears white.
- **Bumped version to `0.8.12`** (`Cargo.toml`, `installer/TotalControl.iss`).

## Current state
- **NOT PUSHED:** local commits `d095bf7` (`v0.8.1`) through `v0.8.12` + this handoff commit (GitHub `origin/main` is still at `992ddcd` / `v0.8.0`).
- **Verification:** `cargo test` **48 passed, 0 failed** (`0.18 s`, including `logger_writes_and_rotates_cleanly_at_size_limit` and `show_debounce_blocks_rapid_double_click_bursts`); `cargo build --release` clean (`25.62 s`, 1 minor unused import warning `Path` in `logger.rs` used only in `#[cfg(test)]`); embedded `requireAdministrator` manifest verified `True`.
- **Installer ready for owner testing:** `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.12.exe` (`5.43 MB`). Rollback kept: `TotalControl-Setup-0.8.11.exe` (`5.43 MB`).

## Decisions and why
- Kept logger zero-dependency (`std::fs` + `chrono` already in Cargo.toml) with strict 1 MB + 1 MB rotation cap per storage rules.
- Never call synchronous Win32 `ShowWindow` cross-thread or inside `eframe::App::update()`; always let `eframe`'s viewport command queue drive `winit::Window::set_visible` after the frame finishes.

## Open problems
- Awaiting owner testing of tray hide -> restore in `v0.8.12` and final OK to push `main` and publish the GitHub release.
- Tiny cleanup next edit: gate `use std::path::Path;` behind `#[cfg(test)]` in `src/core/logger.rs`.

## Next steps (in order)
1. Wait for owner to install & test `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.12.exe` (close `[X]` to tray -> open from tray multiple times, check smooth dark restore with wake spin-up, check `Open Error Log` in Settings).
2. Once owner confirms OK: `git push origin main` and publish GitHub Release `v0.8.12` attaching both `TotalControl-Setup-0.8.12.exe` and standalone `TotalControl.exe`.

## Key files
- `src/core/logger.rs` (rotating error/panic logger + unit test)
- `src/core/tray.rs` (debounced async tray restore without cross-thread `ShowWindow` deadlock)
- `src/ui/mod.rs` (`clear_color`, safe main-thread tray restore, thermal/stall/error logging)
- `src/ui/views.rs` (Settings **Open Error Log** button)
