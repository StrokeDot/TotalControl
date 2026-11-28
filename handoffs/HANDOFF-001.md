Written by: HENRY IV · Date: 2026-11-28

# HANDOFF-001
Date: 2026-11-28 · Written by: HENRY IV · Previous: none (first handoff)

## What I did (exact files)
- Investigated the owner's PC hardware, running services, and reference codebases:
  - Hardware verified: MSI `PRO B760M-A WIFI (MS-7D99)` rev 2.0 (BIOS `A.D0`), `i7-14700KF`, MSI `RTX 4070 Ti SUPER`, Super I/O `NCT6687D`, Motherboard RGB HID `USB\VID_1462&PID_7D99` (`JRGB1`, `JARGB_V2_1`, `JARGB_V2_2`), RAM RGB `G.Skill Trident Z5 DDR5` (`ENE` SMBus over Intel B760 `7A23`).
  - Live services verified: `FanControl.Service`, `Mystic_Light_Service`, `LightKeeperService` (`LEDKeeper2`) are running; `MSI_Center_Service`, `MSI_Case_Service`, `MSI_Companion_Service` are disabled.
  - Signed `PawnIO` (`C:\Program Files\PawnIO\PawnIOLib.dll`) is already installed.
  - Inspected `C:\Users\Alejandro\Documents\Craft Anything\fancontrol-library\app` (pure-Rust clean-room fan curve engine `engine.rs` + `MECHANICS.md`) and `https://github.com/StrokeDot/PCPulse` (cloned read-only into scratch; Android app is a WebView pointing at `http://<LAN-IP>:8574/?token=<32-hex>` + `/api/stats` using `%LOCALAPPDATA%\PCPulse\pairing-token.txt`).
- Created project baseline in `d:\Programs\TotalControl`:
  - `AGENTS.md` (synced with `D:\Programs\AI RECORDS\RULES.md` 2026-11-28)
  - `.gitignore`
  - `specs/SPEC-001.md` (status: `draft`, awaiting owner sign-off)
  - `handoffs/HANDOFF-001.md` and `handoffs/FEEDBACK-001.md`
- Initialized local git repository (`git init`) and committed baseline (commit hash recorded in git log).

## Current state
NOT PUSHED: local baseline commit only (no GitHub remote yet; owner OK'd creating repo when needed, push waits for owner's OK after testing).
- No application code written yet — waiting for owner sign-off on `specs/SPEC-001.md` before coding Milestone 1.

## Decisions and why
- **Pure Rust (`eframe`/`egui`)** with strict `core/` vs `ui/` separation: Rust 1.100.0 is installed (`.NET SDK` is not), `fancontrol-library` is already in Rust, and keeping `core/` isolated lets us polish or swap the UI later.
- **Zero-setup Smart Auto Cooling as default:** Owner's main pain with FanControl is that configuring automatic temp-driven fan curves is too manual. Default to automatic detection + 1-click Quiet/Balanced/Performance modes with hysteresis, keeping custom curves as optional overrides.
- **Drop-in PC Pulse Android compatibility:** Serve port `8574` with the existing `%LOCALAPPDATA%\PCPulse\pairing-token.txt` so the existing Android app works immediately without re-pairing.
- **Safe hardware access only:** Use already-installed signed `PawnIO` + native USB HID + NVAPI/NVML (no `WinRing0`, no `EneIo64.sys`). Do not stop existing FanControl / Mystic Light services until Total Control is verified and owner approves.

## Open problems
- Owner put extra MSI Center features (Q3) on hold until they open MSI Center to check if they need anything else.
- MSI's web support API (`msi.com/api/v1/product/support/panel`) returned HTTP 403 to bare PowerShell `Invoke-RestMethod`; in Milestone 4 we will inspect browser headers / MSI's official CDN metadata or fallback cleanly.

## Next steps (in order)
1. Get owner confirmation on `specs/SPEC-001.md` (flip status `draft` → `agreed`).
2. Start **Milestone 1**: scaffold Cargo workspace (`core/` + `ui/`), port `fancontrol-library`'s curve & hysteresis engine with unit tests, add real hardware readers (`PawnIO` + `NVAPI`/`NVML` + Windows CPU/RAM/network counters), implement zero-setup Smart Auto Cooling + service conflict warning, and build locally for owner to test.
3. Follow with Milestones 2 (MB + RAM RGB), 3 (PC Pulse server & upgraded phone dashboard), and 4 (Safe MSI Driver/BIOS Checker + In-App Updater + visual polish).

## Key files
- `specs/SPEC-001.md` — one-page project specification
- `AGENTS.md` — synced rules and hardware/architecture notes
- `handoffs/FEEDBACK-001.md` — owner's goals, wishes, intent, complaints
