Written by: HENRY II · Date: 2026-12-13

# HANDOFF-045
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-044

## What I did (version 0.12.1)
- **Animated Cool / Full speed switch** (`paint_speed_switch` and `cpu_speed_switch` in `src/ui/mod.rs`): the highlight glides in 0.34 s, stretches, turns from cyan to purple, glows and leaves speed lines. The text below and the pointer highlight fade. In Lite Mode it jumps, without animation.
- It redraws only while something moves, so it costs nothing at rest.

## Current state
- 0.12.0 is installed (PC HANDOFF-105). 0.12.1 is built, **NOT INSTALLED, NOT PUSHED**: `dist/TotalControl-Setup-0.12.1.exe`. Rollback: `dist/TotalControl-Setup-0.12.0.exe`.
- 97 tests pass; release build without warnings. Checked as pictures, frame by frame (`switch_picture` writes `glide.png`), not in motion.

## Next steps
1. Owner closes Total Control, then install. 2. Owner judges the movement and tries a game.
- Security: nothing new.
