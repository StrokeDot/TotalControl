Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-018
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-017

1. **Goal**: Expand Total Control beyond PANDORA so it also runs cleanly on other machines (starting with owner's wife's **Acer** laptop), auto-recognizing Desktop vs Laptop, Intel/AMD CPU, NVIDIA/AMD/Intel GPU, Desktop DIMM vs Laptop SO-DIMM RAM, and checking Acer/manufacturer BIOS.
2. **Wishes**:
   - Top bar hardware logos: make PANDORA's tower **better-made, bigger, and more vertical** (high tower); make the **CPU** logo bigger and sharper; make the **GPU** look like an actual **NVIDIA graphics card**; make **RAM** look like an actual **RAM stick** (desktop DIMM vs laptop SO-DIMM).
   - Auto-detect a **laptop** (show a laptop icon instead of a tower) and check **Acer** laptop BIOS cleanly.
   - Wants these changes done first before moving on to the next round of UI tweaks.
3. **Intent**:
   - Plans to install Total Control on his wife's Acer laptop too, and wants the top status bar to look unmistakable, premium, and hardware-accurate on every PC.
4. **Complaints**:
   - `v0.8.0` did not launch/relaunch as Administrator (fixed in `v0.8.1` with embedded `requireAdministrator` manifest, `runascurrentuser`, and `--relaunch` mutex wait).
   - In `v0.8.0` / `v0.8.1`, closing Total Control sent it to the System Tray, where clicking/right-clicking did nothing — couldn't reopen or close it from the tray (root cause: `Mutex` deadlock inside Win32 `WndProc` during `TrackPopupMenu`; fixed in `v0.8.2`).
5. **What changed since the last report**:
   - **Settled (built & ready to test in `v0.8.2`):** Deadlock-free System Tray reopen/right-click/Quit, UAC elevation manifest, Desktop Tower vs Laptop auto-detection, Intel/AMD/NVIDIA/DIMM/SO-DIMM logos, and Acer/multi-vendor BIOS support.
   - **Next:** Owner tests `TotalControl-Setup-0.8.2.exe`, then shares next UI requests & decides when to push `v0.8.2` to GitHub.
