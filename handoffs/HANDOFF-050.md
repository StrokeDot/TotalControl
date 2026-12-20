Written by: HENRY IV · Date: 2026-12-20
# HANDOFF-050
Date: 2026-12-20 · Written by: HENRY IV · Previous: HANDOFF-049

## What I did (exact files)
Added a dedicated **VRAM** tab to the Task Manager window in Total Control `0.12.5` (includes all uncommitted/uninstalled `0.12.3` + `0.12.4` changes):
- **`src/core/usage.rs`**:
  - Added PDH counter constants `GPU_VRAM_LOCAL` (`\GPU Process Memory(*)\Local Usage`) and `GPU_VRAM_SHARED` (`\GPU Process Memory(*)\Non Local Usage`).
  - Added `parse_pid_bytes` helper that sums bytes per PID, handles multiple adapters, and ignores `_Total`, malformed names, zero, negative, `NaN`, and `INFINITY`.
  - Added `gpu_vram` and `gpu_shared` fields to `Reading`, wired into `Counters` and `UsageReader::read()`, logged `vram=<bool>` once at startup, and updated the non-Windows stub.
  - Added unit test `pid_memory_counters_sum_per_process_and_ignore_invalid`.
- **`src/core/apps.rs`**:
  - Added `vram_bytes` and `gpu_shared_bytes` to `ProcInfo` and `AppGroup`.
  - Summed both per app group in `group_processes` (using `saturating_add`) and populated per process in `AppSampler::sample()`.
  - Added unit test `vram_and_shared_gpu_memory_add_up_per_app`.
- **`src/ui/perf_page.rs`**: Added read-only getter `PerfPage::latest_gpu(&self) -> Option<&Gpu>`.
- **`src/ui/look.rs`**: Added `glyph::VRAM` (`\u{E950}`, verified present in `SegoeIcons.ttf` as glyph 372).
- **`src/ui/apps_page.rs`**:
  - Added separate `VramSortBy`, `vram_sort`, `vram_expanded`, and `vram_show_all` state (so sorting/expanding on VRAM never disturbs Processes).
  - Added `format_vram`, `format_share`, `VramColumns` / `vram_columns`, `sort_vram_groups`.
  - Added `vram_summary` (GPU card name, Dedicated/Shared totals, fill bar turning amber at >=85% and red at >=95%), `vram_heading` (4 sortable columns: `VRAM`, `% of VRAM`, `Shared GPU`, `GPU`), `vram_rows` (unified list of only apps using GPU memory, sorted biggest VRAM first, expandable per-process list showing VRAM hogs first with **End** buttons, reusing **Close app** / **Force close** confirmation dialogs), and `vram_outside_programs` (`Where the VRAM goes` reconciling apps vs driver/Windows/display vs card total).
  - Added unit tests `vram_columns_fit_smallest_and_wide_window`, `vram_formatting_and_sorting`, and `vram_rows_draw_without_panicking`.
- **`src/ui/task_window.rs`**:
  - Added `Tab::Vram` alongside `Processes` and `Performance`, refreshing `self.apps` when either `Processes` or `Vram` is open.
  - Added `VRAM` menu item, top search bar, `vram_summary`, `vram_heading`, scrollable `vram()` body with footer help text, and extended `the_window_draws_at_its_smallest_size` to cover `Tab::Vram` (expanded and collapsed menu).
- **`Cargo.toml`, `Cargo.lock`, `installer/TotalControl.iss`**: Bumped version to `0.12.5`.

## Current state
- **NOT PUSHED**: `cb92d56` (0.12.3), `9536531` + `00001f1` (0.12.4), `3fa0cbf` (0.12.5 code) + this handoff commit.
- **NOT INSTALLED**: 3 `TotalControl.exe` processes were running (PIDs `1897696`, `293520`, `245812`), so the installer was not run and nothing was force-closed.
- Installer built: `dist/TotalControl-Setup-0.12.5.exe` (5,924,420 bytes, exit code 0).
- Rollback installers: `dist/TotalControl-Setup-0.12.4.exe` / `dist/TotalControl-Setup-0.12.3.exe`.
- `cargo test`: **111 passed, 0 failed, 5 ignored**.
- `cargo build --release`: succeeded with 0 warnings (41.29 s).
- `target/` size: 1.21 GB (below 5 GB limit; no cleanup needed).
- Lesson: none.

## Decisions and why
- Used Windows PDH `\GPU Process Memory(*)\Local Usage` (VRAM) and `\GPU Process Memory(*)\Non Local Usage` (Shared GPU) rather than `\Dedicated Usage` (which overcounted DWM/shared surfaces to ~79.7 GB on a 16 GB card during live probing) or `nvidia-smi` (no subprocesses, and NVML reports `[N/A]` per-process on Windows WDDM).
- Kept VRAM as a single unified list (no Apps vs Background split) so background VRAM hogs like `llama-server.exe` always sit right at the top.

## Security
- Read-only Windows PDH counters only; no new permissions, network calls, subprocesses, or personal data logged.
- Reuses existing protected-app / session-0 / `(pid, created)` safeguards when closing apps or ending processes.

## Open problems / Owner verification needed
1. Close Total Control (and Task Manager window), then run `dist/TotalControl-Setup-0.12.5.exe`. Write a PC handoff entry after installing.
2. Open the Task Manager window → **VRAM** tab and verify that apps like `llama-server` / Blender sit at the top with numbers matching the Performance GPU graph, and that **Close app** / **End** frees VRAM cleanly.
3. Also verify the `0.12.4` background-process close text, GameVault auto-unlock, and `0.12.3` small GPU memory graph.

## Key files
- `src/core/usage.rs`, `src/core/apps.rs`
- `src/ui/perf_page.rs`, `src/ui/look.rs`, `src/ui/apps_page.rs`, `src/ui/task_window.rs`
- `dist/TotalControl-Setup-0.12.5.exe` (rollback: `dist/TotalControl-Setup-0.12.4.exe` / `0.12.3`)
