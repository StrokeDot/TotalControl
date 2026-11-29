Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-010
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-009

1. **Goal**: No change (fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with automatic temperature-driven cooling and flagship dark-neon UI).
2. **Wishes**:
   - Address the CPU 91°C issue and make fans react automatically to rising/falling temperatures (instead of staying pinned at fixed manual 40–45% in FanControl).
   - Ready to disable `FanControl.Service` right now to test Total Control's live automatic cooling.
3. **Intent**: Wants safe, automatic temperature-driven fan & AIO pump cooling that ramps up when hot and quiets down when cool, replacing manual FanControl.
4. **Complaints**: No change.
5. **What changed since the last report**:
   - Owner gave explicit OK to disable `FanControl.Service` for the live automatic cooling test.
   - Built & installed `v0.6.0` with dedicated AIO Pump safety floor (`>= 65%`, zero-RPM stop bug caught & fixed by unit test), `AIO Pump` & `Radiator Fans` labels, change-only NCT6687D writes, and 1-click **Enable Auto Cooling** right inside the Cooling card.
