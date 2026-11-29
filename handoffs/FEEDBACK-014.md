Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-014
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-013

1. **Goal**: Quiet, smooth, reliable pure-Rust PC control app (`Total Control`) replacing FanControl, MSI Center, and PC Pulse.
2. **Wishes**:
   - Eliminate annoying "up and down" fan noise revving on the i7-14700KF AIO cooler.
   - Update motherboard BIOS from `A.D0` to `A.H0` once a functional USB drive is found.
   - Fix small layout touches (`MB & BIOS` divider overlap and `3,973 RPM100%` spacing).
3. **Intent**: Live auto-cooling dropped CPU from `99°C` to `76°C`, proving Total Control works, but the fans were revving noisily up and down near 95–100% on normal bursts.
4. **Complaints**: Fans making too much "up and down" noise; minor layout spacing glitches on `MB & BIOS` tile and `AIO Pump` card.
5. **What changed since the last report**:
   - **Settled:** FanControl removed and replaced by Total Control live auto-cooling (`PC\handoffs\HANDOFF-047.md`). Installed **v0.7.3** with 8-second AIO temp smoothing, calmer 14th-gen curves, and both layout fixes.
   - **In progress:** Owner searching for a functional USB drive for the safe MSI M-Flash BIOS `A.H0` update.
