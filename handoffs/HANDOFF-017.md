Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-017
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-016

## What I did (exact files)
- **Total Control v0.8.0 — System Tray, Elevated Auto-Start & Official Installer (`6dffe54`, pushed to `origin/main` + released as `v0.8.0`):**
  - `Cargo.toml`: bumped to `0.8.0`, added `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Gdi`, `Win32_System_LibraryLoader` features to `windows-sys`.
  - `src/core/tray.rs` (new): pure native Win32 `Shell_NotifyIconW` System Tray on a dedicated lightweight thread with:
    - Embedded `assets/logo.ico` (resource `#1` from `build.rs`), live tooltip (`Total Control · <mode> · CPU/GPU °C`), and `TaskbarCreated` auto-restore if Explorer restarts.
    - Single-instance Mutex (`Local\TotalControl_SingleInstance_v1`) that wakes and focuses the existing tray-hidden window instead of launching a duplicate.
    - Left-click / double-click to restore window; right-click menu with **Open Total Control**, quick **Cooling mode** presets (`Quiet`, `Steady Silent`, `Steady Balanced`, `Balanced`, `Performance`), and **Quit Total Control**.
    - 1-second `SetTimer` heartbeat waking `egui::Context` while hidden so fan control & Phone Monitor stay live at ~0% GPU/CPU.
  - `src/core/autostart.rs` (new): manages elevated Windows Logon Scheduled Task (`TotalControlAutoStart`) via Task Scheduler XML (`<RunLevel>HighestAvailable</RunLevel>`, `<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>`, `--minimized`, battery flags disabled) + 2 unit tests.
  - `src/core/updater.rs`: added `pick_release_asset_url` preferring standalone `TotalControl.exe` over `*Setup*.exe` installers + unit test.
  - `src/main.rs`: added `--minimized`/`--tray`, `--install-autostart`, `--uninstall-autostart` CLI flags and single-instance guard before window launch.
  - `src/ui/mod.rs`: intercepted `close_requested()` to hide to System Tray (`CancelClose` + `Visible(false)`) when `minimize_to_tray` is enabled (skips UI rendering when hidden while still polling hardware & Phone Monitor at 1 Hz); wired tray commands + clean `tray.shutdown()` in `on_exit`.
  - `src/ui/views.rs`: added **System Tray & Windows Startup** card in Settings (Start with Windows toggle, Hide to Tray on `[X]` toggle, and Quit Total Control Completely button).
  - `installer/TotalControl.iss` (new): official **Inno Setup 6** installer compiling `dist/TotalControl-Setup-0.8.0.exe` (`5,397,585` bytes, SHA-256 `D19243354156A827AE50F8E857D5582D6285436D6A3922615C2DD1EDECB77A93`), installing to `C:\Program Files\Total Control` with Start Menu/Desktop shortcuts, Add/Remove Programs uninstaller, and elevated `TotalControlAutoStart` logon task registration.
  - `README.md` (new) and `.gitignore` (added `/dist/`).
- **GitHub Repository & Release Created (with explicit owner OK):**
  - Public repo: `https://github.com/StrokeDot/TotalControl` (`origin/main`).
  - Release **`v0.8.0`**: `https://github.com/StrokeDot/TotalControl/releases/tag/v0.8.0` with `TotalControl-Setup-0.8.0.exe` and `TotalControl.exe` attached.

## Current state
- **Git / GitHub:** Clean & pushed to `origin/main` (commit `6dffe54` + this handoff commit).
- **Tests:** `cargo test` **39 passed, 0 failed, 0 warnings** (`0.19s`).
- **Build:** `cargo build --release` **0 warnings** (`21.91s`); Inno Setup 6 compiled `dist/TotalControl-Setup-0.8.0.exe` in `1.55s`.
- **Installer ready for owner to run:** `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.0.exe` (will install to `C:\Program Files\Total Control` and create `TotalControlAutoStart` scheduled task; once installed, log `PC/HANDOFF-055.md` and note `C:\Program Files\Total Control\TotalControl.exe` as the active installed path!).

## Decisions and why
- **Pure Win32 `Shell_NotifyIconW` instead of extra tray crates:** Zero new external dependencies, direct access to embedded `logo.ico` resource, built-in `TaskbarCreated` recovery, and guaranteed 1 Hz timer wakeup while hidden in tray.
- **Task Scheduler XML (`HighestAvailable` + `PT0S`) for Auto-Start:** Standard Windows Registry `Run` cannot launch elevated apps without UAC prompts; `PT0S` prevents Task Scheduler's default 72-hour kill timeout.

## Open problems
- Owner hasn't run `TotalControl-Setup-0.8.0.exe` yet (needs UAC click to install into `C:\Program Files\Total Control` and register `TotalControlAutoStart`). Once run, verify `TotalControlAutoStart` and log `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-055.md`.
- Owner mentioned they have **more UI changes** coming up next!

## Next steps (in order)
1. Owner runs `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.0.exe` (verify install to `C:\Program Files\Total Control`, close-to-tray `[X]`, right-click tray menu, and elevated logon auto-start → log `PC/HANDOFF-055.md`).
2. Implement the owner's upcoming **UI changes** (remember to also update the installed copy at `C:\Program Files\Total Control\TotalControl.exe` or rebuild installer once installed there!).
3. Test **Phone Monitor** pairing (`port 8574`) with PC Pulse Android app and verify in-app updater on the next release.

## Key files
- `d:\Programs\TotalControl\src\core\tray.rs` — Win32 System Tray + single-instance guard.
- `d:\Programs\TotalControl\src\core\autostart.rs` — Elevated Windows Logon Scheduled Task manager.
- `d:\Programs\TotalControl\installer\TotalControl.iss` — Official Inno Setup 6 installer script.
- `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.0.exe` — Compiled v0.8.0 Windows Setup executable.
