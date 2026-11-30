Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-029
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-028

1. **Goal**: No change — a reliable fan/RGB control app that runs quietly in the tray and opens cleanly every time.
2. **Wishes**:
   - "Check your corrections, because if not you will fix one thing and damage other."
   - Finish the process (build, commit, hand off) for the tray fix.
3. **Intent**: The app must be trustworthy in the background; a broken tray restore or stalled fan control is worse than a missing feature.
4. **Complaints**:
   - v0.8.12 still froze the animation at the start.
   - After closing to the tray, v0.8.12 would not open again from the tray at all.
   - The AI fixed one thing and broke another; owner wants fixes verified against side effects before handing them over.
5. **What changed since the last report**: Root cause found in the new log (hidden window never woke up; hardware polling also stopped while hidden). v0.8.13 restores the window asynchronously, runs fan control in a background thread independent of the window, and animates fans as soon as the window is visible.
