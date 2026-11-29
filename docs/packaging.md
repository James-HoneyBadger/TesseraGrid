# Packaging and Distribution

This directory tree holds packaging inputs for Linux, macOS and Windows. The
files are **prepared but not yet validated or published**; nothing is submitted
to the AUR, Homebrew, the Microsoft Store or any package registry without
maintainer authorization.

## Current status

| Platform | Status |
|---|---|
| Arch Linux x86_64 | `packaging/arch/` files written; **not validated** (no `makepkg`/`namcap` on the development Mac) |
| macOS (Apple Silicon) | Not yet packaged |
| Windows x86_64 | Not yet packaged |
| Release pipeline | Unchanged; hardening planned (checksums, draft releases, architecture verification) |

## Arch Linux

Files in [`packaging/arch/`](packaging/arch/):

- `PKGBUILD` — builds `tessera` from the versioned source tag with
  `cargo build --release --locked`; installs the binary, `LICENSE`, desktop
  entry, icon and AppStream metadata.
- `.SRCINFO` — hand-written preview; **must be regenerated** with
  `makepkg --printsrcinfo` before any submission.
- `tessera-grid.desktop` — desktop entry.
- `tessera-grid.appdata.xml` — AppStream metadata.
- `tessera-grid.svg` — application icon.

Validation steps required before publishing (not yet run here):

```bash
cd packaging/arch
makepkg -g   # fill the real sha256sums after the v6.5.0 tag exists
makepkg --printsrcinfo > .SRCINFO
namcap PKGBUILD
namcap tessera-grid-6.5.0-1-x86_64.pkg.tar.zst

# Clean-chroot build (Arch devtools):
extra-x86_64-build
```

Known open items:

- `sha256sums` is `SKIP` until the `v6.5.0` source tag exists.
- The `depends`/`makedepends` lists are best-effort and need `namcap` review.
- The package must not touch user data: it only installs under `/usr`, and the
  application writes configuration and pattern libraries under the user's own
  config directory (`$XDG_CONFIG_HOME/tessera-grid/`).

## macOS

Planned (not implemented): a conventional `.app` bundle with an icon,
`Info.plist`, the binary at `Contents/MacOS/tessera`, and version metadata.
Priorities are native Apple Silicon; Intel is secondary. No notarization is
claimed until it has actually been performed; Gatekeeper will require users to
right-click → Open for an unnotarized build, which must be documented.

## Windows

Planned (not implemented): a portable ZIP with `tessera.exe`, `README` and
`LICENSE`. An installer is evaluated only if justified.

## GitHub release pipeline

The current tag-triggered `release.yml` builds per-platform binaries and
publishes them immediately. Before any v6.5.0 release it should gain, in this
order:

1. Version-consistency checks (Cargo.toml == Cargo.lock == the tag).
2. SHA-256 checksums for every artifact.
3. Packaged-artifact smoke tests (run `tessera --version` and `--list-modes`).
4. Explicit binary-architecture verification (e.g. `file`, `lipo -info`,
   `dumpbin /headers`) rather than trusting runner names or filenames.
5. Draft releases for final maintainer review.

Build provenance is documented as "inputs pinned by `Cargo.lock` and
`rust-toolchain.toml`"; this is not a claim of bit-for-bit reproducible builds.
