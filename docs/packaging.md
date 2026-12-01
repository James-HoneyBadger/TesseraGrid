# Packaging and Distribution

This directory tree holds packaging inputs for Linux, macOS and Windows. The status of each distribution path is recorded below. Package registry
publication requires maintainer authorization.

## Current status

| Platform | Status |
|---|---|
| Arch Linux x86_64 | `packaging/arch/` files written; **not validated** (no `makepkg`/`namcap` on the development Mac) |
| Snap (Ubuntu, strict) | **Published to stable**, version 6.5.1, AMD64, revision 1 on November 30, 2026; store installation tested on Ubuntu x86_64 in UTM. [Snap Store](https://snapcraft.io/tessera-grid) · [Qualification](snap-store.md) |
| macOS (Apple Silicon) | `packaging/macos/` (icon, `Info.plist`, `bundle.sh`) written; **bundle assembly + smoke test validated locally**; signing/notarization not performed |
| Windows x86_64 | `packaging/windows/build-zip.ps1` written; **not built** |
| Browser (WebAssembly) | `web/` source plus `scripts/build-web.sh`; built to static assets and served over HTTP (any subpath). Not part of the desktop packages; deployment is pending maintainer approval |
| Release pipeline | Hardened: version check, smoke tests, architecture verification, SHA-256 checksums, draft releases |

## Arch Linux

Files in [`packaging/arch/`](../packaging/arch/):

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
makepkg -g   # regenerate sha256sums from the tagged source archive
makepkg --printsrcinfo > .SRCINFO
namcap PKGBUILD
namcap tessera-grid-6.5.1-1-x86_64.pkg.tar.zst

# Clean-chroot build (Arch devtools):
extra-x86_64-build
```

Known open items:

- `sha256sums` holds the verified SHA-256 of the `v6.5.1` source archive.
- The `depends`/`makedepends` lists are best-effort and need `namcap` review.
- The package must not touch user data: it only installs under `/usr`, and the
  application writes configuration and pattern libraries under the user's own
  config directory (`$XDG_CONFIG_HOME/tessera-grid/`).

## Snap (Ubuntu)

The Snap packaging lives in [`snap/`](../snap/) (manifest, desktop entry and
icon) and is driven by [`.github/workflows/snap-build.yml`](../.github/workflows/snap-build.yml).
It builds a strictly confined `core24` snap on an Ubuntu 24.04 AMD64 runner,
uploads the `.snap` and its SHA-256 checksum as artifacts, and leaves
publication to the maintainer. Build, install, interface and publication
details are in [`docs/snap-store.md`](snap-store.md).

## macOS

Files in [`packaging/macos/`](../packaging/macos): `Info.plist`, `bundle.sh` and
the `tessera-grid.icns` icon assemble a conventional `.app` bundle from a built
release binary. The bundle structure and bundled-binary smoke test were
validated on macOS; code signing and notarization are **not** performed, and no
notarization is claimed. An unnotarized build requires right-click → Open on
first launch and must be documented to users. The script prints the binary's
real architecture via `lipo -info`.

## Windows

[`packaging/windows/build-zip.ps1`](../packaging/windows/build-zip.ps1) assembles a
portable ZIP containing `tessera.exe`, `README`, `LICENSE` and the user guide.
Not yet built; a simple installer is evaluated only if justified.

## GitHub release pipeline

The tag-triggered `release.yml` now enforces, in order:

1. A version-consistency gate: the `v*` tag must equal the `version` in
   `Cargo.toml`.
2. Per-platform smoke tests: the built binary runs `--version` and
   `--list-modes` before it is uploaded.
3. Explicit architecture verification with `file` (rather than trusting runner
   names or artifact filenames).
4. SHA-256 checksums for every artifact, written to `SHA256SUMS`.
5. Draft releases, so the final publish is a manual maintainer action.

The workflow changes have been YAML-validated but not exercised on GitHub
Actions from this machine. Build provenance is documented as "inputs pinned by
`Cargo.lock` and `rust-toolchain.toml`"; this is not a claim of bit-for-bit
reproducible builds.
