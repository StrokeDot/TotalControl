Written by: HENRY IV · Date: 2026-12-01

# FEEDBACK-032
Date: 2026-12-01 · Written by: HENRY IV · Previous: FEEDBACK-031

1. **Goal**: One fast, visually clean pure-Rust Windows app replacing FanControl, MSI Center, and PC Pulse host — then move on to the next features/tasks without getting stuck on alignment regressions.
2. **Wishes**:
   - Fix top banner alignment: keep CPU/GPU/RAM/Motherboard labels cleanly next to their icons, make GPU bigger, RAM smaller, CPU smaller, and align all bottom metrics & bars evenly inside the banner.
   - Asked if a skill can be installed so the AI stops making UI alignment mistakes.
   - Wants to move on to the next thing once this is clean.
3. **Intent**: Avoid back-and-forth visual alignment fixes so development momentum stays fast.
4. **Complaints**:
   - `v0.8.15` misaligned the bottom of the RAM column (pushed the gold bar onto the outer border) and had uneven vertical baselines across columns.
5. **What changed since the last report**:
   - Fixed alignment permanently in `v0.8.16` using locked shared Y-bands (`BannerBandLayout`), single-line truncated subtitles, requested icon sizes (bigger GPU, smaller CPU & RAM), and 2 automated layout tests in `cargo test`.
   - Checked Marketplace (no egui/layout skill available) and explained how locked-band geometry + headless `egui` layout tests + `/learn` prevent regressions going forward.
