Written by: HENRY II · Date: 2026-12-12

# HANDOFF-041
Date: 2026-12-12 · Written by: HENRY II · Previous: HANDOFF-040

## What I did (specs/SPEC-004.md, version 0.10.0)
- **Task Manager window**: `TotalControl.exe --tasks`, a separate process so it cannot affect fan control. `src/ui/task_window.rs`, `src/core/task_manager.rs` (title, icon, open or focus, one window only).
- **Second tray icon** (id 2) that opens it; also "Open Task Manager" in the main icon's menu. `src/core/tray.rs`.
- **Disk, network and graphics per app**: `src/core/usage.rs`. Graphics from the "GPU Engine" performance counters; disk from the kernel process list (class 148, admin only); network from the Microsoft-Windows-Kernel-Network event feed (admin only, local traffic left out).
- `src/ui/apps_page.rs`: shared by the window and the Apps page; five columns, totals, sort by heading, search, "Not responding". Fixed rows overlapping under the Close button (also in 0.9.x).

## Current state
- **NOT PUSHED.** Built, NOT INSTALLED: `dist/TotalControl-Setup-0.10.0.exe`. 0.9.0 is installed and running. Rollback: `dist/TotalControl-Setup-0.9.0.exe`.
- 82 tests pass, release build without warnings. One full reading takes about 30 ms (debug build), every 1.5 s, only while the list is visible.
- The window's look was checked by drawing it off-screen with live apps (temporary test, not kept).

## NOT verified
- Disk and network figures: they need administrator rights, which the test shell does not have. After the owner opens the window, check `%APPDATA%\TotalControl\logs\totalcontrol.log` for `[usage]` lines ("Per-app figures available: disk=true", "Network use per app: feed started").
- Tray icon, opening and focusing the window, real Close app clicks.

## Decisions and why
- Figures Windows refuses show as "–", never as 0.
- The network feed stops by itself after 10 s without a reader, and on exit. If the program is ended by force, the leftover feed is cleaned up the next time the list opens.
- The installer ends every TotalControl.exe, so an open Task Manager window closes during an update.

## Next steps
1. Owner installs 0.10.0 and tries it. 2. Read the log lines above. 3. Fix what they report. 4. Push only after their OK.
