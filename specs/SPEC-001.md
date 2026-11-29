Written by: HENRY IV · Date: 2026-11-28
Updated by: HENRY IV · Date: 2026-11-29 · What changed: agreed status; adopt uploaded mockup colors & TC logo upfront; drop Storage widget; keep motherboard/RAM updates

# SPEC-001: Total Control — Unified PC Cooling, RGB, Monitoring, Phone Link & Safe Driver Checker
Date: 2026-11-28 · Written by: HENRY IV · Status: agreed

## What
A single, lightweight pure-Rust Windows desktop app (`eframe`/`egui`) that replaces **FanControl**, **MSI Center (Mystic Light + Live Update)**, and the **PC Pulse** Windows host on this PC:
1. **Automatic Smart Cooling:** Automatically detects CPU, Pump, Case (`NCT6687D` via signed `PawnIO`), and GPU (`RTX 4070 Ti SUPER` via NVAPI) fans and temperatures. Ramps fans up smoothly when temps rise and spins them back down when temps cool — using 1-click **Quiet / Balanced (default) / Performance** presets with smooth hysteresis, plus an optional Custom Curve view for overrides.
2. **RGB Lighting (Motherboard + RAM):** Controls MSI `MS-7D99` headers (`JRGB1`, `JARGB_V2_1`, `JARGB_V2_2`) over native USB HID and **G.Skill Trident Z5 DDR5** RAM RGB over Intel SMBus via signed `PawnIO`, applying saved lighting on boot/resume so `Mystic_Light_Service` and `LightKeeperService` can be retired cleanly.
3. **Live Monitoring + Phone Companion (PC Pulse compatible):** Shows real-time CPU/GPU/RAM/VRAM/temps/fans/network + history charts (no Storage widget), and runs the local LAN HTTP server on port `8574` using `%LOCALAPPDATA%\PCPulse\pairing-token.txt` so the existing **PC Pulse Android app** connects immediately with an upgraded live mobile dashboard.
4. **Safe Motherboard Driver & BIOS Checker:** On-demand check of installed motherboard drivers, RAM/chipset/LAN/Wi-Fi/audio drivers, and BIOS against official MSI `PRO B760M-A WIFI` releases. Before any driver install: creates a Windows Restore Point, backs up the current driver (`pnputil /export-driver`), verifies the download, and asks confirmation. For BIOS: alerts, downloads, and guides safe USB M-Flash (never flashes from Windows).
5. **Visual Design, Profiles, System Tray & In-App Updater:** Dark-neon dashboard using the exact color palette and geometric cyan/violet `TC` logo from the owner's uploaded mockup, built and polished *before* first live testing. Unified profiles (fans + RGB), minimize-to-tray, optional Start with Windows, conflict detection if `FanControl.Service` / `Mystic_Light_Service` are still running, and a built-in in-app updater.

## Why
MSI Center's background services caused PC instability and had to be mostly disabled (leaving only Mystic Light running for RAM RGB), FanControl requires too much manual curve setup just to get automatic temperature-based fan speeds, and PC Pulse is a separate monitor app. Combining all three into one fast, safe, clean Rust app removes bloat and conflicts.

## Done when
- [ ] **Milestone 1 (Core + Telemetry + Smart Auto Fans):** Reads real CPU/GPU/RAM/temps/RPMs via PawnIO + NVAPI/NVML; auto-ramps fans smoothly by temperature with 1-click Quiet/Balanced/Performance modes; warns if `FanControl.Service` is running; unit tests pass for curves, hysteresis, and safety clamping.
- [ ] **Milestone 2 (RGB Lighting + Profiles):** Controls `MS-7D99` motherboard headers over USB HID and G.Skill Trident Z5 DDR5 RAM over PawnIO SMBus; restores saved lighting on startup; unified Profiles switch cooling + RGB together; warns if `Mystic_Light_Service` / `LightKeeperService` is running.
- [ ] **Milestone 3 (Phone Monitor — PC Pulse merge):** Built-in LAN server on port `8574` works out of the box with the existing PC Pulse Android app (same token, backward-compatible `/api/stats` + richer mobile `dashboard.html` showing CPU temp, fan RPMs, lighting & profile status, QR pairing).
- [ ] **Milestone 4 (Safe Driver/BIOS Checker + In-App Updater + Visual Polish):** Accurately lists installed motherboard drivers & BIOS vs. official latest, performs Restore Point + driver backup before any user-approved update, includes in-app self-updater, and receives visual polish matching the owner's mockup.
- [ ] **Cutover (owner-approved):** Owner verifies each milestone, then we cleanly retire FanControl & Mystic Light services (recorded in `D:\Programs\AI RECORDS\PC\handoffs\`).

## Not doing
- No `WinRing0` or unsigned kernel drivers (`PawnIO` + native HID/NVAPI only).
- No flashing BIOS from Windows and no silent background driver installs.
- No cloud accounts, telemetry, or non-LAN exposure for Phone Monitor.
- No Storage card/monitoring widget (excluded by owner).
- No extra MSI Center modules (owner confirmed MSI Center is bloated and dropped checking extras).
- No live hardware writes during development before owner tests — verify thoroughly with unit tests and safe monitor-only defaults first.

## Answers to my questions
- Q: Existing code locations? → A: `https://github.com/StrokeDot/PCPulse` and `C:\Users\Alejandro\Documents\Craft Anything\fancontrol-library`.
- Q: Visual style? → A: Match the uploaded dark-neon mockup colors & geometric `TC` logo before the owner tests the app; drop Storage; keep motherboard/RAM driver & BIOS update awareness.
- Q: Phone companion? → A: Reuse the existing PC Pulse Android app directly (rename or keep as PC Pulse later).
- Q: Tech stack? → A: Pure Rust (`eframe`/`egui`), modular `core/` + `ui/`.
- Q: Fan behavior & coexistence? → A: Fans must adjust automatically with temperature (no tedious manual FanControl setup) and detect only the actual fans physically present in the PC; FanControl and MSI Mystic Light will be removed once Total Control is ready and verified.
- Q: Extra MSI Center features? → A: Dropped — stick cleanly to Cooling, Lighting (whatever is controllable), Live Monitoring + PC Pulse Phone, and Safe Motherboard Driver/BIOS Checker.
