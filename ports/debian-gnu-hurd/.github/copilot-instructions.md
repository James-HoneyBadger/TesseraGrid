# TesseraGrid GNU/Hurd agent instructions

Read AGENTS.md, docs/ROADMAP-1.0.md, docs/STATUS.md, hurd-native/README.md and HBSS.md before editing. This checkout belongs only to the independent TesseraGrid_Debian_GNU_Hurd repository. Do not touch any other project, upstream TesseraGrid, unrelated VM, or concurrently edited checkout.

- Begin with 0.3.1. Work on the current development branch, make real focused code changes and test them. Do not merely produce a plan. Do not jump milestones.
- Rust 1.85, i686-unknown-hurd-gnu, no external Rust crates by default, native optional X11 with libX11.so.6. Keep CLI independent and offline. Preserve MIT and attribution. Prefer simple auditable code; no marketing copy.
- Native verification must actually run in GNU/Hurd. Host tests are supplementary. Never equate a macOS/Linux build with Hurd compatibility.
- Existing Mac QEMU guest: SSH root@127.0.0.1 port 2222, BatchMode=yes; use only known authorized SSH session. Run tests as regular user where possible. The existing scripts/hurd-native-check.sh creates an isolated guest workspace; inspect it before using it. No secret discovery, password handling, credential logging, X access-control weakening or external listening sockets.
- Keep the running XFCE session and installed v0.3.0 intact until owner explicitly accepts an install/GUI test. Transfer candidate sources into a fresh dedicated guest directory, normalize source mtimes, build offline. Do not edit partition tables, apt sources, system packages, SSH config, or boot settings. No reboot or VM shutdown. If GUI authorization or guest access is unavailable, report it and supply exact non-root test commands.
- Check git status before edits, do not discard unrelated changes. Never commit binaries, private paths, private logs or credentials. Never push, merge, create tags or releases without owner authorization.
- Report exact changes, test commands/results, remaining blockers and a concrete owner test procedure. Keep an evidence ledger in docs/STATUS.md or a milestone document. No claim of flicker-free rendering until visually accepted on Hurd. Do not leave an agent waiting forever or auto-advance to another milestone.
