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

## Detailed project structure

```text
TesseraGrid/              # repository name
├── tessera-grid-rs/       # crate: tessera-grid, binary: tessera
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs           # library root: engine + UI, used by tests/benches
│   │   ├── main.rs          # thin entry point: CLI dispatch + GUI launch
│   │   ├── cli/             # headless command line
│   │   │   ├── mod.rs       # shared setup and CLI tests
│   │   │   ├── args.rs      # clap argument definitions
│   │   │   └── run.rs       # headless run
│   │   ├── app/             # egui layer (no engine logic)
│   │   │   ├── mod.rs       # shared state, enums, constructor
│   │   │   ├── shell.rs     # eframe::App: frame loop, layout, exit
│   │   │   ├── actions.rs   # step, reset, randomize, undo
│   │   │   ├── input.rs     # keyboard shortcuts
│   │   │   ├── io.rs        # PNG/GIF/RLE/CSV/state file I/O
│   │   │   ├── selection.rs # copy, cut, paste, clear
│   │   │   ├── config.rs    # settings persistence
│   │   │   ├── menu_bar.rs  # File/Edit/Run/View/Help menus
│   │   │   ├── toolbar.rs   # quick-action toolbar
│   │   │   ├── statusbar.rs # status text and FPS counters
│   │   │   ├── timeline.rs  # generation scrubber bar
│   │   │   ├── theme.rs     # applies ThemeColors to egui
│   │   │   ├── canvas/      # flat and isometric rendering
│   │   │   │   ├── mod.rs   # view dispatch
│   │   │   │   ├── flat.rs  # 2-D grid, brush, selection
│   │   │   │   ├── iso.rs   # isometric 3-D view
│   │   │   │   ├── paint.rs # Bresenham brush strokes
│   │   │   │   └── viewport.rs # zoom-to-fit helpers
│   │   │   ├── sidebar/     # control cards
│   │   │   │   ├── mod.rs   # card styling and composition
│   │   │   │   ├── mode_info.rs
│   │   │   │   ├── automaton.rs
│   │   │   │   ├── view.rs
│   │   │   │   ├── statistics.rs
│   │   │   │   ├── export.rs
│   │   │   │   └── selection.rs
│   │   │   └── dialogs/     # floating dialogs
│   │   │       ├── mod.rs
│   │   │       ├── help.rs
│   │   │       ├── gallery.rs
│   │   │       ├── editor.rs   # pattern editor
│   │   │       ├── run_n.rs
│   │   │       ├── resize.rs
│   │   │       └── about.rs
│   │   ├── theme/           # color themes
│   │   │   ├── mod.rs       # Theme enum, names, accents
│   │   │   └── palettes.rs  # per-theme palettes
│   │   ├── sim.rs           # headless simulation controller
│   │   ├── rle.rs           # RLE parser/encoder
│   │   ├── patterns.rs      # built-in Conway patterns
│   │   ├── export.rs        # PNG and GIF rendering
│   │   ├── automata/        # 10 automata behind one trait, Mode enum + tests
│   │   └── core/            # grid, neighbour counting, boundary, undo, config
│   ├── deny.toml            # cargo-deny policy (advisories, licenses)
│   └── tests/
│       ├── engine.rs        # in-process engine tests
│       └── headless.rs      # end-to-end CLI tests
├── .github/workflows/       # CI, security audit and release pipelines
├── docs/
│   ├── announcing-tessera-grid.md  # 6.x release post
│   └── screenshots/         # images referenced by the docs
├── run-simulation.sh        # build + launch helper (forwards CLI flags)
├── rust-toolchain.toml      # pinned Rust channel/components
├── CHANGELOG.md
├── CONTRIBUTING.md
└── CODE_OF_CONDUCT.md
```
