Written by: HENRY IV · Date: 2026-12-02

# FEEDBACK-037
Date: 2026-12-02 · Written by: HENRY IV · Previous: FEEDBACK-036

1. **Goal**: Wrap up Total Control cleanly (`v0.8.21`), push to GitHub when approved, and translate Total Control's UI into the native `PC Pulse` Android app so the phone no longer needs Google Chrome.
2. **Wishes**:
   - Fix the stretched top-bar pill bug from `v0.8.20` right away.
   - Proceed next with updating the native `PC Pulse` Android app (`StrokeDot/PCPulse`).
3. **Intent**: Clean top bar with compact right-aligned pills before finalizing Total Control and starting on the Android companion app.
4. **Complaints**:
   - In `v0.8.20`, `Auto Cooling Active` stretched across the entire top bar and pushed `1 Driver Update` / `1 Alert` over the `Total Control` title.
5. **What changed since the last report**:
   - Fixed in `v0.8.21` (`59 passed, 0 warnings`) using exact measured text-galley width + a headless `egui` layout test verifying right-aligned, non-overlapping pills.
