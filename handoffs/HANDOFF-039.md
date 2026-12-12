Written by: HENRY II · Date: 2026-12-12

# HANDOFF-039
Date: 2026-12-12 · Written by: HENRY II · Previous: HANDOFF-038

## What I did
- New **Apps** page (specs/SPEC-003.md): one row per app, total memory and processor use, expandable, with Close app / Force close.
- `src/core/apps.rs` (new): process list, grouping, names, icons, closing. `src/ui/apps_page.rs` (new): the page. Small wiring in `src/ui/mod.rs`, `src/ui/icons.rs`, `src/core/mod.rs`, three windows-sys features in `Cargo.toml`. Version 0.8.24 -> 0.9.0.

## Current state
- **NOT PUSHED: 29fc4b5** (plus the commit that adds this handoff).
- 72 tests pass, release build has no warnings. `dist/TotalControl-Setup-0.9.0.exe` built.
- **NOT INSTALLED yet:** 0.8.24 was running, so the owner runs the installer. Rollback: `dist/TotalControl-Setup-0.8.24.exe`.
- The look of the page and real Close app clicks are NOT tested; the app was not launched. Grouping was checked read-only against the live process list (`cargo test live_app_list -- --ignored --nocapture`).

## Decisions and why
- Command-line programs (PE subsystem 3) and WebView2 count under the app that started them; other programs count by install folder. Grouping purely by parent would put Opera under Discord.
- Memory is the private working set, the figure Task Manager shows.
- Measures every 2 s in a background thread, only while the page is drawn and not minimized (about 30 ms per sample in a debug build).

## Risks and how they are handled
- The app runs as administrator, so it could end almost anything. Windows, Defender, Malwarebytes, simplewall, services (session 0) and Total Control itself are refused in the core code, not only in the page.
- Unsaved work: normal close first (WM_CLOSE); Force close appears only if the app is still running, with its own confirmation.
- Reused process numbers: the start time must match before a process is ended.
- Other user-session helpers (for example NVIDIA Container) can be closed after confirmation.

## Open problems
- A few Store apps show a letter instead of an icon, and some names are technical (`Microsoft.CmdPal.UI`).
- `AGENTS.md` and several images were already uncommitted before this session; left as they were.

## Next steps
1. Owner installs 0.9.0 and tries the page. 2. Fix what they report. 3. Push only after their OK.

## Key files
`src/core/apps.rs`, `src/ui/apps_page.rs`, `specs/SPEC-003.md`
