Written by: HENRY IV · Date: 2026-11-28

# FEEDBACK-001
Date: 2026-11-28 · Written by: HENRY IV · Previous: none (first feedback report)

1. **Goal**: One clean, pure-Rust Windows app ("Total Control") that merges FanControl, MSI Center (Mystic Light + safe motherboard driver/BIOS updates), and PC Pulse into a single replacement so FanControl and MSI Mystic Light can be uninstalled completely.
2. **Wishes**:
   - Automatic temperature-driven fan control out of the box ("if things increase in temperature, fans increase speed accordingly to maintain proper temperature, and reduce vice versa") without tedious manual setup.
   - Control motherboard RGB and G.Skill DDR5 RAM RGB so the leftover background MSI lighting service can also be removed cleanly.
   - Reuse the existing PC Pulse Android app directly for live phone monitoring (keep name or rename to Total Control later).
   - Safe, effective motherboard driver & BIOS update checker/updater.
   - Focus on functionality first, polish visual design later (mockup shared as future visual target).
3. **Intent**: Eliminate MSI Center bloat/crashes, avoid conflicting background services, remove the hassle of manual FanControl configuration, and have one unified control center for cooling, lighting, live stats, phone view, and safe motherboard updates.
4. **Complaints**:
   - FanControl is too manual to set up automatic temperature-based cooling.
   - MSI Center's background services were heavy/problematic and had to be disabled, yet a Mystic Light service still had to stay running just to keep RAM RGB lights on.
5. **What changed since the last report**: Initial project feedback recorded; extra MSI Center features (beyond cooling, lighting, monitoring, and driver checks) are on hold until the owner checks MSI Center.
