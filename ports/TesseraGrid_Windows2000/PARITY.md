# Desktop parity

Reference: TesseraGrid 6.5.2, master at 30ee158, docs/features.md and docs/cli.md.

| Area | Native status |
| --- | --- |
| Eleven automata and boundaries | Implemented; full cross-engine fixtures pending. Wireworld state numbering now matches Rust. |
| Randomization | Repeatable native seed; not Rust RNG-compatible. |
| GUI editing | Brush sizes 1, 3 and 5; interpolated strokes. Region tools, pan and zoom pending. |
| Patterns | Five presets; full gallery, editor, library and guided exercises pending. |
| Visualization | Raster; isometric, aging and actual hex rendering pending. |
| History | Up to 100 complete native snapshots (about 25 MiB); continuous runs saved on pause, timeline pending. |
| Analysis | State entropy and bounds, basic live stats, CLI perturbation experiment and generation CSV; Exact-state Brent cycle detection; plots, sweeps, comparisons and replicates pending. |
| Export | CSV, TGC sessions; RLE, PNG and GIF pending. |
| Sessions | TGC2; TGC1 loads with Wireworld state migration. Rust .tessera and experiment interchange pending. |
| CLI | Native subset: mode, size, boundary, seed, density, elementary rule, steps, divergence, CSV, TGC save/load, worker count and cycle detection. Canonical CLI argument parity pending. |
| CPU | Optional two Win32 workers on grids of at least 16,384 cells; ant and elementary remain serial. Performance benchmarks and persistent workers pending. |
| Interface | Native controls and two palettes; full themes, persisted scaling and simplified workspace pending. |

## Qualification

Host: make test passes C89 all-mode determinism, known rule fixtures, session round trips, legacy Wireworld migration, multistate entropy, bounds, undo/redo, forked history and auxiliary-state tests. CLI emits generation-zero through generation-four damage-spreading metrics. The original Rust executable was not used in this test; this is not cross-engine proof.

Windows 2000: earlier Classic 0.2 was compiled and observed running. Version 0.3 built with VC6 on Windows 2000 via HB Guest Agent on 2026-12-08. Native engine tests passed, and the CLI reproduced the host generation 0-4 divergence CSV. GUI executable: 53,760 bytes; CLI: 57,344 bytes. Interactive GUI changes remain unqualified. No release claimed.

The native scientific engine remains separate from the HP620LX port.

Version 0.4: host and Windows 2000 VC6 tests passed on 2026-12-08. Fixed-point and period-two cycle fixtures passed. Single-worker and requested two-worker states, population and generation matched for all eleven modes and three boundary settings on a 137 x 131 grid, four generations each. Native tests assert two workers actually execute for all nine eligible modes. CLI generation 0-4 divergence CSV matched the host. GUI and CLI binaries are 55,808 and 57,344 bytes. New GUI controls still need interactive qualification; no speedup or complete desktop parity claimed. Initial GUI build failed because include sorting put commdlg.h before windows.h; corrected and rebuilt successfully. No release claimed.
