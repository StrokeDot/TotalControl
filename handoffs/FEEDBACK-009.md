Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-009
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-008

1. **Goal**: No change (fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with a flagship dark-neon UI closely matching `Neon Total Control Dashboard.png`).
2. **Wishes**:
   - Fix the remaining layout overflow along the right edge (Phone Monitoring card and `VRAM` tile clipping, marked with a red box in screenshot) and tight fan RPM/% spacing.
   - Understand what each of the 4 fan channels and their live percentages/RPMs mean physically on this PC.
3. **Intent**: Wants crisp, properly aligned layout with zero clipping and clear understanding of their real hardware cooling setup before switching control over.
4. **Complaints**:
   - Right edge of the Phone Monitoring bezel and `VRAM 24%` tile overflowed/clipped on the right side of the window in v0.5.1.
5. **What changed since the last report**:
   - Confirmed live fan percentages (`40%`, `45%`, `45%`, `40%`) match FanControl's exact hardware readings; explained physical mapping (`CPU_FAN1` = AIO pump, `PUMP_FAN1` = radiator/case fans, GPU Fan 1 & 2 = RTX 4070 Ti SUPER).
   - Fixed right-edge horizontal overflow, bottom pill fit, and fan RPM/% spacing in v0.5.2.
