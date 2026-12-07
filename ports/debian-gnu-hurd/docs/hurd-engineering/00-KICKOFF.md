# TesseraGrid GNU/Hurd — master engineering directive

Honey Badger Universe LLC. Read AGENTS.md, HBSS.md, HURD.md, hurd-native/README.md and directives 01–05 in this directory. Preserve the inherited TesseraGrid 6.5.1 source and its licensing. The independent implementation in hurd-native is the active port, with Rust 1.85 as its target MSRV and zero third-party crates initially. Do not apply the inherited 1.95 toolchain requirement to the independent port.

Implement in order: authenticate and install native tools securely, compile and run the existing simulator in Hurd, develop CLI/pattern compatibility, then lightweight X11 GUI and release engineering. Verify each stage on the actual VM. Do not merely write recommendations. Record actual commands, test results, blockers and limitations. Never claim Hurd compatibility from macOS-only tests. Do not push, publish, or modify upstream without maintainer approval.
