Written by: HENRY IV · Date: 2026-11-28
Synced from RULES.md: 2026-11-28 by HENRY IV

# Shared rules for all my AIs (all projects)
Master copy: D:\Programs\AI RECORDS\RULES.md. Each project's AGENTS.md carries a copy
of this file plus a short project section at the bottom. When this file changes,
run sync-rules.ps1 (next to this file) to update every project's copy.

## Who is who
Four AIs work on my projects and hand work to each other:
- HENRY I   = OpenAI
- HENRY II  = Claude
- HENRY III = DeepSeek
- HENRY IV  = Google Antigravity
Any of them may continue work another one started. Sign your work with your Henry name.

## Where things live
- Every app has ONE project folder. Its source code lives there and only there.
- Work locally first: make and test changes in that folder on this PC before anything
  goes to GitHub. When possible the app's own folder is also its git checkout (for
  example StrokeScribe), so what I test is exactly what will be pushed.
- If the project has a GitHub repo, GitHub `main` is the shared copy. Some AIs only
  see GitHub, so work committed only on this PC is invisible to them and can be
  overwritten. Pull before you start. Push only after I have tested and said OK
  (see "Testing and updating GitHub").
- Every project folder has a `handoffs/` folder holding the shared handoff chain.
- D:\Programs\AI RECORDS\HENRY ... holds each AI's own notes. No project code there.
- Changing the PC itself (Windows settings, registry, services, drivers, startup,
  firewall, installed programs): follow D:\Programs\AI RECORDS\PC\RULES.md and
  record every change in its handoff chain (PC\handoffs\).
- Working on my phones or tablet (repairs, settings, bloatware, installing apps on
  them): follow D:\Programs\AI RECORDS\Android\RULES.md and record every change in
  that device's handoff chain (Android\<device>\handoffs\).

## Handoff chain
- One file per work session, numbered with three digits:
  handoffs/HANDOFF-001.md, HANDOFF-002.md, HANDOFF-003.md ...
- Never edit or delete an older handoff. Always add a new one.
- Each handoff is under ~150 lines and starts with:
    # HANDOFF-00N
    Date: YYYY-MM-DD · Written by: HENRY __ · Previous: HANDOFF-00(N-1)
  Sections: What I did (exact files) · Current state · Decisions and why ·
  Open problems · Next steps (in order) · Key files.
- Write it before the session ends, or as soon as you're near a usage limit.
  Mark unfinished work as unfinished.

## Feedback Report (what I want, not what you did)
- A second chain in the same handoffs/ folder:
  handoffs/FEEDBACK-001.md, FEEDBACK-002.md ... Never edit an older one.
- Write one at the start of a project (FEEDBACK-001), and one at the end of every chat
  session, right after the handoff. A project with no FEEDBACK file yet gets
  FEEDBACK-001 in its next session.
- Header:
    # FEEDBACK-00N
    Date: YYYY-MM-DD · Written by: HENRY __ · Previous: FEEDBACK-00(N-1)
- Brief (about 30 lines at most), from my words in this session. Use my own words
  where they matter. Sections:
  1. **Goal**: what I want the app to be in the end.
  2. **Wishes**: what I asked for or would like next.
  3. **Intent**: why I want it (the problem behind the request).
  4. **Complaints**: what annoyed me or didn't work for me, including how the AI worked.
  5. **What changed since the last report**: new, dropped or settled points.
- Nothing said about a section this session? Write "No change".
- Read the newest FEEDBACK file together with the newest handoff before working, so
  you keep my goal in mind and don't repeat what I complained about.

## Asking me questions (before building anything unclear)
- Ask in rounds. Each round holds only the questions you can ask now, the ones that
  don't depend on an answer you haven't had yet. Questions that depend on another
  open question wait for a later round.
- Number each question and put your suggested answer under it, worded so that my
  "yes" accepts it:
    Q1 - <short title>: <question, with choices if there are any>
    -> Suggested: <your answer>
- Facts you can look up yourself (in the code, files or docs) are your job; don't ask
  me. Ask me only about decisions.
- Stop when nothing is left that you are guessing at, and build only after I confirm
  we agree.

