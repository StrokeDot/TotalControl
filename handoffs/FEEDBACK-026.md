Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-026
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-025

1. **Goal**: No change — clean, fast, authentic hardware-grade Total Control app for both PANDORA and the owner's wife's older Acer laptop, ready to publish on GitHub once visually perfected.
2. **Wishes**:
   - Remove the unnecessary top-right `Settings` button and the confusing bell icon next to it.
   - Make the upper hardware banner less purple and authentic to each hardware brand: Intel blue center, NVIDIA/universal GPU 100% flat front-facing (same flat front view for RAM and motherboard too, matching CPU), MSI red motherboard, black & white RAM.
   - Add a crisp wake-up animation when un-minimizing the app so the sleeping fan animations visibly restart smoothly.
   - Push to GitHub after verifying this updated design.
3. **Intent**: Eliminate visual clutter, right-edge layout/scrollbar clipping, and over-reliance on purple while giving clear tactile feedback that GPU-saving sleep/wake animations are working when restoring the window.
4. **Complaints**:
   - Layout problems in `v0.8.9`: bright white scrollbar overlapped/clipped the right border of the top hardware banner, `Active Profile` stretched wide across the hero banner, and progress bars had slightly lumpy dots.
   - Top-right `Settings` button was redundant (already in sidebar) and the duotone `Bell` icon looked unrecognizable ("what is that icon there").
   - Too much purple in the top hardware strip; GPU, RAM, and Motherboard were angled instead of 100% flat front-facing like the CPU.
5. **What changed since the last report**: All layout/scrollbar issues, top-bar clutter, front-facing brand-accurate icons, and un-minimize fan wake-up spin-up animation are built into `v0.8.10` (`TotalControl-Setup-0.8.10.exe`), awaiting owner test before pushing to GitHub.
