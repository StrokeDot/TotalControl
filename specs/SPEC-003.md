Written by: HENRY II · Date: 2026-12-12

# SPEC-003: Apps page (one row per app)
Date: 2026-12-12 · Written by: HENRY II · Status: agreed

## What
A new **Apps** page in the sidebar:
- One row per app with its icon, total memory and processor use, biggest first.
- Click a row to see the processes inside it.
- **Close app** asks first, then asks the app to close normally. If it is still running, **Force close** is offered as a second step.
- Background services sit together in one folded section.

## Why
Task Manager spreads one app over many rows: "Game Vault should only show one", "It should be one showing all this".

## Done when
- [ ] Opera, Claude, Codex, Gemini and GameVault each show as one row.
- [ ] Node and WebView2 helpers are counted under the app that started them.
- [ ] Opera opened from a Discord link still shows as Opera, not under Discord.
- [ ] Windows, security apps and Total Control itself cannot be closed from the page.
- [ ] Nothing is measured while the page is not open or the window is minimized.

## Not doing
Changing Windows Task Manager, disk/network/GPU per app, startup apps, priorities, automatic closing.

## Answers to my questions
- Q: Add this page to Total Control, with one row per app, click to open, and a Close button that asks first? → A: "Yes, build it".
