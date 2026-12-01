Written by: HENRY IV · Date: 2026-12-01

# HANDOFF-031
Date: 2026-12-01 · Written by: HENRY IV · Previous: HANDOFF-030

## What I did
- **Replaced the 4 top-banner hardware icons next to PANDORA using the owner's chosen PNGs from `assets/New Set of ICON/`:**
  - `assets/icons/hw_cpu_intel.png` (`144×144`, `40.4 KB`) ← `ChatGPT Image Dec 1, 2026, 05_58_26 PM-1.png` (blue-glowing Intel chip).
  - `assets/icons/hw_gpu_nvidia.png` (`192×128`, `34.0 KB`) ← `Neon Green RTX Graphics Card Icon.png` (neon green dual-fan NVIDIA RTX card).
  - `assets/icons/hw_ram_ddr5.png` (`192×128`, `37.1 KB`) ← `Futuristic DDR5 RAM Module Icon-3.png` (golden-glowing DDR5 stick).
  - `assets/icons/hw_mb_msi.png` (`144×144`, `38.8 KB`) ← `MSI_Motherboard_Red.png` (red MSI Dragon Shield + `msi` motherboard).
  - Tight-cropped alpha bounds and LANCZOS-downsampled to crisp 3× HiDPI transparent RGBA PNGs (`150 KB` total vs. `4.6 MB` raw sources). Left `assets/New Set of ICON/` untouched on disk and untracked in git.
- **Updated `src/ui/dashboard.rs`:**
  - Upgraded `paint_tex_icon()` to preserve exact texture aspect ratio centered inside its allocated rect (zero horizontal squashing on wide GPU/RAM icons).
  - Sized top-banner slots to `44×44` (CPU, Motherboard) and `56×40` (GPU, RAM) for crisp balance.
  - Updated RAM progress bar gradient to warm Gold (`#F59E0B` → `#FDE047`) to match the new golden DDR5 icon.
- **Bumped & packaged `v0.8.15`:** updated `Cargo.toml` + `installer/TotalControl.iss`, verified `cargo test` (`51 passed, 0 failed`), `cargo build --release` (`0 warnings`, `requireAdministrator: True`), Inno Setup 6 (`dist/TotalControl-Setup-0.8.15.exe`, `5.52 MB`), kept `dist/TotalControl-Setup-0.8.14.exe` as rollback (`target\` = `3.11 GB`).

## Current state
NOT PUSHED: `d095bf7`..`5cd325b` (`v0.8.1` through `v0.8.15`, local `main`; `origin/main` is still at `v0.8.0` / `992ddcd`).
- `v0.8.14` (`PID 16908`) is currently running cleanly (`0.37%` CPU while visible; hidden-tray CPU spin confirmed gone).
- `dist/TotalControl-Setup-0.8.15.exe` (`5.52 MB`) is ready for the owner to install and preview.
- Untracked owner assets (`assets/New Set of ICON/`, `Neon Total Control Dashboard.png`, `Total Control Logo.png`) remain untouched.

## Decisions and why
- **Downscaled to `144×144` / `192×128` instead of embedding `1–1.8 MB` originals:** keeps `TotalControl.exe` lean (~`+80 KB` net) while preserving razor-sharp 3× HiDPI detail at `44–56 px` UI sizes.
- **Aspect-ratio-preserving `paint_tex_icon`:** prevents the `2:1` RTX GPU and Golden DDR5 icons from squashing inside their horizontal banner boxes.

## Open problems
- Owner has not yet installed/visually checked `v0.8.15` top banner icons.
- Wife's Acer laptop test and Phone Monitor Android check are still pending.
- GitHub `main` push and Release publish wait for owner's explicit OK.

## Next steps
1. Owner quits running `v0.8.14` (`PID 16908`) from System Tray → `Quit Total Control`, installs `dist/TotalControl-Setup-0.8.15.exe`, and checks the top banner next to PANDORA.
2. Once owner gives explicit OK, push `main` to GitHub and publish GitHub Release `v0.8.15` (attaching both `TotalControl-Setup-0.8.15.exe` and standalone `TotalControl.exe`).
3. Test installer on wife's Acer laptop & Phone Monitor with PC Pulse Android app.

## Key files
- `assets/icons/hw_cpu_intel.png`, `hw_gpu_nvidia.png`, `hw_ram_ddr5.png`, `hw_mb_msi.png` — new 3× HiDPI transparent banner icons
- `src/ui/dashboard.rs` — aspect-preserving `paint_tex_icon`, balanced `44×44` / `56×40` slots, warm Gold RAM bar
- `dist/TotalControl-Setup-0.8.15.exe` — ready installer (`0.8.14` kept as rollback)
