Written by: HENRY IV · Date: 2026-12-20
# HANDOFF-049
Date: 2026-12-20 · Written by: HENRY IV · Previous: HANDOFF-048

## What I did (exact files)
Version `0.12.4` includes the not-yet-installed `0.12.3` GPU graph fix plus two agreed changes:
- **`src/core/apps.rs`**:
  - Added deterministic, testable `terminate_all_with` and `close_app_with` helpers.
  - `close_app(key)` now checks whether the app has any visible windows (`has_window`). Background-only apps skip `WM_CLOSE` and go straight to `terminate_all_with`.
  - Windowed apps are still asked politely via `WM_CLOSE`; if all visible windows disappear (for example, hiding to tray) and stay gone for `BACKGROUND_GRACE` (1.5 s), remaining background processes are ended automatically. If a visible window reappears (for example, a Save prompt), the grace timer resets and it returns `StillRunning` after `CLOSE_WINDOW_WAIT` (8 s).
  - `terminate_all_with` runs up to 2 passes (parent/oldest first, polling every 200 ms up to 2 s per pass) to catch helper processes respawned before the parent exited. `force_close_app` now reuses it directly.
  - Protected apps, Windows, `own_pid`, `session == 0` services, and `(pid, created)` reuse checks remain enforced.
  - Added 6 unit tests covering polite exit, tray-hide termination, Save-dialog window reappearing, background-only immediate termination, respawned child pass 2, and protected app refusal.
- **`src/ui/apps_page.rs`**:
  - Added `background_only: bool` to `Confirm` and `RowAction::AskClose`.
  - Updated the close confirmation text so windowed apps state they close all windows **including any background processes it leaves behind**, background-only apps state they have no open window and will close all background processes immediately, and Force close mentions background processes too.
  - Updated the `StillRunning` toast message to reflect the new behavior.
  - Kept button labels (`Close app` / `Force close`) and widths (`88.0`) unchanged.
- **`src/core/cpu_speed.rs`**:
  - Added read-only GameVault integration reading `%APPDATA%\com.strokedot.gamevault\library.json` and `emulator-builds.json` (never `settings.json`).
  - Cached by file metadata signature (`OnceLock<Mutex<GameVaultCache>>`) with a 10 MB read cap, refreshing only when the foreground PID changes and a file changed.
  - Normalizes paths (strips `\\?\`, lowercases, `/` -> `\`). Requires `.exe` for `exes`. Requires drive-rooted paths with at least 3 segments for `dirs` (rejects broad folders like `D:\` or `C:\Program Files`). Skips `installDir` for `source == "emulator"` because it points to the ROMs folder. Keeps `wallpaper_engine` excluded.
  - Added `gamevault_library_and_emulators_are_recognized` covering manual PC games + loaders, GOG games, PC port variants / `.bat` skipping, emulator entries, `emulator-builds.json`, broad dir rejection, `wallpaper_engine`, and malformed JSON.
- **`src/ui/mod.rs`**: Updated the `"Full speed in games"` checkbox tooltip to mention GameVault, Steam, and Windows games.
- **`Cargo.toml`, `Cargo.lock`, `installer/TotalControl.iss`**: Bumped version to `0.12.4`.

## Current state
- **NOT PUSHED**: `cb92d56` (0.12.3), `9536531` (0.12.4 code) + this handoff commit.
- **NOT INSTALLED**: `TotalControl.exe` (PID `1897696`) was running during this session, so the installer was not run and the app was not closed.
- Installer built: `dist/TotalControl-Setup-0.12.4.exe` (5,900,918 bytes, exit code 0).
- Rollback installer: `dist/TotalControl-Setup-0.12.3.exe`.
- `cargo test`: **106 passed, 0 failed, 5 ignored**.
- `cargo build --release`: succeeded with 0 warnings (1m 13s).
- `target/` size: 1.10 GB (below 5 GB limit; no cleanup needed).
- Lesson: none.

## Decisions and why
- Kept `Close app` as the label for both windowed and background-only rows, and clearly told the owner in the confirmation dialog that background processes are included — matches the owner's request ("just a message saying including background process, and yes, you say yes and I should confirm and I should close everything").
- Used a 1.5 s `BACKGROUND_GRACE` when a windowed app's windows disappear so normal tray-hiding apps close cleanly while brief Save dialogs/window transitions still reset the timer.
- Reused `serde_json` (already a dependency) and metadata-signature caching for GameVault files so there are zero new dependencies and zero unnecessary disk reads.

## Security
- Never reads GameVault `settings.json` (contains `steamgriddbKey`).
- Never logs game titles, file paths, or command lines (malformed JSON logs only a generic warning once).
- File reads are capped at 10 MB; broad directory prefixes and non-`.exe` launch entries are rejected.
- Closing still refuses protected apps, Windows, `own_pid`, and session-0 services, and checks `(pid, created)` before terminating.

## Open problems / Owner verification needed
- Cannot test on live apps/games from here:
  1. Close a tray/background app (e.g., Steam or Discord) in Total Control's Task Manager and verify the dialog mentions background processes and ends all of them cleanly.
  2. Launch a non-Steam PC game, PC port, or Switch emulator from GameVault while in **Cool** mode with **Full speed in games** checked and verify `"Game on: full speed now"` appears and CPU unlocks.
  3. Confirm the `0.12.3` small GPU 0 graph syncs with dedicated GPU memory under load.
- Unrelated pre-existing dirty/untracked files (`AGENTS.md`, root PNGs, `assets/New Set of ICON/`) were left untouched.

## Next steps (in order)
1. Owner closes Total Control and runs `dist/TotalControl-Setup-0.12.4.exe` (write a PC handoff entry after installing).
2. Owner tests the Task Manager close flow, GameVault auto-unlock, and small GPU graph.
3. Push to GitHub only after owner tests and approves.

## Key files
- `src/core/apps.rs`, `src/ui/apps_page.rs`
- `src/core/cpu_speed.rs`, `src/ui/mod.rs`
- `dist/TotalControl-Setup-0.12.4.exe` (rollback: `dist/TotalControl-Setup-0.12.3.exe`)
