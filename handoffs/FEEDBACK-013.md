Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-013
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-012

1. **Goal**: Clean, flagship-looking dark-neon Rust control app (`Total Control`) replacing FanControl, MSI Center, and PC Pulse with accurate live auto-cooling, RGB, and clear Drivers & BIOS updates.
2. **Wishes**: Fix layout overlapping on the Drivers & BIOS page, clean up the hero logo presentation, and clarify where **Enable Auto Cooling** is (also accessible on the Cooling page).
3. **Intent**: Screenshots of v0.7.1 showed that live Drivers & BIOS detection worked (`BIOS A.D0 -> A.H0`, `3 updates available`), but the card rows collided horizontally, the hero TC logo had ugly flat circles behind it, and the Cooling (Fans) page didn't show an **Enable Auto Cooling** button.
4. **Complaints**: "Layouts problems, bad logo presentation" (Drivers & BIOS overlapping cards + two clunky circles behind the hero TC logo).
5. **What changed since the last report**:
   - **Settled (v0.7.2):** Fixed `egui` top-down layout inside all Drivers & BIOS cards, removed the hard circles behind the hero TC logo, and added a clear Live Auto Cooling status + **Enable Auto Cooling** banner right at the top of the Cooling (Fans) page.
   - **Next:** Owner stops `FanControl.Service` in Terminal (Admin) and runs the live auto-cooling test to bring down the `99°C` CPU temp.
