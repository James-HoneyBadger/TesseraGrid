# TesseraGrid Debian GNU/Hurd

An experimental native cellular automaton simulator from **Honey Badger Universe LLC**, adapted from [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid).

**Native graphical milestone accepted — December 4, 2026.**

Verified on Debian GNU/Hurd i686 with Rust 1.85 and X.Org 1.21.1.16. Independent Rust engine, no external Rust crates, optional lightweight X11 GUI. Not a Linux compatibility layer.

## Build and run

```sh
cd hurd-native
cargo test --locked --offline
cargo build --release --locked --offline --features x11 --bin tessera-x11
./target/release/tessera-x11
```

From a text console, use `startx "$PWD/target/release/tessera-x11" -- :0 -nolisten tcp`. The GUI requires the X11 runtime and a functioning X server.

See [native documentation](hurd-native/README.md) and [GUI validation](docs/hurd-engineering/04-x11-gui.md). The original scaffold scripts are retained for historical upstream feasibility investigation; they are not needed to build this independent native implementation.

## Status

31 engine/CLI tests passed natively in the previous milestone and on the host after GUI integration. Native GUI compiled, launched and exercised by the maintainer: animation, keyboard operation, mouse cell editing. Emulated mouse movement remains imperfect. No full TesseraGrid feature parity, stable release or Debian package is claimed.

MIT license. Contact: james@amiga-fan.net.
