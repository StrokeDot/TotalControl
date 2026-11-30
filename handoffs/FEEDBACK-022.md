Written by: HENRY IV · Date: 2026-11-30

# FEEDBACK-022
Date: 2026-11-30 · Written by: HENRY IV · Previous: FEEDBACK-021

1. **Goal**: No change — unified, calm, polished, pure-Rust Windows PC control app (Total Control) with smooth acoustics and flagship visual polish.
2. **Wishes**:
   - Wanted a cooling protocol where occasional brief temperature spikes leave the fans steady/calm, and fans only ramp up when high heat becomes constant/sustained.
   - Registering MSI MAG CoreLiquid C240 for RMA after confirming room-temperature radiator exhaust air during 95–100°C spikes.
3. **Intent**: Stop annoying *whoosh → quiet → whoosh* fan revving caused by brief spikes while still keeping the CPU safely protected under sustained heat.
4. **Complaints**:
   - Pushed back (rightly) against assuming hardware failure without proving it first — wanted clear evidence and honest verification before blaming hardware.
   - Instant fan revving on brief spikes was annoying.
5. **What changed since the last report**:
   - **Done:** Investigated live spikes (confirmed room-temp radiator exhaust + MAG CoreLiquid C240) and built the Sustained-Heat Thermal Guard Protocol in `v0.8.6`.
   - **Pending:** Owner's live test of `v0.8.6` (acoustics + icons + sleep RGB) and MSI RMA registration.
