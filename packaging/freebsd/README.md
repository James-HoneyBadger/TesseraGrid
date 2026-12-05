# FreeBSD native build and qualification

Honey Badger Universe LLC. Tested December 3, 2026 on FreeBSD 15.1-RELEASE-p8 aarch64, Rust/Cargo 1.98.1, XFCE/X11 and Mesa software rendering. Rust source, tests and Cargo.lock hashes match the upstream 6.5.1 package build and dedicated native development checkout. The package is an independent distribution of upstream v6.5.1, not an accepted official port.

Install Rust >= 1.95, pkgconf, X11/Xcursor/Xi/Xrandr, libxkbcommon, Wayland client libraries, GL/EGL and desktop-file-utils using FreeBSD packages. For graphical testing, use an existing X11 session with Mesa and an appropriate window manager.

```sh
cd tessera-grid-rs
cargo build --locked --release
cargo test --locked
cargo fmt --check
cargo clippy --locked
./target/release/tessera --help
```

Native qualification: build, tests, formatting and Clippy returned exit 0. Test groups: 186 + 27 + 21 = 234 passing, zero failures. GUI simulation, PNG/GIF export and state persistence were exercised. Package installation, `pkg check -s` and `pkg check -d` passed. Cargo.lock SHA256: 79bec961fbad2ece3da6656305ef0c53940b3bbdfdadc95b7e2fd9bd05786351.

Port recipe: `ports/science/tessera-grid`. The updated recipe pins the BSD 0.1.0 source commit and uses its verified archive checksum. Native package validation is still pending. Official Ports review, clean-room package QA, amd64 and other BSD targets remain outstanding. The archived initial scaffold is historical, not current guidance.

## Version numbering

BSD 0.1.0 is independent of upstream 6.5.1. The historical validation results above describe the upstream-based package; do not label that binary 0.1.0. A matching BSD package must be rebuilt from the BSD source and requalified.
