Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-017
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-016

1. **Goal**: No change — one fast, clean, quiet pure-Rust app replacing FanControl, MSI Center, and PC Pulse on PANDORA, packaged as a real Windows app with official installer, tray lifecycle, and GitHub releases.
2. **Wishes**:
   - Official Windows installer (`TotalControl-Setup-0.8.0.exe` → `C:\Program Files\Total Control`) + public GitHub repo (`StrokeDot/TotalControl`) and release.
   - Closing Total Control (`[X]`) should hide it to the Windows System Tray (so you explicitly quit from the tray / end it when you actually want it off), and it should auto-start with Windows minimized to tray (elevated, no UAC prompt).
   - Has **more UI changes** to request next once the installer and GitHub release are in place.
3. **Intent**:
   - Confirmed v0.7.5 + BIOS/security cleanup made PANDORA noticeably better ("IS better now for sure. Much very"), and wants Total Control installed cleanly as a permanent background utility before starting the next round of UI polish.
4. **Complaints**: No change.
5. **What changed since the last report**:
   - **Settled:** Created public GitHub repo `StrokeDot/TotalControl`, built & released **v0.8.0** with native System Tray (`[X]` hides to tray), elevated Windows auto-start, single-instance wake, and Inno Setup 6 official installer (`TotalControl-Setup-0.8.0.exe`).
   - **Next:** Owner runs `TotalControl-Setup-0.8.0.exe`, then shares their next round of UI changes.
