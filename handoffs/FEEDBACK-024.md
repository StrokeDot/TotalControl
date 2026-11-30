Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-024
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-023

1. **Goal**: No change — polished, flagship-grade pure-Rust PC control app that runs smoothly on both high-end desktops (PANDORA) and older laptops (wife's Acer).
2. **Wishes**:
   - Smooth animation when switching between tabs.
   - Confirm animations automatically sleep (0% GPU) when minimized or closed to tray, and resume when opened.
   - Add a Low-GPU / Lite Mode option replacing rotating fan animations with a simpler low-GPU visual for wife's older laptop.
3. **Intent**: Fluid flagship polish on PANDORA, and ultra-light near-zero GPU overhead when installed on an older laptop.
4. **Complaints**: No complaints — `v0.8.7` sidebar icons and UI screenshots looked great; spotted and fixed one tiny `→` (`□`) glyph in Settings.
5. **What changed since the last report**:
   - **Confirmed:** Auto-sleep animations on minimize/tray/unfocus were already built and active.
   - **Done:** Smooth 180 ms tab cross-fade + gliding active sidebar pill, Low-GPU / Lite Mode (static 1 Hz radial fan gauge + Settings toggle), and glyph/warning cleanup shipped in `v0.8.8`.
   - **Pending:** Owner test of `v0.8.8` and OK to push/release on GitHub.
