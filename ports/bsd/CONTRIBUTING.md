# Contributing to Tessera Grid

Thanks for your interest in contributing! This guide covers setup, workflow, and standards for Tessera Grid (crate `tessera-grid`, binary `tessera`).

---

## Development Setup

### Prerequisites

- [Rust](https://rustup.rs/) **1.95 or newer** (pinned by
  [`rust-toolchain.toml`](rust-toolchain.toml); the GUI stack requires it)
- A C linker (`gcc` or `clang`)
- Linux GUI headers: `sudo apt-get install libxkbcommon-dev libwayland-dev
  libx11-dev libudev-dev libgl1-mesa-dev pkg-config build-essential`
- macOS: Xcode Command Line Tools
- A display server (X11 or Wayland) to run the GUI; the CLI runs headless

### Quick Start

```bash
git clone https://github.com/James-HoneyBadger/TesseraGrid.git
cd TesseraGrid
./run-simulation.sh
```

The script builds an optimised release binary before launching. Extra arguments
are forwarded to the binary, so the same script runs headless jobs:

```bash
./run-simulation.sh --steps 250 --png growth.png --stats
```

Or work directly in the crate:

```bash
cd tessera-grid-rs
cargo run --release
cargo build --release && ./target/release/tessera
```

### Clone and Build

```bash
git clone https://github.com/James-HoneyBadger/TesseraGrid.git
cd TesseraGrid/tessera-grid-rs
cargo build
```

Run in development mode:

```bash
cargo run
```

Run the headless CLI from the crate (everything after `--` goes to `tessera`):

```bash
cargo run -- --headless --steps 100 --stats
```

Build an optimised release binary:

```bash
cargo build --release
./target/release/tessera
```

---

## Workflow

1. **Fork** the repository and clone your fork.
2. **Create a branch** from `master`:

   ```bash
   git checkout -b feature/my-feature
   ```

3. **Make your changes** – keep commits focused and well-described.
4. **Run checks** before submitting:

   ```bash
   cargo fmt --all --check
   cargo clippy --all-targets -- -D warnings
   cargo test --all-targets
   cargo test --all-targets --release   # different overflow semantics
   cargo deny check                     # advisories, licenses, banned crates
   ```

5. **Open a pull request** against `master`.

---

### Security

- `cargo deny check` runs in CI on dependency changes and weekly. If an advisory
  cannot be fixed yet, add it to the `ignore` list in `tessera-grid-rs/deny.toml`
  **with a comment** explaining why it does not affect us.
- See [SECURITY.md](SECURITY.md) for how to report a vulnerability and what is
  in scope.

---

## Additional CI checks

From `tessera-grid-rs/`:

```bash
cargo +1.95 check --all-targets
cargo bench --no-fail-fast
cargo build --release --locked
cargo llvm-cov --all-targets --lcov --output-path lcov.info
```

Coverage requires cargo-llvm-cov and LLVM coverage tools; dependency auditing requires cargo-deny.

## Code Standards

### Formatting

- Run `cargo fmt` before committing.
- Use the default rustfmt style. No unformatted code is accepted.

### Linting

- CI fails on any warning: `cargo clippy --all-targets -- -D warnings`.
- Use `#[allow(...)]` only with a comment explaining why the lint is suppressed.

### Tests

- Automaton rules go in `src/automata/tests.rs`; engine behaviour in the
  `#[cfg(test)]` module of `src/sim.rs`; neighbour counting in `src/core/grid.rs`;
  parsing/serialisation next to the code
  (`rle.rs`, `core/undo.rs`, `core/config.rs`).
- `tests/engine.rs` drives the library in process; `tests/headless.rs` runs the
  real binary end to end.
- UI-state helpers that are easy to get wrong (pattern drafts, timeline
  history) belong in their own `#[cfg(test)]` modules.
- Scientific regressions must check active-state invariants across edits,
  restore, undo and resize. Test saved-state continuation for multiple subsequent
  generations, not just parsing or a successful first step.
- GUI and CLI damage experiments share `DamageExperiment`; metrics exports share
  `AnalysisMetadata`. Keep generation-zero samples, normalization, CSV schemas
  and scientific descriptions aligned. Entropy is not a chaos classifier.
- State schema 3 stores evolution settings independently of UI preferences.
  Validate external cells and auxiliary state before modifying the working grid.
- Run everything with `cargo test --all-targets`. Release-mode arithmetic is
  covered by `cargo test --all-targets --release` in CI.
- `cargo bench` prints a timing table for the neighbour-counting passes and a
  full simulation step. Run it before and after touching the hot loops in
  `core/grid.rs`, the automata or `Simulation::step`; the numbers in the review
  notes were produced by it.
