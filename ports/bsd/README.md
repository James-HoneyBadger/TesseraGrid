# TesseraGrid BSD

This port is part of the [TesseraGrid family](../README.md). New development belongs in the canonical repository. Historical releases are retained at their original locations.

**Honey Badger Universe LLC — native cellular automata on FreeBSD.**

TesseraGrid BSD 0.1.0, based on upstream TesseraGrid 6.5.1, brings the full Rust/egui simulation engine and graphical workspace to FreeBSD, without Linux compatibility emulation. The first independently distributed package targets FreeBSD 15.1 ARM64. It is not yet an official FreeBSD Ports package.

![Native simulation on FreeBSD XFCE](docs/screenshots/freebsd/simulation.png)

![Native isometric visualization on FreeBSD XFCE](docs/screenshots/freebsd/iso3d.png)

## Build from source

The 0.1.1 repository release updates packaging and qualification records. The verified FreeBSD 15.1 AMD64 application package retains its 0.1.0 version and is available from the v0.1.0 release. GUI and fresh ARM64 qualification remain pending.

The BSD port uses independent version numbers. Version 0.1.0 is the source baseline; a matching native package requires a fresh build and qualification. The earlier ARM64 binary retains its original 6.5.1 identity and is historical, not a 0.1.0 binary.

```sh
cd tessera-grid-rs
cargo build --locked --release
./target/release/tessera --version
```

See [native build instructions](packaging/freebsd/README.md) for dependencies.

## Historical qualification (upstream-based build)

- FreeBSD 15.1-RELEASE-p8, aarch64, Rust 1.98.1.
- Native release build, 234 passing tests, formatting and Clippy successful.
- GUI startup, simulation, PNG/GIF export and saved simulation state exercised.
- Native package installed; installed file integrity and dependency checks passed.
- The earlier package was built from upstream v6.5.1. These results do not constitute fresh qualification of the 0.1.0 build.

See [qualification and build instructions](packaging/freebsd/README.md). AMD64 and other BSD variants are not yet qualified. The port recipe is provided for further review; no official Ports acceptance is claimed.

Inherited Linux, macOS and Windows packaging files and upstream documentation are reference material, not BSD release targets.

Upstream: [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid). MIT license. Contact: james@amiga-fan.net.

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
