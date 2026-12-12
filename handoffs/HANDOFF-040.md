Written by: HENRY II · Date: 2026-12-12

# HANDOFF-040
Date: 2026-12-12 · Written by: HENRY II · Previous: HANDOFF-039

## What I did
- Fixed wrong or missing app logos on the Apps page (owner reported WhatsApp). Only `src/core/apps.rs`; version 0.9.0 -> 0.9.1.
- Microsoft Store apps: the logo now comes from the package's `AppxManifest.xml` (`Square44x44Logo`), best size variant for a dark screen.
- Programs with a loose .ico beside them (Ollama), old icons without transparency, and Defender (shield from SecurityHealthSystray.exe) also work. Icons are 48 px instead of 32.

## Current state
- **NOT PUSHED.** 0.9.0 is installed on this PC and the owner has it open; 0.9.1 is built, not installed: `dist/TotalControl-Setup-0.9.1.exe`. Rollback: `dist/TotalControl-Setup-0.9.0.exe`.
- 74 tests pass, release build without warnings.
- Checked by drawing every live icon to one sheet (`TC_ICON_SHEET=<file.png> cargo test live_app_list -- --ignored --nocapture`). The page itself was not launched.

## Open problems
- VC telemetry helper, the two GameInput entries and Git's grep ship no picture and keep the letter badge.
- Some names are technical (`Microsoft.CmdPal.UI`, `SAClient`).

## Next steps
1. Owner answers the questions about the Task Manager window (its tray icon, tabs, relation to the Apps page).
2. Write specs/SPEC-004.md from the answers, then build it.
3. Push only after the owner's OK.

## Key files
`src/core/apps.rs`, `src/core/tray.rs`, `src/ui/apps_page.rs`
