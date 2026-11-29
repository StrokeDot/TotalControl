Written by: HENRY IV · Date: 2026-11-29

# Total Control

A fast, pure-Rust Windows desktop app that unifies **Fan & AIO Cooling Control**, **Motherboard & DDR5 RGB Lighting**, **Live Telemetry & Phone Monitor**, and **Safe Motherboard Driver & BIOS Auditing** in a single lightweight executable.

## Features
- **Smart & Steady Cooling Engine:** Live Super I/O (`NCT6687D`) and NVIDIA GPU (`NVML`) fan control via signed **PawnIO** (zero `WinRing0` / `EneIo64.sys`), with **Quiet / Balanced / Performance / Custom** auto curves, zero-revving **Steady Silent / Steady Balanced / Steady Cool** modes, AIO pump safe floor, and 95°C thermal guard.
- **Motherboard & DDR5 RAM RGB:** Direct USB HID control for MSI boards (`MS-7D99` `JRGB1` / `JARGB_V2_1` / `JARGB_V2_2`) and SMBus `ENE` RGB per-stick DDR5 control via PawnIO.
- **Phone Monitor (`PC Pulse` Compatible):** Drop-in HTTP telemetry server on port `8574` compatible with the [PC Pulse](https://github.com/StrokeDot/PCPulse) Android app.
- **Safe Drivers & BIOS Checker:** Compares installed Windows drivers & motherboard BIOS against official MSI, NVIDIA, and Microsoft Update catalogs with one-click driver rollback backups.
- **System Tray & Elevated Auto-Start:** Clicking `[X]` hides Total Control to the Windows System Tray at ~0% idle GPU/CPU while fan control and Phone Monitor keep running. Includes elevated Windows Logon auto-start (no UAC prompt) and a built-in GitHub Release in-app updater.

## Building from Source
```powershell
cargo test
cargo build --release
```

## Building the Official Windows Installer
Requires [Inno Setup 6](https://jrsoftware.org/isinfo.php):
```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" .\installer\TotalControl.iss
```
Output: `dist\TotalControl-Setup-<version>.exe`
