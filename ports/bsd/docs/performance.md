# Performance and Architecture

## Measured baselines

Recorded with `cargo bench` (release profile: `opt-level = 3`, `lto = true`,
`codegen-units = 1`). The bench harness is a dependency-free timing table in
[`tessera-grid-rs/benches/engine.rs`](../tessera-grid-rs/benches/engine.rs).

- **Hardware:** Apple M5 Max (arm64)
- **OS:** macOS 27.3
- **Toolchain:** rustc 1.95.0

| Workload | 250×250 | 1000×1000 |
|---|---|---|
| `neighbor_counts` (allocating) | 0.321 ms | 0.465 ms |
| `neighbor_counts_into` (reused) | 0.251 ms | 0.502 ms |
| `neighbor_stats_alive` (allocating) | 0.579 ms | 1.290 ms |
| `neighbor_stats_into` (reused) | 0.582 ms | 1.110 ms |
| Hexagonal Life step | 0.277 ms | 0.636 ms |
| Simulation step (timeline on) | 0.818 ms | 1.351 ms |
| Simulation step (timeline off) | 0.652 ms | 1.152 ms |

These are single-machine, single-build numbers — useful for spotting regressions
in the hot loops, not for comparing across machines. Re-run `cargo bench` before
and after touching [`core/grid.rs`](../tessera-grid-rs/src/core/grid.rs), the
automata or `Simulation::step`.

## Existing performance features

- Neighbour counting and per-cell updates use Rayon above
  `PARALLEL_CELL_THRESHOLD` (50,000 cells) with reusable scratch buffers, so a
  steady step allocates no grid-sized temporaries.
- The render cache hands buffers back and forth so an unchanged grid is never
  copied between frames; `revision` is bumped only on observable change.
- Timeline, undo, frame recording and cycle detection are all byte-capped
  (64 MiB / 512 entries, 128 MiB / 100 snapshots, 256 MiB frames, 32 MiB /
  250k entries respectively). The worst-case combined budget is therefore
  bounded.
- The isometric view re-sorts live cells only when the grid revision changes.

## Engine independence evaluation

The `Simulation` controller has no `egui` dependency, but the `tessera-grid`
crate currently compiles the GUI stack unconditionally, so a headless `tessera`
binary still links `eframe`/`egui`. Splitting this behind Cargo features
(e.g. `gui`, `cli`) is feasible and would shorten headless compile/link time,
but it also splits the test matrix and complicates the single-binary release
workflow. This is recorded as a future opportunity, not required for v6.5.0;
the current architecture already keeps engine and presentation separate at the
module level. A multi-crate split is not justified by measurable maintenance
benefit at this size.

## Remaining bottlenecks

- Frame recording clones the grid per recorded frame (bounded to 256 MiB).
- GIF/PNG export rasterises every cell × cell-size pixel in CPU; export is
  capped at 64 megapixels and is intentionally not optimised further.
- A GPU (`wgpu` compute) backend remains a roadmap item, not part of this
  release.
