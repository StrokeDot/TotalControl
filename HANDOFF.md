Written by: HENRY II · Date: 2026-12-23

# TotalControl: living handoff
Update this one file at the end of a session. Don't add HANDOFF-0NN or FEEDBACK-0NN files.
Keep it under 80 lines. An open item leaves only when it is done or the owner drops it; say which in the log.
Older versions: git log -p -- HANDOFF.md. Before that: the handoffs folder (H = HANDOFF, F = FEEDBACK), read only.

## What the owner wants
- One fast, good-looking app for cooling, lighting, monitoring, drivers and the phone monitor, plus its own Task Manager. "You have to aim for a very high quality design." Dark, one look everywhere.
- **"End task should be end task, no matter if you're doing that with task manager or with total control."** (2026-12-23; also reported in F048: it went to the background, then Close app, then Force close.)
- Better live performance graphs, and a better look in general (2026-12-23).
- One row per app, with everything it runs inside it; end one piece without closing the rest (F039, F042).
- Restart an app or Windows Explorer from the right-click menu, and Force close all there (2026-12-23).
- Closing Total Control closes its Task Manager window too; [X] only hides it in the tray (F050).
- Graphs that show the same thing must agree ("Both need to be on sync", F047).
- Quiet fans; cool mode, but full speed in games, also those from GameVault (F044, F048).
- Keep screens simple. No pile of old installers in `dist\` (F051).

## Current state
- **NOT PUSHED**: everything after `cb92d56` (0.12.3), up to and including 0.13.0 (`2182ab1` End task, `6195537` graphs) and this handoff. Push only after the owner's OK.
- **Installed: 0.13.0** in `C:\Program Files\Total Control\` (2026-12-23), not started. Total Control was not running.
- Roll back: with the app closed, copy `dist\TotalControl-0.12.6-installed-backup.exe` over the installed `TotalControl.exe` (as administrator). That is the build with HENRY IV's restart menu. Older: `dist\TotalControl-Setup-0.12.6.exe`.
- 117 tests pass. `target\` 1.4 GB. `AGENTS.md` has an uncommitted rules sync, not from this session.

## Open: the owner tests or decides
1. End task (0.13.0): an app that asks something while closing (Opera did) must be gone about 3 seconds later.
2. End task on Total Control: from its own Task Manager, and from Windows' Task Manager with the window open. It must quit, not go to the tray. [X] must still hide it. **Windows' Task Manager is not checked: how it asks was reasoned, not seen.**
3. The new graphs and the Live System Performance page.
4. Restart app / Restart Windows Explorer / Force close all in the right-click menu (HENRY IV, `9731a98`, `573f83c`, `a652788`).
5. Quit in the tray closes the Task Manager window too (H051).
6. VRAM tab (H050). GameVault games switch to full speed (H049); unlocking with any real game (H047).
7. Phone Monitor with the PC Pulse Android app, and the Acer laptop (H030, H033, later no longer mentioned).
8. OK to push and to publish a release.

## Open: to do or find out
1. The processor reached 97 to 100 °C in short peaks during builds, with the pump at 82%. Cooler check still open (PC HANDOFF-102, H044).
2. Native PC Pulse Android app in the Total Control look (H036, H037, later no longer mentioned).
3. A few apps have technical names or a letter instead of an icon (H039, H040).

## Known limits, don't "fix" again
- Names of websites per browser tab are not available to other programs (H042).
- Windows, security tools and services have no End button, on purpose (H042).
- Disk and network per app need administrator rights; without them they show "–", never 0 (H041).
- GPU memory per app comes from "Local Usage"; "Dedicated Usage" counts far too much (H050).
- Shared GPU memory is not in the small GPU graph: another scale (H048).

## Decisions that still hold
- End task asks a windowed app to close, waits 3 s, then ends it with everything it runs. Without a window, or hanging: ended at once. Restart never forces: it waits 8 s and then says so.
- End task on Total Control is a normal Quit, so the fans are handed back. Ended after 8 s if it does not react; the guard then tidies up.
- [X], Alt+F4 and the taskbar arrive as a system command; a bare WM_CLOSE is only posted by another program. `tray::close_is_end_task` uses that, or Windows' Task Manager being in front.
- The Task Manager is a separate process, so it cannot disturb fan control (H041).
- Graph colors were checked for color-blind readability: blue CPU, orange GPU, violet RAM, green VRAM. Long graphs are averages per block of seconds, placed at their real time.
- Never stop FanControl, Mystic Light or LightKeeper services without the owner's OK.

## Build and key files
- `cargo test`, `cargo build --release`, then `%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe installer\TotalControl.iss`. Version in `Cargo.toml` and the `.iss`.
- After a silent install from an AI's shell, set the owner of the installed files to Administrators and run `icacls /reset`; otherwise the user account can overwrite them.
- Pictures without opening the app: `TC_SHOTS=<folder> cargo test _pictures -- --ignored` (about 50 s).
- `src/core/apps.rs` (closing), `src/core/tray.rs`, `src/core/guard.rs`, `src/ui/apps_page.rs`, `src/ui/perf_page.rs`, `src/ui/charts.rs`, `src/ui/views.rs`. Specs in `specs\`.

## Last 5 sessions (newest first; drop the oldest)
- 2026-12-23 HENRY II, 0.13.0: End task really ends, also Total Control itself; graphs and Performance page redone; living handoff made. Security: ending still checks process number plus start time; user write access on the installed files removed. Lesson added: End task, graph time axis, installed file owner.
- 2026-12-23 HENRY IV, 0.12.6: right-click Restart and Force close all (ran at the same time as the session above, not signed in).
- 2026-12-20 HENRY IV: cleanup, 87 MB (H052).
- 2026-12-20 HENRY IV, 0.12.6: Task Manager closes with Total Control (H051).
- 2026-12-20 HENRY IV, 0.12.5: VRAM tab (H050).
