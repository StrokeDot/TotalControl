Written by: HENRY II · Date: 2026-12-13

# SPEC-005: Task Manager like Windows' own, with Performance, Run new task and ending one piece
Date: 2026-12-13 · Written by: HENRY II · Status: agreed

## What
- The Task Manager window follows the Windows layout: menu on the left (Processes, Performance), "Run new task" at the top right, rows with blue use columns. Real logos and Close buttons stay.
- Performance: processor, memory, each disk, each network connection and the graphics card, with live 60-second graphs, details and temperatures.
- Run new task: a small box. Normal rights unless "Run as administrator" is ticked.
- Every piece inside an app is labeled (main part, tab or page, extension, graphics...) and has its own End button.

## Why
"Let's recreate the app to a image or likeness." and "why sometimes it close the whole program, when you cut one thing."

## Done when
- [ ] The window looks like the owner's screenshots and the figures are close to Windows Task Manager.
- [ ] Ending a tab's piece leaves the rest of the browser open; ending the main part warns that everything closes.
- [ ] A command without the tick runs without administrator rights, or does not run at all.
- [ ] Nothing is measured while the window is minimized or closed.

## Not doing
Website names per tab (browsers do not tell other programs), startup apps, services, details, per-core graphs, a command output screen.

## Answers to my questions
Look, Performance, Commands and Closing one piece: "Yes, build it" to all four suggestions.
