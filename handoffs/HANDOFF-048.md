Written by: HENRY II · Date: 2026-12-13

# HANDOFF-048
Date: 2026-12-13 · Written by: HENRY II · Previous: HANDOFF-047

## What I did (version 0.12.3)
- **Small GPU 0 graph follows the memory** (`src/ui/perf_page.rs`, `list` and `gpu_memory_pct`): it only drew activity, so it looked empty while the card's memory was full. Now the purple area is dedicated GPU memory, on the same scale as the big graph; activity is a lighter line over it (`look::GPU_BUSY`). The text beside it also shows the GB used.
- If the card's memory size is unknown, only the activity is drawn.

## Current state
- NOT PUSHED. 0.12.3 is built, **NOT INSTALLED** (the app was open): `dist/TotalControl-Setup-0.12.3.exe`. Rollback: `dist/TotalControl-Setup-0.12.2.exe`.
- 99 tests pass, one new for the memory share. Not seen on screen yet.

## Decisions and why
- Shared GPU memory is not in the small graph: it has another scale (47.8 GB) and would make it unreadable at that size.

## Next steps
1. Owner closes Total Control, then install. Write a PC handoff entry after installing.
2. Owner checks it: load an AI model and compare the small graph with "Dedicated GPU memory".
- Security: drawing only; no new input, network or rights.
