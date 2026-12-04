# Native GNU/Hurd testing

Use SSH to the existing guest, do not create another VM. Source already exists at /root/hb-dev/hurd-native. Use scripts/hurd-native-check.sh for explicit source synchronization and native compile/test/smoke after toolchain installation. Do not copy host target artifacts. Check guest architecture and toolchain before compiling. Use distro cargo directly on the guest; do not require rustup. Record native compiler target, binary format, exit statuses and actual output. Check disk headroom before builds. Test both Rust 1.85 on a supported host and native Hurd; clearly distinguish outcomes. Keep guest logs and repeatable commands, never fabricate success. Run offline locked builds with no third-party crates. Test filesystem, timing, threading and memory behavior as needed.

## Verification log

### Host (2026-12-03)

macOS aarch64 with rustup:

- `cargo +1.85.0 test --offline`: 23 library and 8 CLI tests passed, 0 failed.
- `cargo test --offline` (1.95.0): the same 31 tests passed.
- `cargo clippy --offline --all-targets -- -D warnings`: clean.
- CLI RLE round trip: canonical glider import gave `generation=0 population=5`; export produced `x = 3, y = 3, rule = B3/S23` followed by `bo$2bo$3o!`; re-import gave population 5. Malformed RLE and `--rle` combined with `--width` exited with status 2 and an explicit error.

### Native guest (2026-12-03)

`bash scripts/hurd-native-check.sh` over SSH to `root@127.0.0.1:2222`, copying
only `Cargo.toml`, `Cargo.lock` and `src`:

- `uname -a`: `GNU debian 0.9 GNU-Mach 1.8+git20250731-up-486/Hurd-0.9 i686-AT386 GNU`
- `dpkg --print-architecture`: `hurd-i386`
- `rustc -vV`: `rustc 1.85.0 (4d91de4e4 2025-02-17) (built from a source tarball)`, host `i686-unknown-hurd-gnu`, LLVM 19.1.7
- `cargo --version`: `cargo 1.85.0 (d73d2caf9 2024-12-31)`
- `cargo test --locked --offline`: 23 library and 8 CLI tests passed, 0 failed.
- `file target/debug/tesseragrid-hurd`: `ELF 32-bit LSB pie executable, Intel i386, version 1 (SYSV), dynamically linked, interpreter /lib/ld.so ... for GNU/Hurd 0.0.0`.
- `tesseragrid-hurd --steps 10`: `generation=10 population=5`
- `tesseragrid-hurd --seed 42 --width 16 --height 16 --steps 3 --boundary fixed`: `generation=3 population=45`
- RLE import/export: `generation=0 population=5`; the exported document was `x = 3, y = 3, rule = B3/S23` followed by `bo$2bo$3o!`.
- Free space was 765 MB before the build and after cleanup; the temporary guest workspace is removed on success and kept for inspection on failure.

Limitations: these results cover the headless core and CLI on i686 GNU/Hurd
only. GUI/X11, threading, sustained-run stability, the remaining automata and
non-x86 Hurd are untested. Host and guest results are reported separately.
