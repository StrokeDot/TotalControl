Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-006
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-005

1. **Goal**: No change (fast, pure-Rust Windows app replacing FanControl, MSI Center/Mystic Light, and PC Pulse with a flagship dark-neon UI closely matching `Neon Total Control Dashboard.png`).
2. **Wishes**:
   - Keep comparing side-by-side against `Neon Total Control Dashboard.png` and keep refining the visual polish and layout until it feels truly close to the reference design.
3. **Intent**: Wants the dashboard to look clean, balanced, and studio-quality before moving on to full hardware takeover and removing FanControl / MSI Center.
4. **Complaints**:
   - v0.3.0 was "getting here but still a little far" compared to `Neon Total Control Dashboard.png` (shown via side-by-side screenshot: `CPU 12%` pushed `GPU`/`RAM`/`VRAM` tiles off-screen, Cooling fans were stair-stepped, RAM title clipped into `Sync`, glow circles bled outside preview boxes, sidebar aurora looked jagged, and the Hero banner was scrolled off the top).
5. **What changed since the last report**:
   - Positive hardware milestone confirmed in owner's screenshot: `Live Hardware RGB · 2 SMBus stick(s) linked` connected live to both installed `2x32 GB DDR5-4800` sticks over PawnIO SMBus.
   - All 6 visual/layout issues from the v0.3.0 screenshot were addressed in v0.4.0.
