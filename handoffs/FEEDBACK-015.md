Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-015
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-014

1. **Goal**: No change — one fast, clean Rust app replacing FanControl, MSI Center (Mystic Light + Live Update), and PC Pulse, with quiet, pleasant cooling acoustics on PANDORA.
2. **Wishes**:
   - Wants steady/constant fan speed options (different fixed levels without revving up and down) in addition to auto curves.
   - Wants to fix the i7-14700KF high temperature problem ("since ever the processor has been like this"), using real community experience from Reddit for this exact Intel CPU + MSI board.
3. **Intent**:
   - BIOS `A.H0` helped make the PC a little less noisy, but the CPU still runs hot and the owner prefers calm, steady fan acoustics and wants to solve the root cause of the lifelong high CPU temps.
4. **Complaints**:
   - Clicking **`Quiet`** in v0.7.3 "does not do anything" (fixed in v0.7.4 with genuinely quieter Quiet curve, 95°C emergency threshold, and instant preset transition + toast feedback).
   - Couldn't enter MSI BIOS by pressing `Del` on normal reboot (solved immediately using Windows `shutdown /r /fw /t 0`).
5. **What changed since the last report**:
   - **Settled:** BIOS `A.D0 → A.H0` flashed and verified live; **v0.7.4** built and installed with **Steady Silent / Balanced / Cool** modes and instant `Quiet` switching.
   - **New:** Starting root-cause temperature fix for i7-14700KF (BIOS `CPU Lite Load` + `IA CEP` + power limits, and AIO coldplate check if idle stays high).
