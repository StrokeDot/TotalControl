Written by: HENRY II · Date: 2026-12-23

# TotalControl: living handoff
Update this one file at the end of a session. Don't add HANDOFF-0NN or FEEDBACK-0NN files.
Keep it under 80 lines. An open item leaves only when it is done or the owner drops it; say which in the log.
Older versions: git log -p -- HANDOFF.md. Before that: the handoffs folder (H = HANDOFF, F = FEEDBACK), read only.

## What the owner wants
- One fast, good-looking app for cooling, lighting, monitoring, drivers and the phone monitor, plus its own Task Manager. "You have to aim for a very high quality design." Dark, one look everywhere.
- **"End task should be end task, no matter if you're doing that with task manager or with total control."** (2026-12-23; also reported in F048: it went to the background, then Close app, then Force close.) And it must not ask: "if I end the task, it shouldn't ask if you're sure that you want to close the tabs".
- Better live performance graphs, and a better look in general (2026-12-23). About 0.13.0: "The animation of the graphic is bad", "I didn't like the change". The graph and the bars must **move smoothly**, only while the window is open; closed, it must not use memory or VRAM for it. About 0.13.1: "I like the animation, but I don't like how it's presented visually", "they're just lines". Shown three moving styles, chose A: glow and depth (0.13.2).
- **Colors must make sense and be the same everywhere**: "Why RAM is yellow up", and another color below. Leave the logos alone.
- **See everything that uses VRAM, and be able to close it**: "give me the information when everything goes and ability to close it if necessary" (2026-12-23; 5 GB was shown as "Driver, Windows and display"). Again after 0.13.3: "I terminated a process, and it still is consuming a lot of VRAM." And which tab, inside Total Control itself: "I want that my task manager point me out where is each one" (not a separate Opera window).
- One row per app, with everything it runs inside it; end one piece without closing the rest (F039, F042).
- Restart an app or Windows Explorer from the right-click menu, and Force close all there (2026-12-23).
- Closing Total Control closes its Task Manager window too; [X] only hides it in the tray (F050).
- Graphs that show the same thing must agree ("Both need to be on sync", F047).
- Quiet fans; cool mode, but full speed in games, also those from GameVault (F044, F048).
- Keep screens simple. No pile of old installers in `dist\` (F051).

## Current state
- **NOT PUSHED**: `bea03c0` (0.13.6, built, not installed), `05459a5` and this note. Pushed 2026-12-24 by HENRY II on the owner's OK: everything up to `5200cc0` (0.13.5, installed), GitHub `main` (public repo). No release.
- **Installed: 0.13.5** in `C:\Program Files\Total Control\` (2026-12-23), in use. **Built, not installed: `dist\TotalControl-Setup-0.13.6.exe`** (Total Control was running).
- Roll back: with the app closed, copy `dist\TotalControl-0.13.4-installed-backup.exe` (or the 0.13.3, 0.13.2, 0.13.1, 0.13.0 or 0.12.6 one) over the installed `TotalControl.exe` (as administrator). The 0.12.6 one is the build with HENRY IV's restart menu. Older: `dist\TotalControl-Setup-0.12.6.exe`.
- 125 tests pass. `target\` 1.4 GB. `AGENTS.md` has an uncommitted rules sync, not from this session.

## Open: the owner tests or decides
1. End task on Opera (0.13.6): no question about the tabs, gone within about a second, and it opens again without recovering. Other apps may still show their "save?" question for up to 3 seconds, then they are ended.
2. End task in Windows' Task Manager on Total Control **or** on its Task Manager window (0.13.1): both must go, also by the clock. [X] on the Task Manager closes only that window; [X] on Total Control hides it. If an icon still stays by the clock, does it vanish when the pointer touches it? (Then it is only Windows' leftover picture.)
3. The look of the live graph (0.13.2, style A; Dashboard and Performance; the Task Manager graphs still have the old look). Movement is liked. Colors (0.13.1): Dashboard, Performance, and the big graphs in the Task Manager.
4. Restart app / Restart Windows Explorer / Force close all in the right-click menu (HENRY IV, `9731a98`, `573f83c`, `a652788`).
5. Quit in the tray closes the Task Manager window too (H051).
6. VRAM tab (H050), counted anew in 0.13.4: Opera must show about 4 GB, and "Driver, Windows and display" must be small. Ending Opera's Graphics part should free its VRAM. AI engines have their own row (0.13.3). GameVault games switch to full speed (H049); unlocking with any real game (H047). Free VRAM button (0.13.5): shows on an app's row once its Graphics part holds 1.5 GB; it asks, ends only that part, and about 6 s later says how much came free.
7. Phone Monitor with the PC Pulse Android app, and the Acer laptop (H030, H033, later no longer mentioned).
8. OK to push and to publish a release.

## Open: to do or find out
1. **The processor reaches 100 °C**: again at 10:22 and 10:24 on 2026-12-23 (radiator fans 55-76%); at 08:26 and 08:27 on 2026-12-23 during builds, pump 82%; at 15% load in the Task Manager; 83 °C at 10% load with the pump and radiator fans at 100% (owner's screenshot). Cooler check still open (PC HANDOFF-102, H044).
2. Native PC Pulse Android app in the Total Control look (H036, H037, later no longer mentioned).
3. A few apps have technical names or a letter instead of an icon (H039, H040).

## Known limits, don't "fix" again
- Websites per browser tab (H042): Windows does not tell. Tested 2026-12-23: Opera's own Task Manager (Shift+Esc) can be read through UI Automation (tab, process number, GPU memory), but it must open on screen, its GPU column must be switched on, and only visible rows are filled in.
- Opera's 4.7 GB belonged to no tab: Opera itself accounted for 380 MB (biggest tab 68 MB). Proven 2026-12-23 20:48 with the owner's OK: ending only its GPU process (4,633 MB) took the card from 11,863 to 7,418 MB; Opera kept running and started a new one at 273 MB, 304 MB after 30 s. The animated wallpaper suspicion was WRONG: Opera has used a still picture (the Windows background) since April. Found 2026-12-24 06:20: the website Tencent Hunyuan 3D (3d.hunyuan.tencent.com/studio, confirmed by the owner). While measuring, Opera's VRAM fell from 7,096 to 1,288 MB in one step and one tab's process let go of 6.7 GB RAM; the site was then loaded again in a new process and Opera settled at 3,279 MB, flat. The site shows its 3D models on the owner's card, and Opera books that under Graphics, not under the tab. Not proven that it also caused the 4.7 GB of 2026-12-23.
- After Opera was closed the card stayed at 7.1 GB (21:04): that was Blender, a constant 4,372 MB since at least 20:24, with `Book_Both_Hands_Anatomy_fixed.blend` (2 GB, unsaved changes) in Material Preview; six 8192 x 8192 pictures, 1.8 GB of pictures loaded. Nothing was locked and Opera left nothing behind.
- Windows, security tools and services have no End button, on purpose (H042).
- Disk and network per app need administrator rights; without them they show "–", never 0 (H041).
- GPU memory per app (`usage::share_vram`, 0.13.4): "Dedicated Usage", except for the desktop (dwm), which counts every program's windows again and gets only what is left of the card's total. "Local Usage" alone misses most of Opera and CUDA programs. Never explain a gap with "Total Committed": that is reserved, not used.
- Shared GPU memory is not in the small GPU graph: another scale (H048).

## Decisions that still hold
- Browsers (`apps::BROWSERS`) get WM_ENDSESSION instead of WM_CLOSE, for End task and Restart: they save the session and leave without asking. Checked on Edge with its own empty profile (`live_browser` ignored test): 17 pieces gone in 0.5 s, none forced, exit "SessionEnded". Before, Opera asked, was ended after 3 s, noted "Crashed" and opened slowly.
- End task asks a windowed app to close, waits 3 s, then ends it with everything it runs. Without a window, or hanging: ended at once. Restart never forces: it waits 8 s and then says so.
- End task on Total Control is a normal Quit, so the fans are handed back. Ended after 8 s if it does not react; the guard then tidies up.
- [X], Alt+F4 and the taskbar arrive as a system command; a bare WM_CLOSE is only posted by another program. `tray::close_is_end_task` uses that, or Windows' Task Manager being in front.
- The Task Manager is a separate process, so it cannot disturb fan control (H041). Total Control waits for it: any ending by another program (exit code 1) ends Total Control too. Total Control closes it with SC_CLOSE, because a bare WM_CLOSE counts as End task.
- Graphs slide on a clock (`charts::Slide`) and run 1 to 2 seconds behind the numbers, so each new piece is known before it shows. Bars glide (`charts::glide`). Both only on the Dashboard and Performance pages, not when hidden, minimized or in Low-GPU mode.
- One color per part everywhere, taken from the Dashboard's top strip and checked for color-blind readability: CPU blue, GPU green, RAM gold, VRAM violet (`charts::SERIES_*`; disks teal). Long graphs are averages per block of seconds, placed at their real time.
- An AI engine started through a terminal or .bat has its own row, named after its script's folder, also when Claude or Codex opened that terminal; an app's own engine stays in that app's row (`apps::engine_rows`). No Restart there: its command would be lost.
- Never stop FanControl, Mystic Light or LightKeeper services without the owner's OK.

## Build and key files
- `cargo test`, `cargo build --release`, then `%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe installer\TotalControl.iss`. Version in `Cargo.toml` and the `.iss`.
- After a silent install from an AI's shell, set the owner of the installed files to Administrators and run `icacls /reset`; otherwise the user account can overwrite them.
- Pictures without opening the app: `TC_SHOTS=<folder> cargo test _pictures -- --ignored` (about 50 s).
- `src/core/apps.rs` (closing), `src/core/tray.rs`, `src/core/guard.rs`, `src/ui/apps_page.rs`, `src/ui/perf_page.rs`, `src/ui/charts.rs`, `src/ui/views.rs`. Specs in `specs\`.

## Last 5 sessions (newest first; drop the oldest)
- 2026-12-23 HENRY II, 0.13.6: End task on a browser no longer asks about the tabs; Blender found as the holder of the remaining VRAM. Security: nothing new, same process checks. Lesson added: closing a browser from outside.
- 2026-12-23 HENRY II, 0.13.5: Free VRAM button (`apps_page::freeable`, `freed_text`; pictures: `free_vram_pictures`). Security: same checks as End (protected apps and services excluded, process number plus start time). Lesson: none.
- 2026-12-23 HENRY II, 0.13.4: the hidden memory was mostly Opera (4.4 GB, shown as 48 MB). Counting replaced; checked in 5 samples: dedicated without dwm is within 4% of the card. Security: nothing new, read-only counters. Lesson corrected.
- 2026-12-23 HENRY II, 0.13.3: AI engines get their own row. Its VRAM estimate was WRONG: it blamed Hunyuan3D for 5 GB; that held about 1 GB.
- 2026-12-23 HENRY II, 0.13.1: owner rejected 0.13.0's motion and colors, and End task still left Total Control by the clock. All three redone. Security: no new rights or network. Lessons added: End task with two processes, live graph motion, color per part.
- 2026-12-23 HENRY II, 0.13.0: End task really ends, also Total Control itself; graphs and Performance page redone; living handoff made. Security: ending still checks process number plus start time; user write access on the installed files removed. Lesson added: End task, graph time axis, installed file owner.