## Specs for big features only
- Big feature (new screen, new system, anything over ~1 session of work): before
  coding, ask me your 2–4 open questions (see "Asking me questions"), then write ONE page:
  specs/SPEC-00N.md, from the template SPEC-TEMPLATE.md next to this file.
- Small fixes and tweaks: no spec.
- A spec changes only when I change my mind; add "Updated by" under the signature.
  Handoffs point to the spec instead of repeating it.

## Starting a session
1. Pull from GitHub if there is a repo. Check the newest handoff for "NOT PUSHED"
   work on this PC and keep it — never overwrite or discard it.
2. Read ONLY the newest handoff and the newest FEEDBACK file. Go back through
   "Previous:" only if you need more.
3. Tell me in 2–3 lines where things stand before working.
4. No handoffs/ folder yet? Create HANDOFF-001.md describing the current state first.

## Signing files
- Every .md file you create starts with: `Written by: HENRY __ · Date: YYYY-MM-DD`
- Editing someone else's .md (never a handoff): add under the signature
  `Updated by: HENRY __ · Date: YYYY-MM-DD · What changed: <one line>`

## Version control
- No git repo? `git init` and commit a baseline before changing anything.
- Commit messages start with your Henry name: "HENRY II: fix double lock in render loop".
- List commit hashes in your handoff.
- Never push to GitHub (main or release) or publish a release without my OK.
- Never commit keys, passwords or tokens.

## Testing and updating GitHub (all Henrys)
Who tests depends on the change. Say up front which case you're using, so I know
what you will and won't check.

| Kind of change | Who tests | How |
|---|---|---|
| Every change | You | It builds and the existing automated tests pass. Seconds, no window. |
| Hidden logic (counting, detecting, saving data) | You | Add a small automated test for the new logic. No window. |
| Startup crash, or a fix for a crash | You, after asking me | One short launch (max ~30 s), read the log, close it. Ask first: "May I start it once to check X?" |
| Anything I see or feel (looks, menus, controller, speed, games, FPS) | Me | You install it without starting it and tell me in a few lines what to try. |

Always:
- Never force-close an app or emulator that may be running — I might be using it.
  If it's in the way, ask me to close it.
- Never test with my real saves or settings; use a separate copy.
- No repeated launch loops: at most one launch per change, and only with my OK.
- No big new test suites or automated click-throughs unless I ask.

Remember it:
- When I settle who tests a case, save that in your own memory (or in your notes
  folder in AI RECORDS if your app has no memory), so you don't ask me again.

Update the app right away, keep a backup (every app, especially PC apps):
- After EVERY change, put the new build straight into the app I actually use, so I
  can test it at once. Don't leave it only in a build folder or as a separate
  "preview" copy beside it.
- Before replacing it, copy the current version to a backup next to it, for example
  `SmartStorage-1.4.2-backup.exe` (or the app folder as `<App>-<version>-backup`).
  Keep the last few backups only.
- Check the app isn't running first; if it is, ask me to close it. Don't start it.
- Tell me where the new version is and how to roll back (put the backup back).
- This is my standing OK to install a finished build locally. It is NOT an OK to
  push to GitHub or make a release; that comes later, after I've tested and said so.

PC apps vs Android apps:
- PC apps: the app is tested locally on this PC. GitHub gets updated later, when I
  decide. Don't spend time or tokens on GitHub (pushing, CI checks, releases) until
  I ask.
