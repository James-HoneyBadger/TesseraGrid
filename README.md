# TesseraGrid BSD

**Honey Badger Universe LLC — native cellular automata on FreeBSD.**

TesseraGrid 6.5.1 brings the full Rust/egui simulation engine and graphical workspace to FreeBSD, without Linux compatibility emulation. The first independently distributed package targets FreeBSD 15.1 ARM64. It is not yet an official FreeBSD Ports package.

![Native simulation on FreeBSD XFCE](docs/screenshots/freebsd/simulation.png)

![Native isometric visualization on FreeBSD XFCE](docs/screenshots/freebsd/iso3d.png)

## Install

Download the ARM64 `.pkg` and `SHA256SUMS` from the [BSD releases](https://github.com/James-HoneyBadger/TesseraGrid_BSD/releases). Verify the checksum with `sha256` and compare it to the published value. On the qualified platform, install with:

```sh
sudo pkg add ./tessera-grid-6.5.1-freebsd15-aarch64.pkg
```

Resolve required dependencies through the normal FreeBSD package repository if necessary. Launch `tessera` from an existing X11 desktop. The test environment used XFCE and Mesa software rendering.

## Verified on native FreeBSD

- FreeBSD 15.1-RELEASE-p8, aarch64, Rust 1.98.1.
- Native release build, 234 passing tests, formatting and Clippy successful.
- GUI startup, simulation, PNG/GIF export and saved simulation state exercised.
- Native package installed; installed file integrity and dependency checks passed.
- The application crate matches the upstream v6.5.1 source; the package was built from that upstream tag and tested separately from the dedicated development checkout.

See [qualification and build instructions](packaging/freebsd/README.md). AMD64 and other BSD variants are not yet qualified. The port recipe is provided for further review; no official Ports acceptance is claimed.

Upstream: [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid). MIT license. Contact: james@amiga-fan.net.

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
