Written by: HENRY IV · Date: 2026-12-01

# FEEDBACK-033
Date: 2026-12-01 · Written by: HENRY IV · Previous: FEEDBACK-032

1. **Goal**: A cohesive, visually polished pure-Rust Windows control hub where every panel shares the sleek frosted-glass 3D look of the left sidebar, with smooth live telemetry and intuitive fan & lighting controls.
2. **Wishes**:
   - Replace the 2×2 Live Performance stat tiles with a clean stacked consumption list (CPU, RAM, GPU + VRAM paired with GPU) with smoothly animated bars.
   - Make `Custom` cooling mode allow dragging the Dashboard fan bars directly.
   - Unify the whole UI around the left sidebar's style: replace mismatched flat icons on Cooling, Motherboard Lighting, RAM Lighting, Phone Monitor, and Live Performance; restyle `Auto Cooling Active`, Motherboard/RAM switches, and Phone Monitor; make Intel CPU slightly smaller and NVIDIA GPU bigger in the top banner without breaking alignment.
3. **Intent**: Match the entire app to the premium visual standard of the left sidebar and remove friction from custom fan control and live consumption monitoring.
4. **Complaints**:
   - Mismatched flat icons (`RAM Lighting`, `Motherboard Lighting`, `Phone Monitor`) and flat teal `Auto Cooling Active` pill clashed with the left sidebar.
   - Selecting `Custom` cooling mode did not let the user drag the fan bars directly on the Dashboard.
5. **What changed since the last report**:
   - Wrote `specs/SPEC-002.md` and implemented all requested upgrades in `v0.8.17` (`55 passed` tests, `0 warnings`, `TotalControl-Setup-0.8.17.exe` ready for testing).
