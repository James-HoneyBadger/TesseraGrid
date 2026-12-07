# TesseraGrid for Debian GNU/Hurd

This port is part of the [TesseraGrid family](../README.md). New development belongs in the canonical repository. Historical releases are retained at their original locations.

A little port of [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid) to GNU/Hurd. I thought it would be fun to see how much of it I could get running there.

This version uses Rust and a simple X11 interface. It runs natively on Hurd, without a Linux compatibility layer.

## Download

Version 0.3.1 (December 6, 2026) reduces visible animation flicker by drawing through an offscreen X11 pixmap. The port remains experimental; animation smoothness depends on the display and emulation setup.

- [Debian package (hurd-i386)](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/download/v0.3.1/tesseragrid-hurd_0.3.1_hurd-i386.deb)
- [SHA-256 checksums](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/download/v0.3.1/SHA256SUMS)
- [Release notes](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd/releases/tag/v0.3.1)

Download the package and checksum file into the same directory. Check the download, then install as root:

```sh
sha256sum -c SHA256SUMS
dpkg -i tesseragrid-hurd_0.3.1_hurd-i386.deb
```

Run `tessera-x11` under X11, or `tesseragrid-hurd` from the command line.

The GUI has six rules (U), three boundary modes (B), five built-in patterns (G), animation and mouse editing. The CLI supports RLE files.

## Building

Tested with Rust 1.85 and X.Org 1.21.1.16 on Debian GNU/Hurd i686. No external Rust crates are needed.

```sh
cd hurd-native
cargo test --locked --offline --features x11
cargo build --release --locked --offline --features x11 --bin tessera-x11
./target/release/tessera-x11
```

From a text console, use `startx "$PWD/target/release/tessera-x11" -- :0 -nolisten tcp`. You'll need a working X server and the X11 runtime.

To build the Debian package on Hurd, use `packaging/hurd/build-deb.sh` from the repository. The [native README](hurd-native/README.md) has the controls and CLI options. [GUI test notes](docs/hurd-engineering/04-x11-gui.md) are also available. The older feasibility scripts aren't needed for this version.

## How it runs

All 31 native regression tests passed. The 0.3.1 package upgraded the previous installation successfully, the CLI ran as a regular user, and the graphical application was accepted by the maintainer in a native X11 session under XFCE on Hurd. Mouse input under QEMU has been sluggish in earlier testing; not every new control has been exhaustively tested. The tested XFCE installation uses a compatible subset of Debian Ports packages, without xfdesktop4.

There's still quite a bit missing compared with the original TesseraGrid. This isn't an official Debian package.

MIT license. See [LICENSE](LICENSE).

Honey Badger Universe LLC — james@amiga-fan.net

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
