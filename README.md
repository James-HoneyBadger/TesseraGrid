# TesseraGrid BSD

A Honey Badger Universe LLC experimental native port of [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid), a Rust cellular automaton simulator.

**Status: initial porting scaffold; no native build or package has been verified.** FreeBSD is the first target; NetBSD, OpenBSD and DragonFly BSD are future targets.

## Getting started

On the target OS, install Git and a native Rust/Cargo toolchain (upstream requires Rust 1.95 or newer). See [porting notes](docs/PORTING.md) before installing dependencies. Run:

```sh
sh scripts/probe.sh
sh scripts/fetch-upstream.sh
sh scripts/build.sh
sh scripts/smoke.sh
````

The scripts use a pinned upstream release, do not install system packages, and do not require root. Build may download Cargo dependencies. The current upstream headless CLI still compiles GUI dependencies; it is not a GUI-free build.

## Scope

FreeBSD native build and tests first, then additional BSD targets and native ports/package research. Keep portable changes upstream where practical; do not duplicate the canonical source tree.

License: MIT. Contact: james@amiga-fan.net. Initial scaffold AI-assisted; compatibility claims require recorded native test evidence.
