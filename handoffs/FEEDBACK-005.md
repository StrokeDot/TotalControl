Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-005
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-004

1. **Goal**: No change (single, fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with a sleek dark-neon UI matching `Neon Total Control Dashboard.png`).
2. **Wishes**:
   - Actually make changing individual RAM stick colors work (both visually and on hardware).
   - Detect hardware directly from the motherboard ("just put what the motherboard is telling you to put. Don't follow just my advice") — show ONLY the 2 sticks actually installed, no more, no less.
   - Make the RAM stick visual and overall design look much closer to the uploaded reference image (`Neon Total Control Dashboard.png`).
3. **Intent**: Wants Total Control to be accurate to the real hardware automatically without fake/extra options, to look polished like the reference design, and to actually work when changing RAM colors.
4. **Complaints**:
   - Trying to change the RAM sticks' colors in v0.2.0 didn't work.
   - Showing 4 slots / offering 4 sticks when only 2 sticks are installed ("I only have two sticks, so the program should only offer what you have, no more, no less").
   - The v0.2.0 flat vertical RAM preview looked "still far away from what we saw in the image".
5. **What changed since the last report**:
   - Settled: Do NOT show empty DIMM slots or a manual 4-stick option — always auto-detect installed sticks directly from motherboard SMBIOS (`2x32 GB Team Group Inc UD5-6000` in `DIMMA2` & `DIMMB2`).
   - Settled: Redesigned RAM preview to 3D isometric angled glowing sticks + aligned overall dashboard styling (neon sliders, vertical top-strip dividers & icons, sidebar aurora, smartphone bezel, area-filled chart, 4-across Live Performance tiles) closely to `Neon Total Control Dashboard.png`.
