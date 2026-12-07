<p align="center"><img src="hb-classic-banner.svg" alt="Tessera Grid — Native cellular simulation; Honey Badger Universe LLC" width="960"></p>

# Tessera Grid

*Honey Badger Universe LLC*

[![Desktop license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: 1.95+](https://img.shields.io/badge/Rust-1.95%2B-orange.svg)](https://www.rust-lang.org/)
[![CI](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/ci.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/ci.yml)
[![Release](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/release.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/release.yml)
[![Security audit](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/audit.yml/badge.svg)](https://github.com/James-HoneyBadger/TesseraGrid/actions/workflows/audit.yml)

> A fast, native cellular-automaton simulator built with **Rust** and **egui**.

## Tessera Grid in action

<p align="center"><img src="docs/screenshots/random-soup-demo.gif" alt="Animated recording of the Tessera Grid browser preview running a Random Soup simulation" width="640"></p>

*Automatically looping demonstration captured from the real WebAssembly engine — Random Soup, Conway’s Game of Life.*

The browser edition requires no download, installation or account. It supports Conway's Game of Life, Langton's Ant, Wireworld, built-in patterns and playback controls directly in your browser using the native Rust engine compiled to WebAssembly.

This is a **limited preview**, not the full desktop application. For all automata, editing, analysis, export and saved experiments, use the native application. [Browser preview source and documentation](https://github.com/James-HoneyBadger/TesseraGrid/tree/feature/browser-edition).

![Tessera Grid screenshot](docs/screenshot.png)

## Why Tessera Grid?

Tessera Grid combines native Rust performance and parallel simulation with an interactive egui workspace for exploring cellular automata. Rather than choosing between scripting-only tools and GUI-only simulators, you get both interfaces powered by the same simulation engine. Versioned experiment files and a headless CLI enable reproducible runs, automated experiments, and quantitative analysis. Explore visually, investigate systematically, and reproduce your results with the same software version.

## One project, several platforms

TesseraGrid is the canonical home for the desktop edition and its native ports.
Each port has its own build instructions, dependencies, version and license.
Installing the desktop application does not install or require any port.

| Edition | Source | License |
| --- | --- | --- |
| Desktop / browser | [tessera-grid-rs](tessera-grid-rs/) | MIT |
| FreeBSD | [ports/bsd](ports/bsd/) | MIT |
| Debian GNU/Hurd | [ports/debian-gnu-hurd](ports/debian-gnu-hurd/) | MIT |
| Pico/OS | [ports/pico-os](ports/pico-os/) | MIT |
| Gizmo/OS | [ports/gizmo-os](ports/gizmo-os/) | GPL-3.0 (see port license) |

See the [platform guide](ports/README.md) for build and qualification status,
migration history, and release policy. Historical releases remain available
from the original repositories. The root MIT license applies to the desktop
edition; it does not relicense the separately licensed ports.

## Quick Start

### Install from the Ubuntu App Center (Linux AMD64)

[![Get it from the Snap Store](https://snapcraft.io/static/images/badges/en/snap-store-black.svg)](https://snapcraft.io/tessera-grid)

```bash
sudo snap install tessera-grid
```

Launch the application separately:

```bash
tessera-grid
```

Version 6.5.1 is available on the stable channel. The strictly confined Snap
runs offline without telemetry or mandatory accounts, and supports both the
desktop interface and headless CLI. See the [Snap installation and packaging
guide](docs/snap-store.md) for details.

### Build from source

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

## Available in the Ubuntu App Center

<p align="center"><img src="docs/screenshots/ubuntu-app-center.png" alt="Tessera Grid 6.5.1 installed in the Ubuntu App Center, displaying its sandboxed permissions and MIT license" width="900"></p>

*Actual Ubuntu App Center screenshot, November 30, 2026 — Tessera Grid 6.5.1,
published to the stable Snap channel. Strictly confined, MIT-licensed and
offline-capable.*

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

**Priority 1 — visual scale and sharing**

- [ ] GPU (`wgpu` compute) stepping backend — optional acceleration with CPU fallback and verified simulation parity.
- [ ] MP4/WebM export — high-resolution, deterministic recording with documented codec and platform requirements.

**Priority 2 — extensibility and authoring**

- [ ] RLE multistate authoring in the pattern editor.
- [ ] Runtime plugin loading for custom automata — subject to a separate security and compatibility review.

These are priorities, not release commitments. Reproducibility, offline operation and correctness remain requirements.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

MIT — see [LICENSE](LICENSE).

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
