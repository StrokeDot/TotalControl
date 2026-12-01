Written by: HENRY IV · Date: 2026-12-01

# HANDOFF-030
Date: 2026-12-01 · Written by: HENRY IV · Previous: HANDOFF-029

## What I did
- **Root-caused & fixed `3.5%` CPU (100% of 1 Intel P-core) spike while hidden in System Tray (egui issue #5229):**
  - Forensic proof on live `v0.8.13` (`PID 25624`): burned `5,452 s` CPU across `5,514 s` hidden in tray (`98.9%` of 1 core = `3.5%` on 28-thread i7-14700KF), dropping to `0.02%–0.4%` the instant the window was restored.
  - Exact cause: in `eframe 0.31.1` (`src/native/run.rs`, `check_redraw_requests`), any repaint fired on a `SW_HIDE` window sets `ControlFlow::Poll` and calls `RedrawWindow(RDW_INTERNALPAINT)`, which Windows ignores on hidden windows — trapping `winit` in a permanent 100%-core busy loop until shown again.
  - Vendored `eframe 0.31.1` (`358 KB`) into `vendor/eframe/` via `[patch.crates-io]` in `Cargo.toml` and patched `vendor/eframe/src/native/run.rs` (`check_redraw_requests`) to drop repaints and reset `ControlFlow::Wait` whenever `window.is_visible() == Some(false)`.
  - Removed obsolete 1 Hz hidden heartbeat (`TIMER_HIDDEN_HEARTBEAT` in `src/core/tray.rs` and `ctx.request_repaint_after(1s)` in `src/ui/mod.rs` when `hidden_to_tray`) so the UI thread sleeps at true `0.0%` CPU & `0.0%` GPU while hidden.
  - Hardened `TrayCommand::QuitApp` (`src/core/tray.rs`): calls `ShowWindowAsync(SW_SHOWMINNOACTIVE)` before `PostMessageW(WM_CLOSE)` so quitting from the tray while hidden runs `App::update` / `on_exit()` cleanly without flashing on screen.
- **Root-caused & fixed full-speed fans after waking from Sleep:**
  - Exact cause: during S3 Sleep, the MSI board firmware resets `NCT6687D` fans to BIOS/full-speed, while `Nct6687d::last_written_pwm` still cached the pre-sleep PWM byte (`set_fan_duty` skipped writing) AND `TrayCommand::SystemResumed` waited for the sleeping UI thread when hidden.
  - Added `Nct6687d::invalidate_write_cache()` and `Nct6687d::note_readback()` (`src/core/hardware/nct6687d.rs`) — clears PWM cache on resume AND self-heals after 3 polls (~3 s) if live PWM drifts `>10%` from what was written (handles delayed BIOS/EC takeover after wake). Added 3 unit tests.
  - Added `HardwareManager::notify_system_resumed()` (`src/core/hardware/mod.rs`) and a direct `HwNotify` tray->worker callback (`src/core/tray.rs`, `src/ui/mod.rs`) so both `SystemResumed` and tray cooling-mode switches act immediately in `tc-hw-worker` even while the window is hidden.
- **Bumped version & packaged `v0.8.14`:** updated `Cargo.toml` + `installer/TotalControl.iss`, verified `cargo test` (`51 passed, 0 failed`), `cargo build --release` (`0 warnings`, `requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.14.exe`, `5.44 MB`), kept `dist/TotalControl-Setup-0.8.13.exe` as rollback (`target\` = `3.05 GB`).

## Current state
NOT PUSHED: `d095bf7`..`2767df4` (`v0.8.1` through `v0.8.14`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- `dist/TotalControl-Setup-0.8.14.exe` (`5.44 MB`) is built and ready for the owner to install after quitting the running `v0.8.13` (`PID 25624`) from the System Tray.
- Untracked owner reference PNGs (`Neon Total Control Dashboard.png`, `Total Control Logo.png`) remain untouched.

## Decisions and why
- **Vendored `eframe 0.31.1` (`358 KB`, 5-line surgical patch) instead of upgrading `eframe` or faking visibility:** zero API churn across UI code, fixes `ControlFlow::Poll` at its exact root cause (including `WM_KILLFOCUS` triggered by `SW_HIDE` itself), and stays completely offline/reproducible.
- **Two-layer Sleep-wake fan protection (`notify_system_resumed` + 3-poll readback drift self-heal):** handles both immediate wake and BIOS/EC re-initialization that finishes a second or two after `PBT_APMRESUMEAUTOMATIC`.

## Open problems
- Owner has not yet installed/tested `v0.8.14` (tray CPU `~0%`, quit-from-tray while hidden, and sleep->wake fan speed).
- Wife's Acer laptop test and Phone Monitor Android check are still pending.
- GitHub `main` push and Release publish wait for owner's explicit OK after testing.

## Next steps
1. Owner quits running `v0.8.13` via System Tray -> `Quit Total Control`, installs `dist/TotalControl-Setup-0.8.14.exe`, and verifies:
   - Hidden-to-tray CPU drops from `3.5%` to `~0.0%` (and CPU temp stays cool).
   - Tray restore, tray cooling-mode switch while hidden, and tray `Quit Total Control` while hidden all work cleanly.
   - Waking PC from Sleep restores the active cooling mode (`Steady Silent` etc.) automatically within ~1–3 s without full-speed fans.
2. Once owner gives explicit OK, push `main` to GitHub and publish GitHub Release `v0.8.14` (with both `TotalControl-Setup-0.8.14.exe` and standalone `TotalControl.exe`).
3. Test installer on wife's Acer laptop & Phone Monitor with PC Pulse Android app.

## Key files
- `vendor/eframe/src/native/run.rs` — patched `check_redraw_requests` (drops repaints + `ControlFlow::Wait` on `SW_HIDE`)
- `Cargo.toml` — `[patch.crates-io]` for vendored `eframe` + `v0.8.14`
- `src/core/hardware/nct6687d.rs` — `invalidate_write_cache()`, `note_readback()`, 3 new unit tests
- `src/core/hardware/mod.rs` — `notify_system_resumed()` + per-poll readback check
- `src/core/tray.rs` — `HwNotify` direct worker bridge, `SW_SHOWMINNOACTIVE` on `QuitApp`, removed `TIMER_HIDDEN_HEARTBEAT`
- `src/ui/mod.rs` — wired `hw_resumed` + `hw_notify`, removed 1 Hz hidden repaint
- `dist/TotalControl-Setup-0.8.14.exe` — ready installer (`0.8.13` kept as rollback)
