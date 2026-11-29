Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-002
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-001

1. **Goal**: One fast, pure-Rust Windows control center (`Total Control`) matching the dark-neon aesthetic and `TC` logo from the owner's uploaded mockup, replacing FanControl, MSI Center (Mystic Light + safe motherboard/BIOS updates), and PC Pulse host.
2. **Wishes**:
   - Use the exact `TC` logo and dark-neon color palette from the uploaded mockup before live testing.
   - Exclude Storage from the app, while keeping Motherboard / BIOS / RAM updates clearly remembered and accessible.
   - Perfect the program as much as possible via automated checks before live hardware testing because fan/RGB/driver control is delicate.
   - Confirmed wanting `FanControl` verified running right now while Total Control is still being perfected.
3. **Intent**: Avoid risking conflicts or premature hardware testing on delicate fan/RGB subsystems; want the app to already look and behave close to the final vision before trying it on the real PC.
4. **Complaints**: No change.
5. **What changed since the last report**:
   - **Changed:** Instead of deferring visual styling until later, owner asked to build the mockup's colors & `TC` logo upfront before testing.
   - **Dropped:** Storage monitoring card/widget excluded.
   - **Settled:** `SPEC-001.md` agreed; v0.1.0 built and verified headless (19 unit tests + read-only hardware diagnostics).
