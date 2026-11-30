Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-029
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-028

## What I did
- **Diagnosed the v0.8.12 regression from the new log** (`%APPDATA%\TotalControl\logs\totalcontrol.log`):
  - Five `Tray restore requested` entries, but ZERO `Restoring window cleanly on main thread` entries. So the
    UI thread never ran after hiding to tray: a hidden (`SW_HIDE`) winit window gets no events, so
    `request_repaint()` alone can't wake `update()`. v0.8.12 removed the only thing that made the window visible
    again (the Win32 `ShowWindow` call), so the window could never come back.
  - Worse, the Phone Monitor `/api/stats` timestamp was frozen at the moment of hiding (06:58:51 UTC). That means
    **all hardware polling and fan-curve updates stopped while hidden in the tray**, because polling lived inside `update()`.
    This also explains the loud fans: fans stayed at whatever PWM they had, and the fan engine didn't react.
- **Fixed tray restore (`src/core/tray.rs`):** the tray thread now queues `ShowWindow` first, then calls
  `ShowWindowAsync` (async: posts to the window's own thread, can't deadlock across threads; v0.8.11 and earlier used
  synchronous `ShowWindow`), plus `SetForegroundWindow`. Kept the 350 ms double-click debounce.
  Installs a dark `#080A14` Win32 class background brush so Windows never paints white while the window re-appears.
- **Moved hardware polling to a 1 Hz background worker thread `tc-hw-worker` (`src/ui/mod.rs`):**
  `HardwareManager` is now in `Arc<Mutex<>>`. The worker polls sensors, applies fan curves, updates the
  telemetry history, Phone Monitor state, tray tooltip, and logs Thermal Guard / fan errors, **whether or not the
  window is open**. The UI only reads the latest snapshot with `try_lock` (never blocks a frame). Config changes
  are pushed to the worker with `sync_hw_worker()` (a Condvar wakes it right away on mode changes).
  `on_exit` stops and joins the worker before restoring BIOS fan control.
- **Fixed the startup "animation frozen" bug:** fans only animated when the window had focus. At launch (and after
  restore) Windows often doesn't give focus yet, so the UI dropped to 1 Hz. Now fans animate whenever the window is
  visible; sleep only when minimized, hidden in tray, or in Low-GPU mode. Wake spin-up starts at 22% speed and
  reaches full speed in 0.65 s (no frozen first frame).
- Cleaned the `Path` unused-import warning. Version bumped to `0.8.13`.

## Current state
- **NOT PUSHED:** local commits `d095bf7` (v0.8.1) … `b61b6d2` (v0.8.13) + this handoff commit. GitHub `origin/main` is still `992ddcd` (v0.8.0).
- `cargo test`: **48 passed, 0 failed**. `cargo build --release`: **0 warnings**. Manifest `requireAdministrator` verified.
- Installer: `dist\TotalControl-Setup-0.8.13.exe` (5.44 MB). Rollback: `dist\TotalControl-Setup-0.8.12.exe`.
- The owner's currently running copy (v0.8.12, PID 29492 at 15:00) is stuck hidden in the tray and can't be restored.
  It must be quit from the tray right-click menu ("Quit Total Control") before installing. Do NOT force-kill it without asking.
- `Cargo.lock` shows modified (version bump only); commit it with the next change.

## Decisions and why
- Background worker instead of "keep repainting while hidden": hidden winit windows don't run `update()` reliably,
  and fan control must never depend on the UI being alive.
- `ShowWindowAsync` instead of sync `ShowWindow`: same effect, but no cross-thread blocking (the v0.8.11 white-screen risk).

## Open problems
- Not yet tested by the owner. Checks only I can't do: tray restore, startup animation, fans while hidden.
- Not verified on Acer laptop yet.

## Next steps (in order)
1. Owner quits the stuck v0.8.12 from the tray menu, installs v0.8.13, tests: launch animation, `[X]` → tray → reopen
   (single + double click) several times, minimize → restore, fans stay quiet while hidden.
2. If any problem: read `totalcontrol.log` first (look for `ShowWindowAsync dispatched (hwnd_found=...)`,
   `Restoring window cleanly on main thread`, `Slow`).
3. After owner OK: push `main`, publish release with both installer and standalone exe.

## Key files
- `src/core/tray.rs` (`restore_main_window_async`, `apply_dark_win32_bg_brush`, debounce)
- `src/ui/mod.rs` (`tc-hw-worker`, `sync_hw_worker`, `history_window`, repaint rules)
- `src/ui/logo.rs` (`wake_spin_factor`)
