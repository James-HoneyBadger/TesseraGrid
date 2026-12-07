# Native compiler and guest preparation

Existing guest: GNU Hurd 0.9, i686, QEMU emulated on macOS, SSH root@127.0.0.1 port 2222, 2 GB RAM. Last observed filesystem free space 1.3 GB. GCC/G++ 14.2 installed. apt-cache lists native hurd-i386 rustc and cargo 1.85.0+dfsg3-1 from the August 2025 Debian Ports snapshot; neither is installed yet. An expired archive signing key blocks package authentication. Verify fresh state before acting.

Investigate official Debian Ports signing keys, historical snapshot metadata and trusted keyring distribution. Preserve signature and checksum verification. Do not use trusted=yes, allow-unauthenticated or disable signature checks. Distinguish historical metadata expiry from missing/untrusted signatures. Estimate download and installed size with an apt simulation; inspect VM disk layout. Do not resize a live disk or overwrite the existing backup; request approval for disruptive storage changes. Install native compiler only with verified packages and sufficient space. Record uname, architecture, rustc -vV, cargo version, and minimal hello-world native execution. If blocked, document evidence and assess GCC-based alternatives without abandoning Rust unless necessary.

## Status (2026-12-03)

The native toolchain referenced above is installed in the guest and was
verified without reinstalling it:

- `uname -a`: `GNU debian 0.9 GNU-Mach 1.8+git20250731-up-486/Hurd-0.9 i686-AT386 GNU`
- `rustc 1.85.0 (4d91de4e4 2025-02-17) (built from a source tarball)`, host `i686-unknown-hurd-gnu`, LLVM 19.1.7
- `cargo 1.85.0 (d73d2caf9 2024-12-31)`
- Both are `/usr/bin/rustc` and `/usr/bin/cargo`; distro Cargo is invoked directly, without rustup.
- Free space before the verification build: 765 MB of 3.0 GB.

This session did not re-run package installation, so the historical expired
archive-key blocker was not re-verified. Future apt work must still use
signature and checksum verification; `trusted=yes`, `allow-unauthenticated`
and disabled signature checks remain prohibited. A debug build tree for this
crate consumed roughly 42 MB, so current headroom is sufficient for incremental
CLI work but not for a large dependency build.
