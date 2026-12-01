Written by: HENRY IV · Date: 2026-12-01

# SPEC-002: Unified Frosted-Glass Visual Language, Live Consumption Panel & Direct Custom Fan Sliders
Date: 2026-12-01 · Written by: HENRY IV · Status: agreed

## What
1. **Live Performance Consumption Panel (replacing the 2×2 stat tiles):**
   - Replace the 2×2 tiles beside the Live Performance spline chart with a sleek, recessed dark-glass **System Consumption** card modeled after the owner's reference image:
     - **CPU row:** icon + `CPU`, live `%`, model + core/thread readout (`Intel Core i7-14700KF · 20C / 28T`), and smoothly interpolated progress bar.
     - **RAM row:** icon + `RAM`, live `GB` readout (`26.2 / 64.0 GB`), and smoothly interpolated progress bar.
     - **GPU + VRAM row:** icon + `GPU`, live `%`, model + VRAM readout (`RTX 4070 Ti SUPER · 5.1 / 16.0 GB`), smoothly interpolated GPU load bar, and a slim smoothly interpolated **VRAM** sub-bar nested cleanly beneath it (both clickable to focus/solo CPU, RAM, GPU, or VRAM on the chart!).
   - Smooth 60 FPS exponential smoothing (`smooth_perf_bars` in `TotalControlApp`, disabled in Low-GPU Lite Mode) so bars glide fluidly as values update instead of jumping abruptly.
2. **Direct Dashboard Custom Fan Sliders:**
   - When **Custom** mode is selected in the Dashboard `Cooling (Fans)` dropdown, all 4 fan duty bars (`AIO Pump`, `Radiator Fans`, `GPU Fan 1`, `GPU Fan 2`) become interactive draggable sliders right inside the Dashboard fan cards (with a subtle drag highlight & tooltip, AIO Pump safely floored at `65%–100%`, Radiator/GPU fans `0%–100%`).
   - Dragging a fan bar updates that channel's manual override immediately and wakes `tc-hw-worker` so hardware responds right away.
   - Switching to any automatic/steady preset (`Quiet`, `Steady Silent`, `Steady Balanced`, `Steady Cool`, `Balanced`, `Performance`) clears per-channel manual overrides so automatic cooling takes over seamlessly. Advanced curves remain under `Curves >`.
3. **Unified Frosted-Glass Look Anchored on the Left Sidebar:**
   - Replace all mismatched flat vector header icons across Dashboard cards (`Cooling (Fans)`, `Motherboard Lighting`, `RAM Lighting`, `Phone Monitor`, `Live Performance`) and Phone Monitor feature rows with the exact **3D frosted silver-violet icon textures** (`nav_*.png`) from the left sidebar.
   - Restyle `status_pill` (`Auto Cooling Active`, `4 Fans · Auto In Control`, etc.) from muddy solid-tinted ovals to sleek frosted dark-navy glass pills with a glowing status dot, crisp neutral text, and subtle top sheen matching the sidebar's active pill.
   - Unify **Motherboard Lighting** and **RAM Lighting** headers to identical control order, frosted-violet `neon_toggle` switches (with top glass sheen and smooth dark off-state), and matching frosted action buttons (`Headers >` / `Full >`).
   - Restyle the **Phone Monitoring** card (`phone_frame`, `paint_phone_bezel_glow`, feature rows, and `Open on Phone` button) to match the left sidebar's frosted violet-silver glass aesthetic instead of harsh rainbow/cyan clutter.
4. **Top Hardware Banner Icon Sizing:**
   - Inside the locked 3-band `BannerBandLayout`, refine CPU to a sleeker **`34×34`** and GPU to a bolder **`68×40`** (with `col` weights adjusted slightly so subtitles never wrap and all headless alignment tests continue passing).

## Why
The owner loves the frosted-violet 3D icon look of the left sidebar, wants the rest of the app (top status pill, card headers, lighting switches, Phone Monitor, and Live Performance) to share that same unified craft, wants `Custom` cooling to be directly draggable on the Dashboard, and wants smooth live consumption bars with VRAM cleanly paired with GPU.

## Done when
- [ ] Live Performance shows the sleek 3-section System Consumption card (`CPU`, `RAM`, `GPU + VRAM`) with smoothly animated bars and click-to-focus chart interaction.
- [ ] Selecting `Custom` cooling mode turns all 4 Dashboard fan bars into live draggable sliders (AIO Pump clamped `>=65%`); switching back to any preset returns fans to automatic mode.
- [ ] All Dashboard card headers & Phone Monitor rows use the 3D frosted sidebar icons; `status_pill`, `neon_toggle`, Motherboard/RAM switches, and Phone Monitor match the left sidebar's frosted glass aesthetic.
- [ ] Top banner Intel icon is `34×34` and NVIDIA GPU icon is `68×40` with locked alignment passing all automated layout tests.
- [ ] `cargo test` passes with new tests covering Custom slider clamping & smooth bar interpolation; `cargo build --release` compiles with 0 warnings; `TotalControl-Setup-0.8.17.exe` builds cleanly.

## Not doing
- No changes to hardware driver logic (`PawnIO`, `NCT6687D`, `NVML`, Sleep/Wake, or `vendor/eframe`).
- No removal of `Curves >` or any existing Cooling/Lighting sub-pages.

## Answers to my questions
- Q1 (Live Performance VRAM layout): Option A — compact 3-row (`CPU`, `RAM`, `GPU`) with VRAM GB readout + slim smooth VRAM bar nested right beneath GPU, both clickable to focus chart.
- Q2 (`Custom` mode fan sliders): Yes — make all 4 Dashboard fan bars draggable when `Custom` is selected (AIO Pump floored at 65%), returning to auto control on other presets.
- Q3 (Unified frosted-glass look + top-banner sizes): Yes — use left sidebar's 3D icons & frosted-glass chrome everywhere, unify Motherboard/RAM switches, and size Intel `34×34` + NVIDIA `68×40` inside locked bands.
