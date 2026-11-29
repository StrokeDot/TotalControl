Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-008
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-007

1. **Goal**: No change (fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with a flagship dark-neon UI closely matching `Neon Total Control Dashboard.png`).
2. **Wishes**:
   - Fan percentage/bar and fan spin animation must accurately reflect real live RPM / effort (faster when working harder, slower when calm), not be stuck at `100%` and `30%`.
3. **Intent**: Wants trustworthy, accurate live fan readouts and animation that visibly match what the hardware is actually doing.
4. **Complaints**:
   - In v0.5.0, the Cooling card showed `CPU Fan` and `Pump Fan` stuck at `100%` (even though Pump Fan was only ~1,116 RPM) and both GPU fans frozen at `30%` instead of moving with actual RPM/effort; `RPM` and `100%` also ran together without a gap.
5. **What changed since the last report**:
   - Fixed root cause in v0.5.1: Cooling card now displays real hardware PWM % (`current_percent` from NCT6687D + NVML) instead of unapplied `target_percent`, removed misleading Monitor-Only `Thermal Boost 100%` badge, increased RPM-to-spin-speed contrast at 60 FPS, and fixed `RPM` / `%` spacing.
