# Native porting plan

Baseline: TesseraGrid v6.5.1, commit f1cd637fb54ff5f9149cf4229fafc7835bc86af2. Rust minimum 1.95; eframe 0.37 with glow, X11, Wayland, accessibility and persistence enabled. Other potential portability hotspots: rfd, arboard, rayon, native linker and graphics libraries.

## GNU/Hurd sequence
- Confirm native GNU kernel and architecture with uname; record Debian release and dpkg --print-architecture.
- Inspect available compiler versions using apt-cache policy rustc cargo; do not assume Linux rustup binaries work.
- Verify a native Rust hello-world build and execution before attempting TesseraGrid.
- If upstream dependencies fail, investigate feature gating and a GUI-free CLI. Current main.rs and lib.rs compile GUI components even in headless mode.
- Audit target_os cfgs, threads, filesystem, time, entropy, linker and libc dependencies.
- Investigate X11/OpenGL only after engine and CLI are proven; Debian packaging comes after reproducible native build.

## Evidence gates
1. Native toolchain and target triple recorded.
2. Locked upstream compilation and tests pass, or exact failure and dependency recorded.
3. Seeded CLI smoke run produces nonempty PNG and RLE.
4. Compare deterministic outputs with a known-good upstream run; test edge rules and exports.
5. GUI launches and file dialogs, clipboard, rendering and shutdown tested.
6. Native packaging instructions and clean install/uninstall validated.

No gate is currently certified. Keep compatibility changes small, feature-gated and reviewable. Record upstream commit, OS release, architecture, compiler version, exact commands and failures. Never substitute Linux emulation for native support.
