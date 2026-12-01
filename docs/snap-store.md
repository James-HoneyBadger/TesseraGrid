# Snap Store distribution

Tessera Grid is packaged as a **strictly confined** Snap for the Canonical
Snap Store and, once reviewed, the Ubuntu App Center. This document describes
the packaging, how to build it, how to install and verify a local build, and
the manual publication path. It complements the platform table in
[`docs/packaging.md`](packaging.md).

> Publishing an official non-prerelease GitHub release triggers a Snap build
> and candidate-channel upload once the scoped store credential is configured.
> Stable promotion remains an explicit maintainer decision.

## Published release

Version 6.5.1, AMD64 revision 1, was uploaded to edge and promoted to stable
on November 30, 2026. Install from the [Snap Store](https://snapcraft.io/tessera-grid):

```bash
sudo snap install tessera-grid
```

The authoritative build was [CI run 46480050809](https://github.com/James-HoneyBadger/TesseraGrid/actions/runs/46480050809)
(commit `c6f4901`). SHA-256:
`0734afe51de0827ecf9c04a32f07a434276908a21d706ecc1e7c0e525435dbdb`.
The maintainer verified normal Wayland/keyboard startup, software rendering,
the eleven-mode CLI listing, and installation of the store-managed edge revision
before promotion. Mesa EGL/Zink warnings were observed in the UTM guest;
native GPU acceleration and physical X11 testing remain unqualified.
The [App Center screenshot](screenshots/ubuntu-app-center.png) records the
published application.

## What the snap contains

- The `tessera-grid` desktop application (the GUI) and the `tessera`
  command-line interface. Both are the same binary: launch with no arguments
  to open the GUI, or pass any option (for example `tessera-grid
  --list-modes`) to use the headless engine.
- `LICENSE`, the desktop launcher and the application icon.
- A store summary and description covering Conway's Game of Life, cellular
  automata, Wireworld and Langton's Ant — matching the existing AppStream
  metadata, without exaggeration.

## Packaging decisions

- **Base**: `core24` (Ubuntu 24.04), the current stable long-term base.
- **Confinement**: `strict`, `grade: stable`. The 6.5.1 release is a stable
  release and `core24` is a stable base, so `grade: stable` is appropriate.
- **Architecture**: `amd64` only initially. More architectures are added after
  store review, never before.
- **Toolchain**: the repository's `rust-toolchain.toml` pins Rust `1.95.0`.
  The Snapcraft Rust plugin honours that file, so the snap is built with the
  project's exact compiler. `Cargo.lock` is respected because the plugin
  builds with `cargo install --locked`.
- **Workspace location**: `rust-path: [tessera-grid-rs]` points the plugin at
  the crate directory (the repository root is not the crate root).
- **Release profile**: the snap build disables LTO and caps Cargo at two jobs
  (`profile.release.lto=false`, `--jobs 2`). The crate's own release profile
  keeps fat LTO for the native/Flatpak builds; disabling it only in the Snap
  keeps the runner within memory limits and has no effect on runtime
  behaviour.
- **Graphics**: the `gpu` extension connects the snap to the `mesa-2404`
  content provider (Canonical's maintained Mesa stack) for OpenGL, EGL, GLX,
  GBM, Vulkan and VA-API. The extension adds the `gpu-2404` plug, the
  `gpu-2404-wrapper` command-chain and the necessary X11/drm layouts. The
  snap therefore never stages Mesa libraries itself.
- **Non-GPU runtime libraries**: the winit/glutin stack loads its X11, Wayland
  and xkbcommon libraries with `dlopen`, so they are staged explicitly
  (`libx11-6`, `libwayland-client0`, `libxkbcommon-x11-0`, `xkb-data`, the X
  extension libraries) while the GL/EGL/GLX drivers come from `mesa-2404`.

## Interfaces and connections

The snap requests only documented, common desktop interfaces:

| Interface | Purpose | Auto-connects (classic Ubuntu) |
|---|---|---|
| `desktop` | Session D-Bus and the XDG file-chooser portal (RFD file dialogs) | Yes |
| `desktop-legacy` | Legacy desktop resources (XDG directories, cursors) | Yes |
| `x11` | X11 display | Yes |
| `wayland` | Wayland display | Yes |
| `opengl` | GPU access for the glow/OpenGL renderer | Yes |
| `home` | Read/write user files for CLI import/export | Yes |
| `gpu-2404` (content) | Mesa drivers from the `mesa-2404` provider snap | Yes (default provider is installed on demand) |

No `network`, `classic` confinement, or privileged interfaces are requested.
The application is local-first and offline: the only network use during the
build is fetching locked Cargo dependencies and the build toolchain, which is
distinct from the application's runtime (which never requests network
access). File access is scoped: the GUI uses the portal for open/save, the
CLI writes within `$HOME`, and settings/pattern-library data live under the
snap's own `$XDG_CONFIG_HOME` (persisted in `$SNAP_USER_DATA`).

On Ubuntu Core (non-classic) devices, `home` and `desktop` auto-connection
rules differ; such devices are not a target for this desktop application.

## Build on GitHub Actions

The workflow [`.github/workflows/snap-build.yml`](../.github/workflows/snap-build.yml)
builds the snap on demand or when a GitHub release is published. To start a manual artifact-only build:

1. Open the repository on GitHub.
2. Go to **Actions → Snap build**.
3. Select **Run workflow** and choose the branch (`master`). Leave the inputs
   at their defaults and confirm.

The workflow:

- runs on an Ubuntu 24.04 AMD64 runner with `permissions: contents: read`,
- uses the canonical Snapcraft build action
  (`snapcore/action-build`, pinned to a commit SHA) with its default LXD
  provider,
- pins `actions/checkout` and `actions/upload-artifact` to immutable SHAs,
- uploads two artifacts, each retained for 14 days:
  - `tessera-grid-snap-amd64` — the `.snap` package,
  - `tessera-grid-snap-amd64-SHA256SUMS` — its SHA-256 checksum,
- fails if either artifact is missing.

Manual runs only produce artifacts and require no credentials. Published stable GitHub releases additionally verify the tag against Cargo.toml and upload the checksummed artifact to candidate in a separate job.

### Download and verify the artifact

After the run finishes:

```bash
# From the run's "Artifacts" panel, download both ZIPs, then:
unzip tessera-grid-snap-amd64.zip
unzip tessera-grid-snap-amd64-SHA256SUMS.zip
sha256sum -c SHA256SUMS
```

The checksum line names the `.snap` file and must report `OK`.

### Local install, launch and removal (Ubuntu x86_64)

```bash
sudo snap install --dangerous ./tessera-grid_6.5.1_amd64.snap
snap run tessera-grid                 # GUI
snap run tessera-grid --list-modes    # CLI smoke test
snap connections tessera-grid         # inspect connected interfaces
sudo snap remove tessera-grid
```

## Runtime environment qualification

Initial CI artifact (run 46420087987, commit 1ff037f) installed successfully
under strict confinement on an emulated AMD64 Ubuntu 26.04.1 desktop in UTM.
Its keyboard configuration data was packaged but not found by libxkbcommon;
a relative Wayland socket name also failed to locate the compositor. The
launcher now sets the packaged XKB configuration root and resolves relative
Wayland socket names outside the per-snap runtime directory. Explicit absolute
socket names and X11 sessions are preserved.

The initial artifact launched with both overrides. Mesa emitted EGL/Zink
warnings on this virtual GPU; adding `LIBGL_ALWAYS_SOFTWARE=1` produced a
working launch without terminal warnings, as reported by the maintainer.
Software rendering remains an opt-in diagnostic, not the default:

```bash
LIBGL_ALWAYS_SOFTWARE=1 snap run tessera-grid
```

The rebuilt artifact must be tested without manual XKB/Wayland overrides
before store submission. Native hardware acceleration is not qualified by
this emulated VM result.

## Qualification checklist

These checks must be performed on real Ubuntu x86_64 hardware (or a VM with a
display) **before** promotion to `stable`. They are planned checks, not
results claimed here:

- [ ] Startup: the window opens from the launcher and from `snap run`.
- [ ] Simulation: stepping, painting, undo/redo, and the timeline scrubber.
- [ ] Menus, keyboard shortcuts and the help dialog.
- [ ] Graphics on X11 and on Wayland (including a software-GL fallback).
- [ ] PNG/GIF export and RLE/`.tessera` import through the file chooser.
- [ ] CLI: `--list-modes`, `--steps`, `--png`, `--gif`, `--stats`,
      `--analyze`, `--save-experiment`/`--experiment`.
- [ ] Settings and pattern-library persistence across a refresh.
- [ ] Offline operation: run with networking disabled.
- [ ] `snap connections` shows `desktop`, `desktop-legacy`, `x11`, `wayland`,
      `opengl`, `home` and `gpu-2404` connected; no `network`.

## Publication guide

Candidate publication is automated after one-time credential setup. Stable promotion remains manual.

On an authenticated Snapcraft machine, create a limited credential:

```bash
umask 077
snapcraft export-login --snaps=tessera-grid --channels=candidate --acls=package_access,package_push,package_update,package_release snap-login.txt
gh secret set SNAPCRAFT_STORE_CREDENTIALS --repo James-HoneyBadger/TesseraGrid < snap-login.txt
rm snap-login.txt
```

Never commit or share this credential. Renew it before expiration. After candidate testing, promote the exact verified revision using the store dashboard or `snapcraft release tessera-grid REVISION stable`. The manual fallback follows.

1. **Register the name** (if not already held): log in to
   <https://snapcraft.io> and register `tessera-grid`. Do not assume name
   ownership or approval.
2. **Upload the reviewed `.snap`** at
   <https://dashboard.snapcraft.io/upload/?name=tessera-grid>.
3. **Release to `edge` first**:
   `snapcraft release tessera-grid <revision> edge` (or use the dashboard).
4. **Store metadata**: on the dashboard, add the icon (already embedded),
   screenshots from [`docs/screenshots/`](screenshots/), a summary, the full
   description, contact/website, and the MIT licence. Keep the presentation
   consistent with the existing "Honey Badger Contemporary Classic" branding
   used by the Flatpak and AUR listings.
5. **Promote** through `beta`/`candidate` to `stable` only after the
   qualification checklist above passes and the store review completes.
6. **AI-assisted development disclosure**: Tessera Grid's Snap packaging was
   prepared with AI assistance. If the store or review process asks about
   AI-assisted development, disclose this truthfully.

Keep the snap `version` in sync with `version` in `tessera-grid-rs/Cargo.toml`
(the manifest derives it automatically via `adopt-info`, and the release
workflow already enforces tag/version consistency).

## Known limitations

- Only `amd64` is built initially; `arm64` is a follow-up after review.
- A complete `.snap` was produced locally in an Ubuntu 24.04 container using
  `snapcraft pack --destructive-mode` and its metadata, desktop launcher, icon
  and payload were inspected; the **authoritative** build remains the GitHub
  Actions LXD run, which also excludes base-provided libraries (libc and
  friends) that a destructive-mode build on a bare container cannot detect.
  See the validation report in the pull request for the exact evidence.
- Flatpak and AUR packaging are unchanged by this work.
