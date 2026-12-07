# Native porting plan

Baseline: TesseraGrid v6.5.1, commit f1cd637fb54ff5f9149cf4229fafc7835bc86af2. Rust minimum 1.95; eframe 0.37 with glow, X11, Wayland, accessibility and persistence enabled. Other potential portability hotspots: rfd, arboard, rayon, native linker and graphics libraries.

## BSD sequence
- FreeBSD: first native build target; inspect package versions using pkg search and pkg info. Check Rust, compiler, pkg-config, X11/Wayland, Mesa/OpenGL and file dialog dependencies before installing anything.
- NetBSD: investigate pkgsrc and native toolchain.
- OpenBSD: investigate ports and native toolchain.
- DragonFly BSD: investigate DPorts and native toolchain.
- Treat GhostBSD and MidnightBSD as separate test environments, not automatic compatibility claims.

## Evidence gates
1. Native toolchain and target triple recorded.
2. Locked upstream compilation and tests pass, or exact failure and dependency recorded.
3. Seeded CLI smoke run produces nonempty PNG and RLE.
4. Compare deterministic outputs with a known-good upstream run; test edge rules and exports.
5. GUI launches and file dialogs, clipboard, rendering and shutdown tested.
6. Native packaging instructions and clean install/uninstall validated.

No gate is currently certified. Keep compatibility changes small, feature-gated and reviewable. Record upstream commit, OS release, architecture, compiler version, exact commands and failures. Never substitute Linux emulation for native support.
