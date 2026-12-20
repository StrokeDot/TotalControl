Written by: HENRY IV · Date: 2026-12-20
# FEEDBACK-050
Date: 2026-12-20 · Written by: HENRY IV · Previous: FEEDBACK-049

1. **Goal**: Closing Total Control should also close its separate Task Manager window automatically.
2. **Wishes**: "before you instlled add that if I closed total control the tastk manager also should close" (bundled into `0.12.6`).
3. **Intent**: Avoid leaving an orphaned Task Manager window open after quitting or ending Total Control.
4. **Complaints**: No change.
5. **What changed since the last report**: Added automatic Task Manager shutdown on both normal Quit and End task / crash (via `guard.rs`).
