Written by: HENRY IV · Date: 2026-12-01

# FEEDBACK-030
Date: 2026-12-01 · Written by: HENRY IV · Previous: FEEDBACK-029

1. **Goal**: One fast, clean, low-overhead pure-Rust Windows app replacing FanControl, MSI Center (Mystic Light + Live Update), and PC Pulse host — cool, quiet, reliable across tray hide/restore and Windows Sleep/Wake, and ready to publish on GitHub.
2. **Wishes**:
   - Investigate why CPU usage/temperature spiked when Total Control was minimized/closed to the System Tray (compared to when the window was open on GPU) and reduce CPU heat/load in the background.
   - Fix fans running at full speed after waking the PC from Sleep even when there is no heat (previously required re-clicking `Steady Silent` manually).
3. **Intent**: The Intel i7-14700KF runs hot under load, so Total Control must never waste CPU cycles in the background or lose fan control after Sleep; background monitoring should stay cool and silent automatically.
4. **Complaints**:
   - Closing Total Control to the System Tray pinned `3.5%` CPU (100% of one core), spiking Intel CPU temps to `70–100°C` and tripping Thermal Guard.
   - Waking the PC from Sleep left the fans stuck at full speed despite low temps until the user manually clicked `Steady Silent` again.
5. **What changed since the last report**:
   - Root-caused the hidden-tray CPU spike to an upstream `eframe 0.31` `ControlFlow::Poll` bug on `SW_HIDE` windows (not background polling itself) and fixed it in `v0.8.14` (true `~0.0%` CPU & `0%` GPU in tray).
   - Fixed Sleep-wake full-speed fans in `v0.8.14` (immediate wake re-apply in background worker + 3-second readback self-heal).
   - Pending owner verification of `v0.8.14` before pushing to GitHub.
