Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-018
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-017

## What I did (exact files)
- **Fixed v0.8.0 Elevation & System Tray Bugs + Universal Hardware Auto-Detect & Top-Bar Logo Upgrades (v0.8.1 `d095bf7` + v0.8.2 local commit — NOT PUSHED yet):**
  - `build.rs`: embedded UAC `<requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>` manifest in release builds (dev/test stays UAC-free). Verified present in `target/release/TotalControl.exe`.
  - `installer/TotalControl.iss`: bumped to `0.8.2` and added `runascurrentuser` on post-install launch so Finish launches Total Control already elevated.
  - `src/core/tray.rs`:
    - Fixed the Win32 System Tray freeze/deadlock where `tray_wnd_proc` held a non-reentrant `std::sync::Mutex` across `TrackPopupMenu` / `SetForegroundWindow` / `dispatch_tray_command`! Now clones `Arc<TrayShared>` and drops the lock immediately before any Win32 call; uses `AtomicU8`/`AtomicBool` lock-free fields.
    - Added `find_our_main_window` (`EnumWindows` + `GetWindowThreadProcessId == current_pid`) so left-click / double-click / **Open Total Control** restores & focuses the exact hidden window reliably.
    - Added `allow_exit_flag: Arc<AtomicBool>` + direct `PostMessageW(main_hwnd, WM_CLOSE)` + `PostMessageW(hwnd, WM_NULL)` after `TrackPopupMenu` so **Quit Total Control** cleanly exits even while hidden in the tray, and clicking outside the menu always dismisses it.
    - Added `--relaunch` mutex wait retry (`60 × 50ms`) so "Relaunch as Administrator" never races with `SingleInstanceGuard`.
  - `src/core/hardware/mod.rs` & `src/core/hardware/win_sys.rs`:
    - Auto-detects **Desktop Tower vs Laptop** from SMBIOS Type 3 (`parse_smbios_chassis`, with SODIMM fallback).
    - Auto-detects **CPU Vendor** (`Intel`, `AMD`, `Other`), **GPU Vendor** (`NVIDIA`, `AMD`, `Intel`, `Other`, including Windows Display Adapter registry fallback for non-NVIDIA laptops), **RAM Form Factor** (SMBIOS Type 17 offset `0x0E`: `0x0D` = Laptop `SO-DIMM` vs Desktop `DIMM`), and **System Manufacturer/Model** (`MSI`, `Acer`, `ASUS`, `Gigabyte`, `Lenovo`, `Dell`, `HP`, `ASRock`).
    - Replaced hardcoded `"MS-7D99 · i7-14700KF"` subtitle & `"MS-7D99 · PawnIO"` sidebar footer with dynamic `short_hardware_subtitle()` and `short_board_label()`.
    - Added unit tests (`detects_laptop_chassis_sodimm_and_acer_vendor_cleanly`, `cooling_mode_atomic_roundtrip_covers_all_modes`).
  - `src/core/driver_checker.rs` & `src/ui/views.rs`:
    - Made `extract_msi_board_code` return `Option<String>` so non-MSI boards/laptops (like Acer) never falsely probe MSI `7D99`.
    - Added `scan_installed_drivers_for_identity` + `check_generic_oem_bios_catalog` (probes Microsoft Update Catalog for Acer/OEM UEFI System Firmware capsules + links dynamically to **Acer Support Page** / **MSI Support Page** / etc., with laptop AC-power BIOS guidance).
  - `src/ui/icons.rs` & `src/ui/dashboard.rs`:
    - Upgraded top-bar hardware art: taller, more vertical **High Tower** (`46×66 px`, tempered glass, 3 stacked RGB fans, PSU shroud, vertical neon bar, feet), sleek **Open Laptop** (`56×52 px`), bigger vendor-aware **CPU chip** (`26×26 px`, Intel/AMD), real **NVIDIA/AMD/Intel Graphics Card** silhouette (`38×26 px` with green NVIDIA top bar, dual fans, I/O bracket & gold PCIe pins), and real **RAM Stick** silhouette (`38×26 px` RGB Desktop DIMM vs notched Laptop SO-DIMM).

## Current state
**NOT PUSHED:** `d095bf7` (v0.8.1 elevation fix) + v0.8.2 commit + this handoff commit (awaiting owner test & OK before pushing `main` and publishing `v0.8.2` release).
- **Tests:** `cargo test` **41 passed, 0 failed** (`0.15s`).
- **Build:** `cargo build --release` clean; `Embedded requireAdministrator manifest verified: True`; Inno Setup 6 compiled `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.2.exe`.
- **PC Handoff:** `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-055.md` written for `C:\Program Files\Total Control` + `\TotalControlAutoStart`.

## Decisions and why
- **Lock-free `TrayShared` inside Win32 `WndProc`:** Prevents `TrackPopupMenu` modal message loop re-entrancy from deadlocking `std::sync::Mutex`.
- **SMBIOS Type 3 + Type 17 `0x0E` + Registry Display Adapter detection:** Pure Win32, zero subprocesses, works identically on PANDORA desktop and the owner's wife's Acer laptop.

## Open problems
- Owner to run `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.2.exe` and confirm:
  1. System Tray reopen (left-click / right-click → Open) and **Quit Total Control** both work cleanly.
  2. Launches straight as Administrator (and auto-start on boot has zero UAC).
  3. New top-bar High Tower, CPU, NVIDIA GPU card, and RAM stick logos look great.
- Owner mentioned they have more UI changes to request after confirming these first!

## Next steps (in order)
1. Owner installs & tests `dist\TotalControl-Setup-0.8.2.exe` on PANDORA (and optionally on wife's Acer laptop!).
2. Once owner gives OK, push `main` and publish GitHub Release `v0.8.2` (or include their next round of UI changes first).
3. Tackle the owner's next UI polish requests.

## Key files
- `d:\Programs\TotalControl\src\core\tray.rs` — deadlock-free Win32 System Tray.
- `d:\Programs\TotalControl\src\ui\icons.rs` — High Tower, Laptop, CPU, GPU card, DIMM/SO-DIMM vector logos.
- `d:\Programs\TotalControl\src\core\hardware\mod.rs` & `win_sys.rs` — universal Desktop/Laptop & vendor auto-detection.
- `d:\Programs\TotalControl\src\core\driver_checker.rs` — MSI + Acer/OEM BIOS & driver checker.
- `d:\Programs\TotalControl\dist\TotalControl-Setup-0.8.2.exe` — ready-to-run official installer.
