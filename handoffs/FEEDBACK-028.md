Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-028
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-027

1. **Goal**: No change — rock-solid, visually polished Total Control app with reliable background/tray operation and diagnostic logging before publishing to GitHub.
2. **Wishes**:
   - Make sure Total Control writes an error log so crashes, freezes, and fan/hardware problems can be diagnosed immediately.
   - Fix the tray-restore freeze bug completely so closing to System Tray and reopening always restores cleanly and quietly.
3. **Intent**: Prevent silent hangs or white-screen freezes from disrupting fan control (which made the fans spin loud) and ensure any future issue leaves a clear diagnostic trail.
4. **Complaints**:
   - Closing Total Control to the System Tray and reopening it turned the screen white, froze animations, and caused the fans to get loud.
   - No error log existed yet to inspect what happened during the freeze.
5. **What changed since the last report**: Built rotating error/panic/stall/thermal logger (`%APPDATA%\TotalControl\logs\totalcontrol.log` + **Open Error Log** button in Settings) and eliminated the cross-thread / re-entrant Win32 `ShowWindow` tray-restore deadlock + white clear color in `v0.8.12` (`TotalControl-Setup-0.8.12.exe`).
