# TesseraGrid BSD 0.1.0 — release status

Living record for the 0.1.0 FreeBSD release. Timestamps are UTC unless noted.
Only verified results are recorded; pending items say so explicitly.

## Environment

- Mac checkout: `~/TesseraGrid-BSD-version`, branch `bsd-version-0.1.0`.
- Canonical repository: `James-HoneyBadger/TesseraGrid_BSD`.
- Guest: FreeBSD 15.1-RELEASE amd64 under QEMU (1 emulated CPU, 8 GiB RAM),
  SSH `root@127.0.0.1:2223`, existing key authentication.
- Guest toolchain: rustc/cargo 1.98.1 (`rust-1.98.1_1`, quarterly package),
  pkg 2.9.2, portlint and poudriere installed.
- Official Ports tree: git revision `47bebd1c76c40f8fa0d95eccaa16216f749f24c2`
  (2026-12-05).

## Handoff baseline (2026-12-05)

- Dependencies installed on the guest (`INSTALL_EXIT=0`); Rust 1.98.1 present.
- Native release build of the `aa96f30` source snapshot running at handoff
  (`cargo build --release --locked --jobs 1`); no successful exit verified yet.
- Ports tree clone completed (`PORTS_EXIT=0`).
- Prior native qualification describes the upstream 6.5.1 ARM64 build only and
  is not evidence for 0.1.0.

## Gate 1 — Native build and test (amd64)

- Source snapshot on guest: `/root/tessera-0.1.0-aa96f30/tessera-grid-rs`.
  `Cargo.lock` SHA256 `e6e4909136181b0fdc6d5048a5e67865cf4abe177718cff92c3dc4bf3dc41818`
  matches the Mac checkout.
- Release build completed: `BUILD_EXIT=0` at 2026-12-05 17:06 UTC,
  "Finished `release` profile [optimized] target(s) in 95m 36s"
  (`cargo build --release --locked --jobs 1`, 259 crates, no errors).
- Artifact: `/root/tessera-0.1.0-aa96f30/tessera-grid-rs/target/release/tessera`,
  15,318,456 bytes, SHA256
  `b133b1357edd932423b3ba9025283e03108b4c9609edcb25104bade0f8b62590`.
- `file`: ELF 64-bit LSB pie executable, x86-64, FreeBSD 15.1, interpreter
  `/libexec/ld-elf.so.1`, not stripped. The only `NEEDED` entries are base
  libraries (`libc.so.7`, `libthr.so.3`, `libgcc_s.so.1`, `libm.so.5`); X11,
  Wayland and GL are loaded at run time, matching the RUN_DEPENDS in the recipe.
- `--version` prints `tessera 0.1.0`.
- Headless CLI qualification (`run-cli-qa.sh`): PASS. All commands exited 0,
  with two runs of the same seeded 80x60 HighLife simulation producing
  byte-identical PNG, GIF and RLE files; the elementary sweep wrote 256 rows;
  experiment save plus two replays produced identical CSV; out-of-range
  `--width`/`--cell-size`, unknown boundary and `--divergence 0` were rejected
  with exit 1; an unknown flag exited 2; a closed stdout pipe did not panic.
- Native automated tests: PASS (186 unit + 27 + 21 integration tests;
  234 passed, zero failed or ignored; `TEST_EXIT=0`).
- Formatting: PASS (`FMT_EXIT=0`). Clippy: PASS (`CLIPPY_EXIT=0`).
  Results verified directly on the guest on 2026-12-06 UTC from
  `/root/tessera-qa/out/native-checks.log`.

## Gate 2 — Ports recipe qualification

- Recipe: `packaging/freebsd/ports/science/tessera-grid`.
- Consistency check: `Cargo.lock` (430 registry packages) matches
  `Makefile.crates` (430 entries) and `distinfo` (430 crate checksums).
- Public source reachability confirmed: the GitHub archive for
  `127a4cb18fa063014bbccbc66f2a3c8a8b681ad5` downloads over HTTPS and hashes to
  `ca83a9e5ee24cf1973aeb0d7a0754ade4cac017dfd25be17d738db084ec177f3`
  (3221459 bytes), matching `distinfo`.
- Defect found and fixed: `distinfo` recorded the archive without the numeric
  `DISTVERSION`, but the framework names it
  `James-HoneyBadger-TesseraGrid_BSD-0.1.0-127a4cb…_GH0.tar.gz`. `distinfo`
  was regenerated with `make makesum` on the guest; only that name and the
  timestamp changed.
- `make checksum`: every distfile reported "SHA256 Checksum OK"
  (2026-12-05 15:51 UTC).
- `portlint -AC`: PASS, "looks fine" on the 2026-12-06 UTC recheck
  with `DEVELOPER=yes` in `/etc/make.conf`.
- Port build, stage, package, `check-plist`, `stage-qa`: pending (single-core
  guest; the native build must finish first).
- Poudriere jail test: pending feasibility assessment.

## Gate 3 — Installed application QA

- Pending package. The guest has no desktop session, no non-root user and no
  Mesa software renderer yet; GUI evidence will need a disposable test user and
  an offscreen X server, and will be labelled as software-rendered.

## Gate 4 — Release and submission preparation

- Duplicate check: FreeBSD Bugzilla quicksearch for "tessera" returns one
  unrelated report (`graphics/gimagereader`, #253838); no tessera-grid report.
- Release notes, changelog and metadata alignment: pending verified results.
- Bugzilla packet: draft pending; submission requires owner approval.
- ARM64 0.1.0 qualification: the guest is amd64; no accessible aarch64 guest
  identified yet, so aarch64 remains pending.

## Open limitations

- No official Ports acceptance is claimed; the recipe is a submission candidate.
- `GH_TAGNAME` pins a commit because tag `v0.1.0` predates the dependency fix;
  the commit is publicly reachable but is not a tag.
- The guest ports tree (`main`) expects Rust ≥ 1.99.0 while the installed
  quarterly package is 1.98.1; local port builds use the installed toolchain
  (`CARGO_BUILDDEP=any-version`, MSRV 1.95) and this deviation is recorded with
  any result.

## 2026-12-06 — Native package qualification

- Ports build and staging passed with the documented Rust toolchain override. Runtime dependency checks now use package patterns for libxkbcommon and wayland.
- `check-plist` passed; `stage-qa` completed with advisory warnings for desktop-file-utils, libGL and libEGL.
- Native AMD64 package built and installed successfully; installed `tessera --version` reports 0.1.0, and a seeded 20-generation headless simulation completed.
- Package SHA256: `4ff40bb0932327260a7e16c943969ae9deb88c2b8b9f4b49f914d96f56b23639`.
- GUI, fresh ARM64 and Poudriere qualification remain pending. No official Ports acceptance is claimed.
