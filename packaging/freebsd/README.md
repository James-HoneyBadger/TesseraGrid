# TesseraGrid on FreeBSD

Honey Badger Universe LLC — independent FreeBSD adaptation of TesseraGrid.

This checkout starts from the upstream source history. FreeBSD-specific changes and native validation are pending; no working FreeBSD binary or Ports submission is claimed.

## Native validation

On a FreeBSD development system, verify that Rust meets the minimum version in `tessera-grid-rs/Cargo.toml` (currently 1.95). Install the native compiler, pkgconf, graphics/window-system and desktop dependencies as required by the actual build diagnostics. From the repository root:

```sh
cd tessera-grid-rs
cargo build --locked --release
cargo test --locked
./target/release/tessera --help
```

Test GUI startup, rendering, clipboard, file dialogs, simulation and persistence on a native graphical session. Record FreeBSD release, architecture, compiler version and results. Develop a native package/Ports skeleton only after the build dependencies are confirmed. Keep platform changes isolated and preserve upstream licensing.
