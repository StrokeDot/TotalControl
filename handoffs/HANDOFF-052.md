Written by: HENRY IV · Date: 2026-12-20
# HANDOFF-052
Date: 2026-12-20 · Written by: HENRY IV · Previous: HANDOFF-051

## What I did (exact files)
Cleaned up approved old installers, untracked screenshots/artwork, and stale driver files on `D:` and `C:` (**91,411,873 bytes / 87.18 MB freed**):
- **`D:\Programs\TotalControl\dist\`** (69,866,494 bytes / 66.63 MB): deleted 12 old installers (`TotalControl-Setup-0.8.23.exe`, `0.8.24`, `0.9.0`, `0.9.1`, `0.10.0`, `0.11.0`, `0.11.1`, `0.12.0`, `0.12.1`, `0.12.2`, `0.12.4`, `0.12.5`). Kept `0.12.6` and `0.12.3` (rollback).
- **`D:\Programs\TotalControl\` root** (2,810,287 bytes / 2.68 MB): deleted 13 untracked test screenshots (`ask.png`, `cpu.png`, `disk.png`, `gpu.png`, `gpu-small.png`, `gpu-large.png`, `inside.png`, `memory.png`, `net.png`, `pieces.png`, `processes.png`, `run.png`, `switch.png`).
- **`D:\Programs\TotalControl\` root** (4,102,073 bytes / 3.91 MB): deleted 3 untracked design PNGs (`MSI Motherboard Icon Collection.png`, `Neon Total Control Dashboard.png`, `Total Control Logo.png`).
- **`D:\Programs\TotalControl\assets\New Set of ICON\`** (10,610,153 bytes / 10.12 MB): deleted folder (9 raw icon source PNGs; processed icons remain in `assets\icons\` and git).
- **`C:\Users\Alejandro\AppData\Local\TotalControl\driver-downloads\20261220-083636\`** (2,187,231 bytes / 2.09 MB): deleted leftover Realtek NIC `.cab` and extracted files.
- **`C:\Users\Alejandro\AppData\Local\TotalControl\driver-backups\20261130-045829\`** (1,835,635 bytes / 1.75 MB): deleted superseded Realtek NIC backup. Kept `20261130-045807` (Intel Bluetooth) and `20261220-083635` (latest Realtek NIC).

Kept untouched:
- `C:\Program Files\Total Control\` (`TotalControl.exe` 0.12.6, `unins000.exe`, `unins000.dat`)
- `C:\Users\Alejandro\AppData\Local\TotalControl\config.json`
- `C:\Users\Alejandro\AppData\Roaming\TotalControl\logs\totalcontrol.log`
- `D:\Programs\TotalControl\target\` (1.36 GB, below 5 GB limit)
- All git-tracked files (`AGENTS.md` was already modified before this session; left untouched)

## Current state
- **NOT PUSHED**: `cb92d56` (0.12.3), `9536531` + `00001f1` (0.12.4), `3fa0cbf` + `5b821f1` (0.12.5), `5115754` + `92848f7` (0.12.6) + this handoff commit.
- **Installed**: Total Control `0.12.6` is installed in `C:\Program Files\Total Control\` (2026-12-20 09:30) and running. `icacls` verified clean on `TotalControl.exe` (SYSTEM/Admins F, Users RX).
- Rollback installer: `dist/TotalControl-Setup-0.12.3.exe`.
- Git status clean except pre-existing `M AGENTS.md` and this handoff/feedback.
- No code changes made; no rebuild or test run needed.
- Lesson: none.

## Decisions and why
- Kept `0.12.6` + `0.12.3` installers for rollback, `target/` for fast rebuilds, and the newest driver backup per device (`20261130-045807` Intel Bluetooth, `20261220-083635` Realtek NIC) per owner confirmation.

## Security
- Verified `C:\Program Files\Total Control\TotalControl.exe` permissions (`icacls`) — only SYSTEM and Administrators have full control; Users have read/execute only.
- No executable or config files were moved or modified.

## Open problems
- Owner verification from HANDOFF-051 still applies (`0.12.6` Task Manager close on quit / End task, tray hide behavior, VRAM tab `0.12.5`, close dialog + GameVault auto-unlock `0.12.4`, small GPU graph `0.12.3`).
- `M AGENTS.md` was already modified locally before this session (not committed here).

## Next steps (in order)
1. Owner finishes verifying Total Control `0.12.6` (items in HANDOFF-051).
2. Push commits only after owner explicitly says OK.

## Key files
- `dist/TotalControl-Setup-0.12.6.exe` (rollback: `dist/TotalControl-Setup-0.12.3.exe`)
- `C:\Program Files\Total Control\TotalControl.exe`
- `C:\Users\Alejandro\AppData\Local\TotalControl\config.json`
