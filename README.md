<p align="center"><img src="hb-classic-banner.svg" alt="Tessera Grid — Native cellular simulation; Honey Badger Universe" width="960"></p>

# Tessera Grid

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: 1.95+](https://img.shields.io/badge/Rust-1.95%2B-orange.svg)](https://www.rust-lang.org/)
[![CI](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/ci.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/ci.yml)
[![Release](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/release.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/release.yml)
[![Security audit](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/audit.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/audit.yml)

> A fast, native cellular-automaton simulator built with **Rust** and **egui**.

![Tessera Grid screenshot](docs/screenshot.png)

## Why Tessera Grid?

Tessera Grid combines native Rust performance and parallel simulation with an interactive egui workspace for exploring cellular automata. Rather than choosing between scripting-only tools and GUI-only simulators, you get both interfaces powered by the same simulation engine. Versioned experiment files and a headless CLI enable reproducible runs, automated experiments, and quantitative analysis. Explore visually, investigate systematically, and reproduce your results with the same software version.

## Quick Start

Requires Rust 1.95 or newer and platform build dependencies; see the [user guide](docs/user-guide.md#detailed-prerequisites).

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

## Key Features

- **Automata and simulation** — 11 classic and custom automata, all 256 elementary rules, custom B/S notation, configurable boundaries, and parallel stepping with Rayon.
- **Interactive exploration** — direct cell painting, region editing, searchable pattern gallery, pattern editor, isometric 3-D visualization, aging overlay, timeline scrubbing, and undo/redo.
- **Analysis and reproducibility** — guided exercises, seeded simulations, live statistics, entropy, cycle detection, damage spreading, rule sweeps, side-by-side comparisons, and tools for exploring universal computation.
- **Data and automation** — RLE import/export, PNG and animated GIF capture, CSV export, versioned session files, local pattern library, and a headless CLI sharing the simulation engine.
- **Accessible native interface** — nine color themes, adjustable interface scaling, simplified workspace, and support for Linux, macOS, and Windows.

See the [complete feature reference](docs/features.md) for detailed capabilities, behavior, and resource limits.

## Headless CLI

The binary is `tessera`; run `tessera --help` for the generated reference.
With no arguments the window opens; passing options runs headlessly.

From `tessera-grid-rs/`:

```bash
# Conway glider gun captured as a GIF
cargo run --release -- --pattern "Glider Gun" --steps 120 --gif gun.gif

# Machine-readable summary for scripts
cargo run --release -- --steps 100 --stats
```

See the [full CLI reference](docs/cli.md) for every flag and more examples.

## Documentation

- [Documentation index](docs/index.md) — all guides and references.
- [User guide](docs/user-guide.md) — controls, shortcuts, setup and file handling.
- [Educational guide](docs/educational-guide.md) — cellular automata and exercises.
- [CLI reference](docs/cli.md) — flags and examples.
- [Feature reference and screenshots](docs/features.md) — complete capabilities.
- [Experiments](docs/experiments.md) and [scientific methodology](docs/scientific-methodology.md) — reproducibility and analysis.
- [Performance](docs/performance.md) and [architecture](docs/architecture.md) — engineering details.
- [Packaging](docs/packaging.md) — distribution.
- [6.x announcement](docs/announcing-tessera-grid.md) — rename and release highlights.

## Roadmap

- [ ] GPU (`wgpu` compute) stepping backend
- [ ] Runtime plugin loading for custom automata
- [ ] RLE multistate authoring in the pattern editor
- [ ] MP4/WebM export

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

MIT — see [LICENSE](LICENSE).
