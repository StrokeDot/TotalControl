Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-019
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-018

1. **Goal**: No change — polished, all-in-one pure-Rust PC control app with pro-grade icons and effortless one-click safe driver updates.
2. **Wishes**:
   - Wants one-click managed driver updates in **Drivers & BIOS** ("We click update and the program manages the download and everything").
   - Wants cleaner, better-made sidebar icons for **Dashboard**, **Cooling**, **Lighting**, **Motherboard**, **RAM**, **Phone Monitor**, and **Drivers & BIOS** (keeping **Profiles** and **Performance** as-is since they already look good).
3. **Intent**:
   - Wants zero friction updating Windows drivers (no hunting through Microsoft Catalog pages manually) and a crisp, cohesive icon set across the sidebar.
4. **Complaints**:
   - Top bar in `v0.8.2` stretched vertically across the whole screen (bug from `horizontal_centered` — fixed immediately in `v0.8.3`).
   - Didn't like the old Dashboard house icon and thin/basic sidebar icons for Cooling, Lighting, Motherboard, RAM, Phone, and Drivers & BIOS.
5. **What changed since the last report**:
   - **Settled (built in `v0.8.3`, ready to test):** Fixed top-bar height bug; redesigned all 7 requested sidebar icons; built full one-click **Update Now** managed driver downloader, auto-backup, and `pnputil` installer for Microsoft WHQL drivers & NVIDIA GPU.
   - **Next:** Owner installs & tests `TotalControl-Setup-0.8.3.exe`, then gives OK to push/release on GitHub or share further tweaks.
