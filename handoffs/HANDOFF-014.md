Written by: HENRY IV · Date: 2026-11-29

# HANDOFF-014
Date: 2026-11-29 · Written by: HENRY IV · Previous: HANDOFF-013

## What I did
- Confirmed live auto-cooling succeeded on PANDORA after the owner removed FanControl (`FanControl.Service` & scheduled task gone; recorded in `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md`):
  - `AIO Pump` jumped to `3,973 RPM` (100%), `Radiator Fans` to `1,898 RPM` (95%), `GPU Fan 1 / 2` quieted to `33%` (~1,200 RPM at 35°C), and **CPU dropped 23°C (`99°C → 76°C`)**.
- Built and installed **Total Control v0.7.3** (`8b6a9ee`) to eliminate "up and down" fan revving and polish 2 remaining layout details:
  - `src/core/engine.rs`:
    - Added rolling temperature smoothing (`temp_window`: 8 seconds for AIO Pump & Radiator Fans, 3 seconds for GPU) so brief 1-second Intel i7-14700KF boost spikes never rev radiator fans up and down, while preserving instant 100% emergency override at `92°C`.
    - Tuned `Balanced` and `Quiet` curves for 14th-gen Intel acoustics (`Balanced` Radiator Fans: `34%` @ 35°C → `62%` @ 70°C → `78%` @ 80°C → `100%` @ 90°C; `Balanced` AIO Pump: `72%` @ 40°C → `82%` @ 68°C → `92%` @ 82°C → `100%` @ 90°C), calmed hysteresis (`3.5°C up / 4.5°C down`, `3s up / 5s down`), and capped CPU/AIO slew rate to `4%/s up` / `3%/s down`.
    - Added unit test `brief_cpu_spike_does_not_rev_aio_fans_up_and_down` (32/32 tests passing).
  - `src/ui/dashboard.rs`:
    - Added clean left inner padding on the `MB & BIOS` top-strip column and centered vertical hairlines in the column gaps so the divider never touches the shield icon or `3 updates available`.
    - Reduced Cooling card wheel slightly (`56 → 50 px`) and added explicit horizontal spacing so 4-digit RPM (`3,973 RPM`) and `100%` never collide.
- Installed locally at `d:\Programs\TotalControl\TotalControl.exe` (**v0.7.3**, 7.80 MB; backed up v0.7.2 to `TotalControl-0.7.2-backup.exe`, kept `TotalControl-0.7.1-backup.exe`).

## Current state
- **NOT PUSHED:** `8b6a9ee` (v0.7.3) + earlier local commits on `main` (no remote configured yet).
- `cargo test`: **32 passed, 0 failed, 0 warnings**.
- `cargo build --release`: **0 warnings** (15.86 s).
- `TotalControl.exe` (v0.7.3) is installed locally and NOT running (ready for owner to Run as administrator).
- FanControl is removed (`D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md` written).
- Owner is looking for a functional USB drive to prepare MSI BIOS `A.D0 → A.H0` via safe M-Flash.

## Decisions and why
- Used 8-second rolling CPU temperature averaging + gentler slew rate (`≤4%/s`) on AIO Radiator Fans & Pump because AIO water has high thermal mass and should ignore 1-second silicon boost spikes, while keeping instant bypass above `92°C` for safety.

## Open problems
- Even at high AIO speeds, i7-14700KF idled around `76°C` on BIOS `A.D0` — owner plans to update BIOS to `A.H0` once they find a functional USB drive (and if idle still stays >70°C afterwards, physical AIO paste/contact check is recommended).
- `MSI_Center_Service` is still `Running / Automatic` (`Mystic_Light_Service` & `LightKeeperService` are `Stopped`) — leave untouched until owner explicitly asks.

## Next steps (in order)
1. Owner launches **Total Control v0.7.3** (`Run as administrator`) and verifies much calmer, smoother fan acoustics (no up-and-down revving) + fixed `MB & BIOS` & `RPM 100%` spacing.
2. When owner finds a USB drive: verify BitLocker status (`manage-bde -status C:`), prepare official MSI `7D99vAH` (`E7D99IMS.AH0`) onto the FAT32 USB drive with owner's OK, and record `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-048.md` after M-Flash succeeds.
3. Continue any remaining polish, build installer, and push to GitHub only when owner says OK.

## Key files
- `d:\Programs\TotalControl\src\core\engine.rs`
- `d:\Programs\TotalControl\src\ui\dashboard.rs`
- `d:\Programs\TotalControl\TotalControl.exe` (v0.7.3)
- `D:\Programs\AI RECORDS\PC\handoffs\HANDOFF-047.md`