- Coverage is measured in CI with `cargo llvm-cov --all-targets --lcov`; run the
  same command locally and inspect `lcov.info` if you add untested branches.

### Safety

- Avoid `unsafe` blocks. The codebase does not use any.

### Documentation

- Add doc comments (`///`) for public items and `//!` module summaries for new modules.
- Update `README.md`, `CHANGELOG.md`, and this file when behaviour changes.
- Keep shortcut text in sync: `SHORTCUTS` in `src/app/dialogs/help.rs`, the
  in-app help dialog, and the keyboard table in `docs/user-guide.md`. Write `{CMD}` for
  the command modifier (rendered as Ctrl, or Cmd on macOS) and bind it with
  `Modifiers::COMMAND`, never `modifiers.ctrl`.
- CLI flags live in `src/cli/args.rs`; `tessera --help` is generated, so keep the
  flag table in `docs/cli.md` aligned with it.
- Screenshots live in `docs/screenshots/` and are referenced from `docs/features.md`.

---

## Adding an Automaton Mode

1. Create `tessera-grid-rs/src/automata/<name>.rs` implementing the `Automaton` trait:

   ```rust
   use crate::core::{BoundaryMode, Grid};
   use super::Automaton;

   pub struct MyAutomaton {
       grid: Grid,
       boundary: BoundaryMode,
   }

   impl MyAutomaton {
       pub fn new(width: usize, height: usize) -> Self {
           Self { grid: Grid::new(width, height), boundary: BoundaryMode::Wrap }
       }
   }

   impl Automaton for MyAutomaton {
       fn name(&self) -> &'static str { "My Automaton" }
       fn step(&mut self) { /* implement rules via self.grid */ }
       fn reset(&mut self) { self.grid.clear(); }
       fn get_grid(&self) -> &Grid { &self.grid }
       fn get_grid_mut(&mut self) -> &mut Grid { &mut self.grid }
       fn load_pattern(&mut self, pattern: &str) {
           self.grid.clear();
           if pattern == "Empty" { return; }
           // otherwise fill a soup or a named pattern
       }
       fn available_patterns(&self) -> &'static [&'static str] {
           &["Random Soup", "Empty"]
       }
       fn boundary(&self) -> BoundaryMode { self.boundary }
       fn set_boundary(&mut self, mode: BoundaryMode) { self.boundary = mode; }

       // Optional metadata used by RLE export and the UI:
       fn rule_string(&self) -> String { "B3/S23".to_owned() }
       fn max_state(&self) -> u8 { 1 }
       fn supports_boundary(&self) -> bool { true }
   }
   ```

   Grid mutation from the UI always goes through `set_cells`, `edit_cells`, and
   `paint`. Override those only if the automaton keeps auxiliary state (see
   `Langton's Ant`); the default implementations are correct for plain grids.

   If `get_grid()` returns anything the simulation does not step from — a
   render-only marker, for example — also override `state_cells()` so undo and
   the timeline store canonical state, and `aux_state()`/`set_aux_state()` for
   state that lives outside the grid.

2. Add `mod <name>;` and `pub use <name>::MyAutomaton;` in `automata/mod.rs`.
3. Add a `Mode` variant plus its entry in `Mode::ALL`, `Mode::name()`,
   `Mode::description()` and `Mode::build()`. The `match` arms are exhaustive, so
   the compiler will point at anything you miss; `ALL_MODES`, `description()` and
   `make_automaton()` derive from the enum and need no edits.
4. Add a next-generation test in `src/automata/tests.rs` and make sure the
   generic "Empty + deterministic randomize" test still passes.
5. Update `README.md` and `CHANGELOG.md`.

---

## Adding a Color Theme

1. Add a variant to `Theme` in `tessera-grid-rs/src/theme/mod.rs`.
2. Handle it in `name()`, `from_name()` (add aliases if useful), `is_dark()` and
   `theme/palettes.rs::colors()`.
3. The palette needs window/panel/card/bar, stroke, faint, extreme, grid and
   success colours, plus a nine-entry cell palette where index 0 is the canvas
   background and 1–8 are the cell states.
4. Run the theme tests: they check unique names, name round-tripping,
   dark/light accent contrast, and that every palette stays readable.
5. Update the theme list in `docs/features.md` and, if the visual set changed,
   regenerate `docs/screenshots/themes.png`.

---

## Changing Configuration

`AppConfig` in `tessera-grid-rs/src/core/config.rs` is versioned and must keep
loading older files:

1. Add fields with `#[serde(default)]` (or a default function).
2. Normalise and clamp them in `sanitize()`.
3. Bump `CONFIG_VERSION` and add a migration test next to the existing ones.
4. Update the configuration section of `docs/user-guide.md`.

