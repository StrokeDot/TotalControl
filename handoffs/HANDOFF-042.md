Written by: HENRY II · Date: 2026-12-13

# HANDOFF-042
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-041

## What I did (specs/SPEC-005.md, version 0.11.0)
- **Windows-like window**: `src/ui/task_window.rs` (folding menu: Processes, Performance; Run new task at the top right), flat rows with blue use columns in `src/ui/apps_page.rs`.
- **Performance tab**: `src/core/perf.rs` (one thread, once a second) and `src/ui/perf_page.rs`. Sources: PDH counters, disk queries opened with no read/write right, GetIfTable2, NVML, PawnIO for the processor temperature (read only).
- **Labels and End per piece**: `PieceKind`, `piece_kind`, `end_piece` in `src/core/apps.rs`. The label comes from `--type=` in the command line; only the label is kept, never the command line.
- **Run new task**: `src/core/run_task.rs`.
- `usage.rs`: the PDH code became the reusable `Pdh`.

## Current state
- **NOT PUSHED.** Built, NOT INSTALLED: `dist/TotalControl-Setup-0.11.0.exe`. 0.10.0 is installed and running. Rollback: `dist/TotalControl-Setup-0.10.0.exe`.
- 94 tests pass, release build without warnings. One performance reading took about 7 ms (debug build). `target` 1.7 GB.
- Labels and performance figures were checked on this PC with read-only tests (`live_app_list`, `live_performance`).

## NOT verified
- The window's look, End on a real app, and Run new task actually starting something. Normal-rights start needs an administrator process, which the test shell is not.
- Processor temperature (administrator only). D: gave no temperature in the test and may show "–".
- Log lines to read after the first use: `[perf] Performance sources`, `[tasks] Run new task`, `[apps] Closing`.

## Decisions and why
- Total Control runs as administrator, so a task without the tick is started with the Windows desktop's (Explorer's) token. If that is missing or itself elevated, nothing is started (fail closed).
- Windows folders are searched before PATH, so a planted program cannot pose as a Windows one.
- The typed command is never logged. The administrator tick resets every time the box opens.
- Windows, security tools, services and Total Control have no End button.
- Website names per tab are not available to other programs. Open-source search: RustWTM (MIT) was the closest; only its listing was read and nothing was reused.

## Next steps
1. Owner closes Total Control, then installs 0.11.0 and tries it. 2. Read the log lines above. 3. Push only after their OK.
- `AGENTS.md` has an uncommitted rules sync from before this session; left alone.
