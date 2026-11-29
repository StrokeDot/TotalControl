Written by: HENRY IV · Date: 2026-11-29

# FEEDBACK-004
Date: 2026-11-29 · Written by: HENRY IV · Previous: FEEDBACK-003

1. **Goal**: Replace FanControl, MSI Center (Mystic Light + Live Update), and the PC Pulse Windows host with one clean, visually polished pure-Rust dark-neon app (**Total Control**) using the owner's uploaded logo everywhere (app icon, installer, and inside the UI).
2. **Wishes**:
   - Use the uploaded triangular neon logo (`assets/logo.png` / `assets/logo.ico`) for the program icon, future installer, and inside the app.
   - Animate **all 4 detected fans** (not just one fan graphic).
   - Show the owner's **2x32 GB DDR5 RAM sticks** in the 4-slot layout, individually clickable with an animation highlighting whichever stick is selected, allowing **"one stick, one color"** customization.
   - Improve the `PANDORA` PC logo, the Motherboard Lighting graphic, and overall layout cleanliness/alignment (keep Storage excluded; keep using the uploaded dark-neon dashboard image as reference).
3. **Intent**: Get the visual design, icons, and layout feeling orderly and intuitive first so the owner can easily understand every panel and refine features step by step before switching over hardware control.
4. **Complaints**:
   - In v0.1.0, missing Unicode icons rendered as empty squares (`□`), the layout felt disordered on open, only one fan was animated instead of four, the `PANDORA` and Motherboard graphics looked too plain, and RAM showed 4 identical non-clickable bars instead of the owner's selectable 2x32 GB sticks.
5. **What changed since the last report**:
   - Owner opened v0.1.0 live (elevated), confirmed all 4 real fans were detected, shared their final logo PNG, and gave specific visual direction for v0.2.0 (now built and installed locally for their inspection).