---

## Where UI Code Goes

The egui layer is split by responsibility so each file stays small:

| Change | File |
|--------|------|
| New sidebar card | `src/app/sidebar/<name>.rs` with a `ui_<name>_section` method, wired into the card list in `src/app/sidebar/mod.rs` |
| New dialog | `src/app/dialogs/<name>.rs` with a `ui_<name>` method, called from the frame loop in `src/app/shell.rs` |
| Keyboard shortcut | handle it in `src/app/input.rs` and add a row to `SHORTCUTS` in `src/app/dialogs/help.rs` |
| Timeline behaviour | `src/sim.rs` (history, scrubbing) plus `src/app/timeline.rs` (the bar) |
| Pattern draft operations | `PatternDraft` in `src/patterns.rs`; the dialog in `src/app/dialogs/editor.rs` |
| Flat/isometric drawing | `src/app/canvas/{flat,iso,paint,viewport}.rs`; `src/app/canvas/mod.rs` only dispatches |
| Menu or toolbar button | `src/app/menu_bar.rs` or `src/app/toolbar.rs` |
| Simulation action (step, reset, undo…) | `src/app/actions.rs`, delegating to `crate::sim` |
| File or clipboard I/O | `src/app/io.rs` and `src/app/selection.rs` |
| Persisted setting | `src/core/config.rs` plus `src/app/config.rs` |

Only behaviour belongs in these modules — the engine in `src/sim.rs` must stay
free of egui so the CLI keeps working headlessly.

## Project Layout

| Path | Purpose |
|------|---------|
| `tessera-grid-rs/src/lib.rs` | Library root: engine and UI, used by tests |
| `tessera-grid-rs/src/main.rs` | Thin entry point: CLI dispatch and GUI launch |
| `tessera-grid-rs/src/cli/` | CLI arguments and headless run |
| `tessera-grid-rs/src/app/` | egui shell, actions, input, I/O, canvas, sidebar, dialogs, timeline |
| `tessera-grid-rs/src/sim.rs` | Headless simulation controller (engine + undo + stats) |
| `tessera-grid-rs/src/rle.rs` | RLE import/export |
| `tessera-grid-rs/src/theme/` | Theme enum, accents and per-theme palettes |
| `tessera-grid-rs/src/automata/` | Automaton trait, implementations, rule tests |
| `tessera-grid-rs/src/core/` | Grid and neighbour counting, boundary modes, undo manager, config |
| `tessera-grid-rs/src/export.rs` | PNG and GIF rendering |
| `tessera-grid-rs/src/patterns.rs` | Built-in Conway pattern data |
| `tessera-grid-rs/tests/` | In-process engine tests and end-to-end CLI tests |
| `tessera-grid-rs/deny.toml` | cargo-deny policy for advisories, licenses and sources |
| `docs/screenshots/` | Screenshots embedded in the README and release post |

---

## Reporting Issues

Open a [GitHub issue](https://github.com/James-HoneyBadger/TesseraGrid/issues) with:

- A clear title and description
- Steps to reproduce (for bugs)
- Expected vs. actual behaviour
- Rust version (`rustc --version`) and OS
- Screenshots or GIFs if they help illustrate the problem

---

For general questions and ideas, use [GitHub Discussions](https://github.com/James-HoneyBadger/TesseraGrid/discussions). Report vulnerabilities privately according to [SECURITY.md](SECURITY.md).

## Pull Request Checklist

- [ ] Branch is up to date with `master`
- [ ] `cargo test --all-targets` passes
- [ ] `cargo test --all-targets --release` passes
- [ ] `cargo build --release --locked` passes
- [ ] Regression tests added where appropriate
- [ ] `cargo deny check` passes for dependency changes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo fmt --all --check` passes
- [ ] Documentation is updated where necessary
- [ ] CHANGELOG.md is updated for user-facing changes

---

## License

By contributing you agree that your contributions will be licensed under the [MIT License](LICENSE).

## Development reference

```bash
cd tessera-grid-rs
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release --locked
cargo deny check          # advisories, licenses, banned crates
cargo llvm-cov --all-targets --lcov --output-path lcov.info   # optional coverage
```

Measured performance baselines, memory budgets and the GUI/CLI engine-split
evaluation live in [docs/performance.md](docs/performance.md).

Unit tests live next to the code (`src/automata/tests.rs`, `src/sim.rs`,
`src/rle.rs`, `src/core/grid.rs`, `src/core/undo.rs`, `src/core/config.rs`,
`src/theme/mod.rs`, `src/app/selection.rs`, `src/app/io.rs`).
`tests/engine.rs` drives the library in process, and `tests/headless.rs` runs the
real binary end to end.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow.
