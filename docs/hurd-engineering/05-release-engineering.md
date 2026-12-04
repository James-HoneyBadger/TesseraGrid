# Documentation, QA and release readiness

Document the independent port, Rust 1.85 requirement, Hurd-specific limitations, build steps, tested platform and feature parity. Correct stale porting guidance that only discusses the inherited Rust 1.95 implementation. Preserve upstream copyright and license notices. Maintain HBSS controls; no secrets, VM disk images, credentials, target binaries or personal paths in published source. Record native test logs and distinguish host from guest validation. Inspect git remote configuration: upstream is intentionally push-disabled and a separate publication remote is not currently configured. Do not alter it or push until explicitly authorized. No release until native tests pass and maintainer approves.

## Status (2026-12-03)

- `HURD.md`, `packaging/hurd/README.md` and `hurd-native/README.md` now describe the independent Rust 1.85 port, its build/test commands, verified platform and remaining limits. Stale first-step guidance that pointed at the inherited Rust 1.95 manifest was replaced.
- Native host and guest evidence is recorded in `03-native-validation.md`. No secrets, credentials, VM images or build artifacts were added.
- `git remote -v` still shows only `upstream` with `push DISABLED`; no publication remote exists. Nothing was pushed or published, and no release tag or package was produced.
- Remaining before release: X11 GUI work and its native test, the remaining automata, a maintainer review of HBSS evidence, and explicit approval.


## 2026-12-04
Maintainer accepted native GUI testing. Preserve the experimental implementation in the dedicated Hurd repository, retaining its original history. Do not push to upstream TesseraGrid. No stable release or Debian package is claimed.

## 0.2.0 experimental validation
Native hurd-i386 package built (251724 bytes), installed using dpkg, CLI smoke generation=10 population=5, 31 native tests passed, installed X11 window verified and visually accepted. dpkg-shlibdeps reported loader diversion warnings; resolved dependencies worked on the tested guest. No official Debian archive submission or full hardware certification.
