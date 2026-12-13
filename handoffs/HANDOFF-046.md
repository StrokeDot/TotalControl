Written by: HENRY II · Date: 2026-12-13

# HANDOFF-046
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-045

## What I did (version 0.12.2)
- **Clean-up after End task** (`src/core/guard.rs`): the app starts a second, tiny process (`--guard <pid>`) that sleeps until the app ends. After a normal Quit it just leaves. If the app was cut off (End task, a crash), it removes the speed limit, hands the fans back and stops the network feed, in the same cases as `on_exit`, then leaves. If Total Control is already open again, it changes nothing.
- It is started through a short-lived `--guard-start`, so it is nobody's child and does not end with the app.
- **Fan fix** (`nct6687d.rs`): after a forced end, the next start saved the leftover "manual" as the motherboard's own state, so even Quit did not give the fans back. Now "automatic" is always what is restored.

## Current state
- 0.12.1 is installed (PC HANDOFF-106). 0.12.2 is built, **NOT INSTALLED, NOT PUSHED**: `dist/TotalControl-Setup-0.12.2.exe`. Rollback: `dist/TotalControl-Setup-0.12.1.exe`.
- 98 tests pass, including one that ends a stand-in program the way End task does. Release build without warnings.
- **Not tested on the real PC**: the helper handing back the real fans (needs admin rights). The log says what happened: lines with `[guard]`.

## Limits
- If something ends every TotalControl process at once (the installer does), the helper goes too. Opening Total Control again puts everything right.
- Lights (RGB) are not touched.

## Next steps
1. Install with Total Control closed. 2. Owner uses End task once; then read `[guard]` in the log and check the limit is 0.
- Security: no new network or rights; the helper has the same rights as the app.
