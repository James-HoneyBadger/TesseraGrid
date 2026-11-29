# Architecture

Tessera Grid is a single Rust crate (`tessera-grid`) that produces one binary
(`tessera`). The simulation engine has no GUI dependency; the `egui` shell and
the CLI are two front-ends over the same engine.

## Layout

| Path | Purpose |
|---|---|
| `src/lib.rs` | Library root; engine + UI, used by tests and benches |
| `src/main.rs` | Thin entry point: CLI dispatch and GUI launch |
| `src/sim.rs` | `Simulation`: automaton + generation + undo + timeline + stats |
| `src/core/` | `Grid`, neighbour counting, boundary modes, undo, config, analysis |
| `src/automata/` | The `Automaton` trait, `Mode` enum and eleven implementations |
| `src/rle.rs` | RLE import/export |
| `src/export.rs` | PNG/GIF rendering |
| `src/experiment.rs` | Versioned experiment definitions |
| `src/library.rs` | Persistent local pattern library |
| `src/guided.rs` | Guided educational exercises |
| `src/theme/` | Theme enum and per-theme palettes |
| `src/patterns.rs` | Built-in Conway pattern data and the pattern editor draft |
| `src/cli/` | clap arguments and headless execution |
| `src/app/` | egui shell, actions, input, I/O, canvas, sidebar, dialogs |
| `tests/` | In-process engine tests and end-to-end CLI tests |

## Engine/UI separation

`Simulation` (in `src/sim.rs`) is egui-free. The GUI mutates it through
`paint`, `edit_cells`, `set_cells`, `rebuild`, `resize`, `undo`/`redo` and the
stepping methods; the CLI drives the same API headlessly. This is why every
mode is scriptable and why the CLI and GUI share one set of metric definitions.

Derived data is kept consistent in one place: wholesale changes go through
`reset_derived_state`, undo/timeline snapshots store canonical state
(`state_cells` + `aux_state`, never render-only markers), and a monotonic
`revision` counter lets views reuse cached render buffers instead of copying the
grid every frame.

## Adding an automaton

The `Automaton` trait keeps mutable grid access limited to `set_cells`,
`edit_cells` and `paint`, so automata with auxiliary state (Langton's Ant,
Elementary 1D) stay in sync. See `CONTRIBUTING.md` for the full checklist.
