Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-007
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-006

1. **Goal**: No change (fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with a flagship dark-neon UI closely matching `Neon Total Control Dashboard.png`).
2. **Wishes**:
   - Work **layer by layer** instead of changing the whole UI at once so each element reaches high quality faster.
   - Layer 1 focus: make the **4 fans** look like the original reference image's glowing fan with smooth **60 FPS** animation, and give the **2 RAM sticks** a crisp **SVG-style look** where clicking one highlights it, clicking again/going back returns to normal, and clicking the other highlights that one.
   - Confirm whether the PC really has 4 detected fan channels (and plans to ask later about the 100% reading).
3. **Intent**: Wants crisp, studio-quality visuals on each widget one layer at a time without regressions, plus smooth 60 FPS motion.
4. **Complaints**:
   - Doing the entire dashboard redesign at once wasn't converging fast enough to the reference look; fan animation wasn't 60 FPS (`60ms` repaint was ~16 FPS); RAM sticks needed a cleaner SVG look and cleaner click-to-highlight / return-to-normal toggling.
5. **What changed since the last report**:
   - **Confirmed working:** Live physical RAM RGB lighting is now working on the owner's PC!
   - Settled workflow: refine UI **layer by layer**, starting with Layer 1 (4 studio 60 FPS fans + clickable SVG-look 2-stick RAM).
