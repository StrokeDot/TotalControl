Written by: HENRY IV · Date: 2026-12-02

# FEEDBACK-036
Date: 2026-12-02 · Written by: HENRY IV · Previous: FEEDBACK-035

1. **Goal**: Total Control Windows app is now good enough for daily use after moving the non-BIOS update notice to the top bar; next goal is translating Total Control's UI into the native `PC Pulse` Android app so the phone doesn't need Google Chrome.
2. **Wishes**:
   - Move the `"1 update"` indicator out of the `Motherboard & BIOS` box (where it falsely looked like a BIOS update) and place it in the top bar right next to `Auto Cooling Active`.
   - Upgrade the `PC Pulse` Android app so it natively displays Total Control's frosted-glass interface without opening Google Chrome.
3. **Intent**: Keep BIOS status unambiguous and give the phone companion a true native app experience matching the PC dashboard.
4. **Complaints**:
   - Showing `"1 update"` under `BIOS A.H0` made it look like the BIOS needed an update when it was actually a driver update.
   - Having to open Google Chrome on the phone to view Total Control's mobile UI is clunky compared to using the native `PC Pulse` Android app.
5. **What changed since the last report**:
   - Completed final Total Control UI adjustment in `v0.8.20` (`58 passed, 0 warnings`, `TotalControl-Setup-0.8.20.exe` ready).
   - Confirmed `StrokeDot/PCPulse` (`android/` + `windows/`) is accessible on GitHub and ready to upgrade next.
