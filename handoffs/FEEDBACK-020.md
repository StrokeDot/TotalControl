Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-020
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-019

1. **Goal**: No change — one fast, polished, pure-Rust Windows app (Total Control) replacing FanControl, MSI Center/Mystic Light, and PC Pulse, working cleanly on PANDORA and wife's Acer laptop.
2. **Wishes**:
   - Wanted DDR5 RAM lights to turn off automatically when putting the PC to sleep (and understand why the hardware couldn't turn off the LEDs separately from RAM power).
   - Wants further UI polish/improvements on top of `v0.8.3` ("need improvoments but we are going there") — will share specifics next.
3. **Intent**: Sleeping PC shouldn't leave bright DDR5 RAM LEDs glowing in the room while everything else is off.
4. **Complaints**: No complaints about AI workflow; `v0.8.3` UI still needs more polish before feeling finished.
5. **What changed since the last report**:
   - **New:** Built Sleep/Wake RGB blackout & auto-restore (plus wired startup RGB apply) in `v0.8.4`.
   - **Pending:** Owner's Sleep/Wake test on `v0.8.4` and owner's UI improvement notes.
