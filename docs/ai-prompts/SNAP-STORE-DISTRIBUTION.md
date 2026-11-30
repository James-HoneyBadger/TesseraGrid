# TesseraGrid — Snap Store distribution

## Objective
Prepare a production-quality, strictly confined Snap package for TesseraGrid, registered/requested store name `tessera-grid`. Build on GitHub Actions Ubuntu AMD64, provide a downloadable artifact, and leave publication entirely to the maintainer. The native Arch x86_64 build and independent Flatpak have already been successfully launched; preserve those distribution paths.

## Audit first
Read AGENTS.md and existing project standards, Cargo.toml, Cargo.lock, rust-toolchain.toml, packaging/arch, existing workflows and release tags. Confirm actual binary name (`tessera`), release version (6.5.1 was the initial Flatpak release; derive the current version from source), runtime dependencies and graphics backend. Check current official Snapcraft core24, Rust plugin, desktop interfaces and build action documentation before selecting configuration. Do not assume Flatpak permissions map directly to Snap interfaces.

## Implement
- Create snap/snapcraft.yaml using core24, grade stable only if appropriate, strict confinement and AMD64 initially. Ensure app command supports the canonical `tessera-grid` launch and existing CLI arguments.
- Build with locked Cargo dependencies and the project's required compiler; disable release LTO and cap jobs at two initially. Verify how the Rust plugin locates the workspace and pins the compiler. Do not silently change the Rust toolchain or Cargo.lock.
- Package the executable, license, desktop launcher and icon. Ensure the desktop Exec and Icon resolve correctly under Snap. Provide a useful store summary and description mentioning Conway's Game of Life, cellular automata, Wireworld and Langton's Ant, without exaggeration.
- Select documented X11, Wayland, OpenGL and desktop interfaces as actually needed. Stage required libraries or use a supported graphics content provider if justified; document any auto-connect or manual connection implications. Verify library resolution and access to local user files, pattern import and PNG/GIF export within confinement. Do not request network, classic confinement or privileged interfaces without a demonstrated requirement and maintainer approval.
- Keep the application local-first and offline; build-time fetching is distinct from application runtime network access.
- Create .github/workflows/snap-build.yml with workflow_dispatch, Ubuntu 24.04 AMD64 runner, least-privilege permissions and a currently supported Canonical Snapcraft build action. Verify exact action inputs, output path and build provider against official docs. Pin action versions (prefer immutable SHAs). Upload the .snap and SHA-256 checksum using upload-artifact, with useful artifact naming and retention. Fail if either artifact is missing. Do not upload to Snap Store or create/update a GitHub release automatically. No publisher credentials or secrets required.

## Validation
Validate YAML, run existing tests and packaging checks; build the actual snap in a supported environment when available. If unable to build on macOS, explicitly report that qualification is pending GitHub Actions. Do not claim a successful build without evidence. Document how to download the artifact, verify checksum, locally install with `sudo snap install --dangerous ./<file>.snap`, launch with `snap run tessera-grid`, inspect interfaces and uninstall. Test on Ubuntu x86_64 before stable publication: startup, simulation, menus, graphics, import/export, settings persistence, CLI and offline operation. Distinguish actual test results from planned checks.

## Publication guide
Document manual upload via https://dashboard.snapcraft.io/upload/?name=tessera-grid, initial edge channel and promotion to stable only after qualification and store review. Include store screenshots and metadata checklist; be truthful about AI-assisted development if disclosure is requested. Do not assume store name ownership or approval. Maintain version consistency and existing Honey Badger Contemporary Classic presentation.

## Stop condition
Deliver the manifest, manual build workflow, concise documentation and validation report. Avoid unrelated refactors, do not publish, do not modify existing Flatpak/AUR packaging except to fix a directly demonstrated shared issue, and report any remaining blockers. Leave changes available for maintainer review and push according to repository policy.
