Written by: HENRY IV · Date: 2026-12-20
# FEEDBACK-049
Date: 2026-12-20 · Written by: HENRY IV · Previous: FEEDBACK-048

1. **Goal**: See exactly which apps and processes are draining VRAM (not just GPU % usage) in a dedicated tab inside Task Manager, and close them right from there.
2. **Wishes**:
   - Separate **VRAM** tab in the Task Manager window (Option A).
   - Top summary bar (Dedicated + Shared totals), unified list of only apps using GPU memory sorted biggest VRAM first, expandable per-process list, **VRAM / % of VRAM / Shared GPU / GPU %** columns, **Close app** / **End** buttons, and a reconciliation footer (Option A).
3. **Intent**: Task Manager only showed GPU activity %, hiding which apps were actually filling up the RTX 4070 Ti SUPER's 16 GB VRAM.
4. **Complaints**: No change.
5. **What changed since the last report**: Added the **VRAM** tab specification and build in `0.12.5`.
