# TesseraGrid — Debian GNU/Hurd

**Honey Badger Universe LLC** · Native Rust cellular automata simulator for Debian GNU/Hurd (i386).

[![Release](https://img.shields.io/github/v/release/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd?include_prereleases&label=release)](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases) [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Download — v0.3.0 (experimental)

Released December 4, 2026. A native GNU/Hurd application adapted from [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid), not a Linux compatibility layer.

- [Download the hurd-i386 Debian package](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/download/v0.3.0/tesseragrid-hurd_0.3.0_hurd-i386.deb)
- [SHA-256 checksums](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/download/v0.3.0/SHA256SUMS)
- [Release notes](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/tag/v0.3.0)

## Installation

Download both files to the same directory. Verify the package before installing as root:

```sh
sha256sum -c SHA256SUMS
dpkg -i tesseragrid-hurd_0.3.0_hurd-i386.deb
```

Run `tessera-x11` inside an X11 session or `tesseragrid-hurd` for the command-line interface.

## Features

- Independent Rust engine with no external Rust crates
- Lightweight native X11 graphical interface with batched drawing
- Six selectable cellular automaton rules (U), three boundary modes (B), and five built-in patterns (G)
- Keyboard controls, animation, mouse cell editing, CLI and RLE support
- Resizable viewport, adjustable grid dimensions, editable RLE paths

## Build from source

Verified with Rust 1.85 and X.Org 1.21.1.16 on Debian GNU/Hurd i686.

```sh
cd hurd-native
cargo test --locked --offline
cargo build --release --locked --offline --features x11 --bin tessera-x11
./target/release/tessera-x11
```

From a text console, use `startx "$PWD/target/release/tessera-x11" -- :0 -nolisten tcp`. The GUI requires the X11 runtime and a functioning X server.

On GNU/Hurd, `packaging/hurd/build-deb.sh` builds the Debian package using native Cargo and Debian tools.

See the [native documentation](hurd-native/README.md) and [GUI validation notes](docs/hurd-engineering/04-x11-gui.md). Historical upstream feasibility scripts are not needed for this native implementation.

## Validation and limitations

All 31 native regression tests passed. Package installation and CLI smoke testing succeeded. The GUI was launched and visually accepted by the maintainer; animation, keyboard operation and mouse cell editing were exercised during development. QEMU pointer behavior remains imperfect, and individual new GUI controls have not been exhaustively tested. Full upstream feature parity is not claimed. This is an experimental release and is not an official Debian archive package.

## License and contact

MIT — see [LICENSE](LICENSE).

**Honey Badger Universe LLC** · james@amiga-fan.net
