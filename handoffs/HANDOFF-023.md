Written by: HENRY IV · Date: 2026-11-30

# HANDOFF-023
Date: 2026-11-30 · Written by: HENRY IV · Previous: HANDOFF-022

## What I did (exact files)
- Built a complete **10-icon 3D brushed-silver & glowing violet-glass sidebar icon set** (`assets/icons/nav_*.png`, `64×64` transparent RGBA PNGs, `70.7 KB` total) matching the owner's uploaded sidebar reference (`media_1796005374536_2f9563a3.jpg`):
  - Extracted 6 clean icons directly from the owner's image (`nav_cooling`, `nav_lighting`, `nav_phone`, `nav_drivers`, `nav_profiles`, `nav_settings`) with border-flood-fill alpha matting & soft-glow color decontamination so there are zero dark boxes over active pills.
  - Generated 4 pixel-matched icons (`nav_dashboard`, `nav_performance`, `nav_motherboard`, `nav_ram`) via `image-generator` and verified all 10 on both dark sidebar and active violet pill backgrounds.
- Embedded all 10 PNGs in `UiTextures` (`src/ui/logo.rs`, `sidebar_icon()`) with decode unit test, and upgraded the left sidebar (`src/ui/mod.rs`) to render them crisply at `22×22` px (`20×20` px for indented Lighting children) with a luminous frosted-violet active pill.
- Completely redesigned the **Live Performance** chart and telemetry deck (`src/ui/charts.rs`, `src/ui/dashboard.rs`, `src/ui/views.rs`):
  - Upgraded from a squashed `76 px` chart with 4 muddy overlapping fills to a generous **`164 px` tall** smooth Catmull-Rom spline chart (`smooth_curve_points`) with vertical time-axis labels (`-60s .. Now`), refined contrast palette (`SERIES_CPU`, `SERIES_GPU`, `SERIES_RAM`, `SERIES_VRAM`), clean gradient fills without mud, live endpoint beacons, and an **interactive hover crosshair + floating glass tooltip**.
  - Replaced the 4 skinny neon-bordered boxes with a refined **`2×2` clickable glass metric deck** (`CPU` with `°C`, `GPU` with `°C · W`, `RAM` with `GB`, `VRAM` with `GB`) + mini usage rails — clicking any tile spotlights that metric on the chart (click again to view all 4).
  - Replaced the floating bottom neon pills with a clean integrated telemetry footer strip (`Network ↓/↑`, `GPU Power`, `VRM`, `Board`).
- Bumped version to `0.8.7` in `Cargo.toml` and `installer/TotalControl.iss`.
- Verified: `cargo test` **46 passed, 0 failed**, `cargo build --release` clean (`Embedded requireAdministrator manifest verified: True`), Inno Setup 6 compiled `dist/TotalControl-Setup-0.8.7.exe` (`5.52 MB`; kept `TotalControl-Setup-0.8.6.exe` as rollback, removed `0.8.5`).

## Current state
- **NOT PUSHED:** `d095bf7` (v0.8.1) .. `e62f728` (v0.8.7 studio 3D sidebar icons + Live Performance telemetry deck).
- Latest installer ready for owner test: `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.7.exe` (rollback: `TotalControl-Setup-0.8.6.exe`).
- Note: 2 harmless compiler warnings remain (`1.0_f32` literal in `src/ui/dashboard.rs:1074` and unused `BORDER_GLOW_PURPLE` in `src/ui/theme.rs:12`) — trivial cleanup on next edit.

## Decisions and why
- Used embedded `64×64` transparent RGBA PNGs (`70.7 KB` total) for the 10 sidebar icons instead of basic painter polygons because real frosted violet glass, brushed-metal bevels, and soft radial glows render cleanly at every DPI with zero runtime CPU cost.
- Used a `2×2` interactive metric grid + `164 px` tall chart on the Dashboard so `Live Performance` has room to breathe without vertical clipping, and clicking any card focuses a single metric cleanly.

## Open problems
- Owner has not yet visually inspected `v0.8.7` (studio 3D sidebar icons + redesigned Live Performance deck).
- Local commits `v0.8.1`..`v0.8.7` remain unpushed pending owner OK.

## Next steps (in order)
1. Owner installs `dist/TotalControl-Setup-0.8.7.exe` and reviews the new 3D sidebar icons and Live Performance chart deck.
2. Clean up the 2 tiny compiler warnings (`dashboard.rs:1074`, `theme.rs:12`) alongside any requested tweaks.
3. Once owner says OK, push `main` to GitHub (`StrokeDot/TotalControl`) and publish the matching GitHub Release (`TotalControl-Setup-<ver>.exe` + `TotalControl.exe`).
4. Test on wife's Acer laptop & Phone Monitor pairing (`port 8574`).

## Key files
- `assets/icons/nav_*.png` (10 studio 3D glassmorphic sidebar icons)
- `src/ui/charts.rs` (Catmull-Rom spline chart, hover crosshair & tooltip, `MetricSeries`)
- `src/ui/dashboard.rs` (`render_live_performance_card` 2×2 interactive deck)
- `src/ui/logo.rs`, `src/ui/mod.rs` (`UiTextures` sidebar icon embedding & frosted violet active pill)
- `dist/TotalControl-Setup-0.8.7.exe`
