Written by: HENRY II · Date: 2026-12-12

# SPEC-004: Our own Task Manager window
Date: 2026-12-12 · Written by: HENRY II · Status: agreed

## What
- A second icon next to the clock. One click opens only the Task Manager, in a normal window that can be moved, resized and left open. Clicking again brings the open window to the front.
- One row per app with the app's real logo: processor, memory, disk, network and graphics card, plus Close app. Click a row for the processes inside it.
- Totals for the whole PC above each column; click a column to sort by it. A search box.
- The Apps page inside Total Control shows the same list.

## Why
"Let's recreate task manager in total control ... same logos, same information, but better organized." Opening all of Total Control just for this is too much.

## Done when
- [ ] The tray icon opens the window without opening Total Control.
- [ ] The five columns show figures close to Windows Task Manager.
- [ ] Closing or crashing the window never affects fan control (it is a separate process).
- [ ] Nothing is measured while the window is closed or minimized.

## Not doing (not chosen for the first version)
Performance graphs, startup apps, services and details. Replacing Windows Task Manager or Ctrl+Shift+Esc.

## Answers to my questions
- Q: How should it open? → "Its own icon".
- Q: What kind of window? → "Normal window".
- Q: Which parts first? → "Apps" only.
