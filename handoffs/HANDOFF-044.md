Written by: HENRY II · Date: 2026-12-13

# HANDOFF-044
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-043

## What I did (version 0.12.0)
- **Processor speed switch** (`src/core/cpu_speed.rs`): Cool = fast cores limited to 4.5 GHz; Full speed = no limit. At the bottom of the sidebar and in the tray menu.
- **Full speed in games** (on by default): unlocks while a game is in front, and goes back to Cool 60 s after leaving it. A game is a program on Windows' Game Bar list (`HKCU\System\GameConfigStore`) or in a `steamapps\common` folder; Wallpaper Engine is left out.
- **Totals**: every section title shows what its apps use together, in all five columns; the heading shows memory in GB and percent. The graphics total is a sum capped at 100%, so it can differ a little from the heading.
- **Where the memory goes**: lines under the process list that add up to the total in use.

## How it works
- One value in the active power plan, plugged in: `PROCFREQMAX1`, 4500 or 0. Only the hardware worker changes it, on a change or when a check every 30 s finds a difference.
- The first start takes over what the PC has (now limited, see PC HANDOFF-104), so it starts in Cool.
- The limit is removed when Total Control quits or is uninstalled. After a crash or forced close it stays until the next start.

## Current state
- 97 tests pass; release build without warnings. `live_switch` changed this PC's real setting both ways and put it back. Installer: `dist/TotalControl-Setup-0.12.0.exe`. Rollback: `dist/TotalControl-Setup-0.11.1.exe`.
- **NOT PUSHED. NOT INSTALLED** (Total Control was open).

## NOT verified
- Unlocking with a real game; the switch in the real sidebar (checked as a picture on its own); the tray menu items.
- Games that are neither on Windows' list nor from Steam are not recognized: use Full speed by hand.

## Security
- Reads the game list and the path of the program in front; neither is logged or sent. The log only says that a game is in front.

## Own use of the processor (corrects HANDOFF-102 in the PC handoffs)
- Minimized: about 0%. Dashboard open and animating: about 3% processor and 5% graphics (owner's screenshot). The 0.4% measured before was without those animations. Lite mode in Settings turns them down; not changed.

## Next steps
1. Owner closes Total Control, then install. 2. Owner tries a game. 3. Cooler check still open (PC HANDOFF-102).
