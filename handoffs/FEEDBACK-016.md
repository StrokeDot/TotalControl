Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-016
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-015

1. **Goal**: No change — one fast, clean, quiet pure-Rust app replacing FanControl, MSI Center, and PC Pulse on PANDORA, with a cool, stable, secure PC underneath.
2. **Wishes**:
   - Keep DDR5 RAM at full rated **`6000 MHz`** ("maximum power").
   - Understand what was using 25% GPU and causing remaining CPU spikes, and optimize **Total Control**'s idle GPU/CPU use.
   - Clean up the discovered background malware + Defender exclusions and investigate how it got onto the PC.
   - Prefers not opening/disassembling the store-assembled PC physically unless strictly necessary; focus on software/BIOS controls first.
3. **Intent**:
   - Wants full visibility into what runs on PANDORA, minimal idle resource usage, stable CPU temperatures, and a clean/protected system.
4. **Complaints**:
   - Reminded the AI that entering BIOS cuts off chat contact, so always give complete, self-contained BIOS instructions upfront.
5. **What changed since the last report**:
   - **Settled:** AIO hardware verified healthy via BIOS temps; BIOS tuned (`CPU Lite Load Mode 13`, `180W/220W`, `IA CEP Disabled`) + XMP **`6000 MHz`** enabled & verified (owner: "man the CPU is looking so stable"); active May 2025 proxy malware + hidden Defender exclusions (`C:\`, `svchost.exe`, `colorcpl.exe`, etc.) removed; **Total Control v0.7.5** built & installed with adaptive idle GPU/CPU repainting.
   - **Next:** Verify v0.7.5 idle GPU/CPU + Defender Quick Scan results, then continue Total Control testing (Phone Monitor, any final polish) before GitHub push/release.