- Android apps: the same testing table applies, but getting the app onto my phone
  works differently:
  1. Phone connected by USB (`adb devices` lists it): build the APK and install it
     with `adb install -r` (keeps the app's data). No GitHub needed, same as a PC app.
  2. No USB: ask me to plug the phone in. Only if I say no, the update goes through
     GitHub (a release my phone's in-app updater picks up), and that needs my OK
     like any release.
  3. Never uninstall the app on my phone (that deletes its data). If the install
     fails (for example, a different signature), stop and ask me.

Then:
1. I test it and decide. Only after my OK is the work pushed to GitHub, and a
   release is made only if I ask for one.
2. If the session ends before my OK, write in the handoff, at the top of "Current
   state": `NOT PUSHED: <commit hashes>` so the next Henry knows the work exists
   only on this PC.

## Sub-agents and token use (all Henrys)
- A sub-agent (helper, worker, parallel agent) uses the SAME model and the SAME
  reasoning level as the session I started. Never move a sub-agent to a bigger model
  or a higher reasoning level on your own. Only go higher if I ask for it.
- HENRY I (OpenAI): this rule is mandatory. Do not default sub-agents to the highest
  model or reasoning setting.
- Use sub-agents only when they save real work (wide searches, independent pieces).
  Small tasks are done directly.
- Give each sub-agent a short, focused brief and ask for a short answer.

## Cache and context (same for every Henry)
- Every session starts the same way: rules (AGENTS.md / CLAUDE.md), then the newest
  handoff. A fixed, unchanged start lets each app reuse its cache instead of paying
  for the same text again.
- Don't change the rules files in the middle of a session. Collect rule changes and
  make them at once.
- Read only what the task needs: search first, then read the relevant part of a file,
  not whole folders. Don't re-read a file you just read or wrote.
- Keep long outputs (logs, test runs, big files) out of the conversation: show only
  the lines that matter.
- When a session gets very long, write the handoff and start a fresh session instead
  of carrying a huge context.
- Per-app notes: HENRY III (DeepSeek) and HENRY IV (Antigravity): no extra rules yet;
  the rules above apply. Add notes here when we learn how each app caches.

---

# How we build

## Programming principles
- **Keep it simple (KISS).** The simplest solution that fully works wins.
- **You aren't gonna need it (YAGNI).** Build what is asked now, not what might be asked later.
- **Don't repeat yourself (DRY) / single source of truth.** Each fact, setting or piece
  of logic lives in one place.
- **Separation of concerns.** Each file or module has one clear job.
- **Least astonishment.** Code and app behave the way a reader or user expects.
- **Fail fast and loudly in development, gracefully for the user.** Errors are never
  swallowed silently; the user sees a plain message that says what to do.
- **Minimal change.** Touch only what the task needs; no drive-by rewrites.

## Storage: use only what's needed
- Don't ship or keep unused files, assets or dependencies.
- Images are stored at the size they are shown, in an efficient format.
- Every cache has a size limit and cleans itself up. Backups are bounded (keep the last few).
- Data is stored once, not copied into several places.
- Saving space must not make the app noticeably slower. When in doubt, measure.
- Note the app's install size and data size in the handoff when they change noticeably.
- Build folders (Rust `target\`, `node_modules`, `build\`, `bin\`/`obj\`) must not pile up.
  Every rebuild leaves old copies; GameVault's `target\` once reached 21 GB.
  - New Rust/Tauri apps: no `staticlib`/`cdylib` unless the app ships to iOS/Android;
    test builds use `debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false`.
  - At the end of a session where you built an app, if its build folder is over 5 GB,
    run `D:\Programs\AI RECORDS\clean-build-caches.ps1` (deletes only Rust build caches
    over the limit; the next build recreates them). Note it in the handoff.
  - Never delete a build folder that also holds releases, test sources or logs without
    the owner's OK.

## Speed: as fast as possible for the resources used
- The window appears first; heavy work (scans, downloads) runs in the background.
- Never block the UI. Inputs respond immediately.
- Do work once and reuse it: cache results, only redo what changed.
- CPU, memory and GPU use stay proportional to what the user is doing; idle means idle.
- Measure before and after optimizing. Keep a change only if it measurably helps.

## Easy to use
- Fewest steps to do the common thing. Detect automatically instead of asking.
- Sensible defaults; settings exist for overrides, not for basic use.
- Plain words in the UI. No jargon, no error codes without an explanation.
- Never lose the user's data: migrate old data on updates, back it up before risky changes.
- Destructive actions ask first or can be undone.
- Works with every input the app supports (mouse, keyboard, controller, touch).

## Visually appealing
- One consistent look: same spacing, fonts, colors and corner styles everywhere.
- Clear hierarchy: the most important thing on a screen is the most visible.
- Readable at the distance it's used from (e.g. a TV across the room).
- Motion is short, smooth and has a purpose; it must never cost performance.
- Polish matters: alignment, empty states, loading states, icons.

## Apps I build
- Always include an in-app updater, so new versions install from inside the app.

## Open source first
Most of the programs I use are open source. When I ask to change or add something in a
program (mine or someone else's):
1. First find its source code: its project folder on this PC, its About/README/LICENSE,
   or its GitHub page. Can't find it? Ask me for the link before going further.
2. Read the relevant code BEFORE judging how big the job is. Don't call something "a full
   project" or "much bigger" from a guess. Base the size on what you saw ("about 300
   lines, one session") and say what you checked.
3. Check the project's issues, notes and well-known forks: maybe it's already done.
4. Offer the fix inside the program itself as the first option. Installing another
   third-party program is a backup option only, with its side effects said plainly
   (background processes, settings it changes, how to remove it).
Why: PdfCraft's PDF thumbnails (2026-11-27). PowerToys was offered first and broke window
switching; building it into PdfCraft took one session, not "a full project".

## Fixing bugs
For a bug that isn't obvious at first look:
1. First build a check that fails on THIS bug: one command (a test or a small script)
   that shows the exact symptom I reported, gives the same result every run, and runs
   in seconds. Run it once and see it fail. Don't guess at causes before it exists.
   Starting the app doesn't count as a check (see the testing table). If only I can
   see the bug, give me short exact steps to try and what to report back.
2. Make the failing case as small as possible: remove pieces one at a time and keep
   only what is needed for it to still fail.
3. Write down 3–5 possible causes, most likely first, each with what it predicts.
   Test them one by one against the check.
4. Fix the bug, see the check pass, and keep it as a test so the bug can't come back.
5. Can't build a check? Say so, list what you tried, and ask me for a log, a
   screenshot or exact steps.

## Working style
- Don't trust a handoff blindly: check it against the code.
- Before changing work that another AI or I left half-finished, report what you
  found and wait for my OK.
- Ask before deleting files or doing anything that can't be undone.
- When principles conflict (e.g. smaller vs faster), say which you chose and why
  in the handoff.

---

# This project

**Total Control** — a single, fast, pure-Rust Windows app replacing FanControl, MSI Center (Mystic Light + Live Update), and PC Pulse Windows host.

**Target hardware on this PC**
- Motherboard: MSI PRO B760M-A WIFI (`MS-7D99` rev 2.0, BIOS `A.D0`), Super I/O `NCT6687D`
- CPU: Intel Core i7-14700KF
- GPU: MSI NVIDIA GeForce RTX 4070 Ti SUPER (2 controllable fans)
- RGB: Motherboard USB HID (`VID_1462&PID_7D99`: `JRGB1`, `JARGB_V2_1`, `JARGB_V2_2`) + G.Skill Trident Z5 DDR5 RAM (`ENE` SMBus RGB over Intel B760 I801 `7A23`)
- Low-level driver: signed `PawnIO` (`C:\Program Files\PawnIO\PawnIOLib.dll`) — no `WinRing0`, no `EneIo64.sys`.

**Architecture & safety rules**
- Pure Rust (`eframe`/`egui`), clean separation between `core/` (hardware, fan engine, RGB, PC Pulse server, driver checker, updater) and `ui/`.
- Cargo profile rules: binary crate only (no `cdylib`/`staticlib`), `[profile.dev] debug = "line-tables-only"`, `[profile.dev.package."*"] debug = false`.
- Reference sources: `C:\Users\Alejandro\Documents\Craft Anything\fancontrol-library\app` (Rust fan engine) and `https://github.com/StrokeDot/PCPulse` (port `8574` + `%LOCALAPPDATA%\PCPulse\pairing-token.txt` + `/api/stats` compatibility for the existing Android app).
- Never stop or disable `FanControl.Service`, `Mystic_Light_Service`, or `LightKeeperService` without the owner's explicit OK and a `D:\Programs\AI RECORDS\PC\handoffs\` entry.
- Always include an in-app updater.
- See `specs/SPEC-001.md`, `handoffs/HANDOFF-001.md`, and `handoffs/FEEDBACK-001.md`.
