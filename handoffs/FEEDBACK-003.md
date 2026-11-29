Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-003
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-002

1. **Goal**: No change — unified, clean pure-Rust `Total Control` app replacing FanControl, MSI Center, and PC Pulse host.
2. **Wishes**:
   - Move ahead with Fan Control + Light Control on whatever hardware can be controlled (Motherboard headers + DDR5 RAM RGB) without bothering with extra MSI Center features.
   - Fan Control must automatically detect the actual fans physically present in the PC (no fake/static fan lists).
3. **Intent**: Avoid MSI Center completely ("MSI Center is such bad software my GOD") and ensure Total Control reflects and safely manages the real fans and lights installed in this PC.
4. **Complaints**:
   - MSI Center's SDK update popup and service locking (`CPU_Engine_x64.dll`) reinforced how painful and bloated MSI Center is.
5. **What changed since the last report**:
   - **Settled (dropped):** Extra MSI Center modules (Q3) are officially dropped — no need to inspect MSI Center further.
   - **Added:** Full 16-header `NCT6687D` + `NVML` dynamic real-fan detection, per-header MSI `MS-7D99` RGB targeting (`JRGB1`, `JARGB_V2_1`, `JARGB_V2_2`), and 1-click Administrator elevation helper for `PawnIO`.
