Written by: HENRY IV · Date: 2026-12-02

# HANDOFF-036
Date: 2026-12-02 · Written by: HENRY IV · Previous: HANDOFF-035

## What I did
- **Moved driver/system update alert out of the `Motherboard & BIOS` box and into the top bar next to `Auto Cooling Active` (`v0.8.20`):**
  - `src/ui/dashboard.rs`: `Motherboard & BIOS` now shows amber `"BIOS update available"` / `"Update"` **only** when the BIOS itself has a newer release (`bios_latest.is_some()`). When BIOS (`A.H0`) is up to date, it cleanly displays green `✓ Up to date` and `Check` even if a non-BIOS driver has an update.
  - `src/ui/logo.rs`: Fixed `status_pill()` to lay out strictly `left_to_right` (preventing the glowing dot from flipping to the right inside `tc_topbar`'s `right_to_left` layout and clipping at the right edge), and added clickable `status_pill_button()`.
  - `src/ui/mod.rs`: Added a matching frosted-amber clickable pill (`● 1 Driver Update` / `● N Updates Available`) right next to `● Auto Cooling Active` in `tc_topbar` whenever updates exist; clicking it opens `NavPage::DriversAndBios`.
- **Checked `StrokeDot/PCPulse` repo on GitHub:** confirmed it contains `android/` and `windows/` (currently not cloned locally on this PC). Ready to clone and translate the Total Control frosted-glass UI natively into the `PC Pulse` Android app so the phone no longer needs Google Chrome.
- **Verification & packaging (`v0.8.20`):** `cargo test` **58 passed, 0 failed, 0 warnings** (`0.18 s`), `cargo build --release` **0 warnings** (`requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.20.exe`, `5.37 MB`, `0.8.19` kept as rollback; `target\` = `3.44 GB`).

## Current state
NOT PUSHED: `d095bf7`..`c87f8ec` (`v0.8.1` through `v0.8.20`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- Owner considers Total Control **feature-complete / good enough** after this final `v0.8.20` tweak!
- `v0.8.19` (`PID 32544`) is currently running; `dist/TotalControl-Setup-0.8.20.exe` (`5.37 MB`) is ready to install.
- Note: `AGENTS.md` still has an unstaged sync update from `sync-rules.ps1`.

## Decisions and why
- **Separate BIOS status from general driver updates:** prevents misleading `"1 update"` right under `BIOS A.H0` when only a GPU/chipset/network driver has an update, while keeping updates immediately visible and clickable in the top bar.

## Open problems
- Owner to verify `v0.8.20` and give explicit OK to push `main` to GitHub + publish the official GitHub Release (`v0.8.20` with both `TotalControl-Setup-0.8.20.exe` and standalone `TotalControl.exe`).
- Next project/phase requested by owner: upgrade the **`PC Pulse` Android app** (`https://github.com/StrokeDot/PCPulse` `android/`) so it natively renders the Total Control frosted-glass interface on the phone without needing Google Chrome.

## Next steps
1. Owner quits running `v0.8.19` (`PID 32544`) via System Tray → `Quit Total Control` and installs `dist/TotalControl-Setup-0.8.20.exe`.
2. Once owner gives OK, push `main` to GitHub and publish GitHub Release `v0.8.20` (attaching `TotalControl-Setup-0.8.20.exe` + standalone `TotalControl.exe`).
3. On owner's go-ahead, clone `StrokeDot/PCPulse` locally and redesign its Android app to match Total Control's frosted-glass UI natively over port `8574` (no Chrome required).

## Key files
- `src/ui/logo.rs` — fixed `left_to_right` `status_pill` + clickable `status_pill_button`
- `src/ui/mod.rs` — clickable amber `1 Driver Update` / `N Updates Available` pill next to `Auto Cooling Active`
- `src/ui/dashboard.rs` — `Motherboard & BIOS` status strictly reflects BIOS version (`bios_latest.is_some()`)
- `dist/TotalControl-Setup-0.8.20.exe` — final polished installer (`0.8.19` kept as rollback)
