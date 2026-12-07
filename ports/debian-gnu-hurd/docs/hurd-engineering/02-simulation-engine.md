# Independent Rust simulation engine

Use hurd-native as the active implementation. Keep Rust 1.85 compatibility, minimal dependencies, safe arithmetic and bounded allocations. Verify existing Conway glider, B/S rules, wrap/fixed/reflect boundaries and four baseline tests; expand regression tests for oscillators, still lifes, edge cases, determinism, invalid inputs and large grids. Add practical CLI options for rule, dimensions, steps, seed and boundary modes. Implement compatible RLE import/export with strict bounds and malformed-input tests. Add other automata incrementally, comparing behavior against original TesseraGrid fixtures where practical. Preserve reproducibility and documented differences. Avoid Linux-specific assumptions and avoid adding GUI dependencies to the core.

## Status (2026-12-03)

Implemented in `hurd-native` (Rust 1.85, no external crates):

- Core: bounded 2048×2048 grids, B/S rule parsing plus `life`, `highlife`, `seeds` and `daynight` aliases, wrap/fixed/reflect boundaries, deterministic SplitMix64 seeded fill and a saturating generation counter.
- CLI: `--steps`, `--width`, `--height`, `--rule`, `--boundary`, `--seed`, `--density`, `--rle`, `--export`, `--print`, plus the legacy positional step count.
- RLE: strict two-state parser/exporter compatible with the inherited exporter for cropped patterns (70-column body, `x = 0, y = 0` for empty grids). Multi-state tokens are rejected; `:T…` suffixes are ignored because local limits are enforced instead.
- Tests: 23 library and 8 CLI tests cover the original glider, blinker and block cases plus oscillators (toad), still lifes (block, beehive, loaf), wrap/fixed/reflect differences, seam wrapping, empty and 1×1 grids, determinism, density extremes, invalid rules/boundaries/arguments, maximum-grid allocation, RLE fixtures, round trips and malformed documents.

Remaining from this directive: further automata (for example Langton's Ant and Wireworld) and comparison against inherited fixtures. The core remains GUI-free.
