Written by: HENRY IV · Date: 2026-12-20
# HANDOFF-051
Date: 2026-12-20 · Written by: HENRY IV · Previous: HANDOFF-050

## What I did (exact files)
Made closing or ending Total Control automatically close its separate Task Manager window (`TotalControl.exe --tasks`) in `0.12.6` (includes all of `0.12.3`–`0.12.5`):
- **`src/core/task_manager.rs`**:
  - Added `same_exe_path(a, b)` helper (strips `\\?\`, normalizes `/` to `\`, compares case-insensitively, rejects empty paths).
  - Added `close_existing()` (Windows implementation + non-Windows no-op stub): finds the Task Manager window by `TITLE`, skips if `pid == 0` or `pid == own_pid`, opens the process, verifies its full image path matches `std::env::current_exe()` via `same_exe_path`, sends polite `WM_CLOSE` so it runs `on_exit`, waits up to 2 s, and calls `TerminateProcess` + `usage::stop_network(NET_WINDOW)` only if it does not exit in time. Logs a single line in `tasks`.
  - Added unit test `same_exe_path_matches_case_and_prefix_differences`.
- **`src/ui/mod.rs`**: Called `crate::core::task_manager::close_existing()` in `TotalControlApp::on_exit` right after stopping `NET_PAGE`. Hiding to the System Tray (`[X]`) does not trigger `on_exit`, so Task Manager stays open while Total Control sits in the tray.
- **`src/core/guard.rs`**: Called `task_manager::close_existing()` in `tidy_up()` right after stopping `NET_PAGE`, so ending Total Control via End task or a crash closes the Task Manager window too.
- **`Cargo.toml`, `Cargo.lock`, `installer/TotalControl.iss`**: Bumped version to `0.12.6`.

## Current state
- **NOT PUSHED**: `cb92d56` (0.12.3), `9536531` + `00001f1` (0.12.4), `3fa0cbf` + `5b821f1` (0.12.5), `5115754` (0.12.6 code) + this handoff commit.
- **NOT INSTALLED**: Ready to install (`TotalControl` had 0 running processes at build end). Requires UAC elevation and a PC handoff entry after installing.
- Installer built: `dist/TotalControl-Setup-0.12.6.exe` (5,926,678 bytes, exit code 0).
- Rollback installer: `dist/TotalControl-Setup-0.12.3.exe` (or `0.12.5` / `0.12.4`).
- `cargo test`: **112 passed, 0 failed, 5 ignored**.
- `cargo build --release`: succeeded with 0 warnings (30.35 s).
- `target/` size: 1.33 GB (below 5 GB limit; no cleanup needed).
- Lesson: none.

## Decisions and why
- Kept `WM_CLOSE` first with a 2 s wait so the Task Manager window shuts down cleanly (stopping its ETW network feed and logging) before falling back to `TerminateProcess`.
- Verified the target window's executable path matches `std::env::current_exe()` so we can never close an unrelated program that happens to share a window title.

## Security
- Strictly verifies the target window belongs to the exact same `TotalControl.exe` binary before sending `WM_CLOSE` or terminating; handles are closed with RAII.
- No new permissions, network calls, or logged paths.

## Open problems / Owner verification needed
1. Run `dist/TotalControl-Setup-0.12.6.exe` (Total Control is already closed), then write a PC handoff entry.
2. Open Total Control + its Task Manager window:
   - Click `[X]` on Total Control (hide to tray) → Task Manager should **stay open**.
   - Click **Quit Total Control** in the tray menu → Task Manager should **close automatically**.
   - Also test End task on Total Control while Task Manager is open → guard should close Task Manager too.
3. Also verify the VRAM tab (`0.12.5`), background-process close dialog + GameVault auto-unlock (`0.12.4`), and small GPU graph (`0.12.3`).

## Key files
- `src/core/task_manager.rs`, `src/core/guard.rs`, `src/ui/mod.rs`
- `dist/TotalControl-Setup-0.12.6.exe` (rollback: `dist/TotalControl-Setup-0.12.3.exe` / `0.12.5`)
