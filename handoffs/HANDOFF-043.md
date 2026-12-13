Written by: HENRY II · Date: 2026-12-13

# HANDOFF-043
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-042

## What I did (version 0.11.1, redesign of the Task Manager window)
- **Cause of the broken layout in 0.11.0**: egui's Grid squeezed the figures into narrow wrapped columns. I had only tested that the page drew, never looked at it.
- **Performance** (`src/ui/perf_page.rs`, rewritten): every column is measured first, graphs take the room the figures leave, so no scrolling from 950x640 up (tested). Memory composition bar, hover values, more facts (cores, caches, virtualization, driver).
- **Processes** (`src/ui/apps_page.rs`): one-line rows; sections Apps, Background processes, Services (folded). The Apps page in Total Control shares this list with its own colors.
- **Look** (`src/ui/look.rs`): colors, Windows' fonts and icons, dialogs. The fonts "semibold" and "icons" exist only in the Task Manager window; using them in the main app would crash it.
- **Pictures without opening the app** (`src/ui/snapshot.rs`, tests only): `TC_SHOTS=<folder> cargo test window_pictures -- --ignored`. Use it for every later design change and look at the images.

## Wrong figures fixed
- Shared GPU memory total: now 47.8 GB as Windows says (was half the RAM), read from DXGI.
- Virtualization reads as off while Windows' hypervisor is using it; the processor's hypervisor flag is now checked too.

## Current state
- 95 tests pass, release build without warnings. Installer: `dist/TotalControl-Setup-0.11.1.exe`. Rollback: `dist/TotalControl-Setup-0.11.0.exe`.
- **NOT PUSHED.** For the installation see the newest entry in the PC handoffs.

## NOT verified
- The real window on the owner's screen (pictures only), and, still from 0.11.0, End on a real app and Run new task starting something.

## Security
- No new rights, network use or logging. All new readings are read-only.
- Pictures show running apps and the local network address; they go to the folder given and must not be committed.

## Next steps
1. Owner tries it. 2. Push only after their OK.
- `AGENTS.md` (rules sync) and the untracked icon pictures are not mine; left alone.
