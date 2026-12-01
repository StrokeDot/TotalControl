Written by: HENRY IV · Date: 2026-12-02

# FEEDBACK-035
Date: 2026-12-02 · Written by: HENRY IV · Previous: FEEDBACK-034

1. **Goal**: Reliable, rock-solid Total Control window behavior across tray hide/restore, minimize, maximize, and fullscreen gaming, ready to publish to GitHub.
2. **Wishes**:
   - Fix Total Control collapsing into a tiny `~16×38` stub at the top-left of the screen and refusing to appear when trying to maximize/restore.
3. **Intent**: Window must always reopen cleanly at full usable size on click/restore/maximize without ever getting stuck as an invisible tiny sliver.
4. **Complaints**:
   - In `v0.8.18` (launched `--minimized`, closed to tray, restored while gaming), Total Control collapsed to a tiny vertical pill at top-left `(0, 0)` and would not appear when trying to maximize.
5. **What changed since the last report**:
   - Fixed in `v0.8.19` (`58 passed, 0 warnings`): stopped sending spurious `Minimized(false)` onto non-minimized/maximized windows, preserved `SW_SHOWMAXIMIZED` on tray restore, and added automatic Win32 + egui collapsed/off-screen window self-heal (`1320×840` centered) with geometry logging.
