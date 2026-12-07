# Road to 1.0.0

This is a small independent native GNU/Hurd port, not a Linux compatibility layer and not an effort to clone every feature of TesseraGrid 6.x. Keep Rust 1.85, native i686-unknown-hurd-gnu, optional X11, MIT and local-first operation. Maintain the existing muted Contemporary Classic appearance. No deadlines; advance on evidence, not version numbers.

## Starting point

Published v0.3.0, commit 0f4774a, December 6, 2026. 31 native tests passed, package upgrade and installed CLI verified; maintainer accepted GUI running in the regular demo user's XFCE session. Maintainer also reported blinking on each animation movement. This defect is the first priority. See docs/STATUS.md for evidence and limitations. The VM has an expanded root filesystem (~27 GiB available when checked); retain the original disk as recovery. XFCE is a compatible core subset, not a full metapackage install. No OS upgrades, package-source changes or disk changes are needed for this project.

| Milestone | Scope | Exit gate |
|---|---|---|
| 0.3.1 | Offscreen X11 rendering, resource lifecycle, pacing, resize and input stability | Owner sees smooth animation in native Hurd XFCE; core/CLI and GUI smoke pass |
| 0.4.0 | Desktop UI, panning, editing, menus, accessible keyboard controls and file dialogs | Normal editing workflows pass, no silent data loss |
| 0.5.0 | Rules, curated patterns, transforms, metrics, CLI and RLE | Deterministic fixtures and documented format limits |
| 0.6.0 | Desktop launcher/icon, preferences, recent files, optional restore, local help | Clean install, upgrade and removal; no mandatory XFCE |
| 0.7.0 | Shared portable patterns and opt-in HB Link/Studio interoperability | Cross-platform fixture parity; no remote execution or private-data transfer |
| 0.8.0 | Reliability, bounds, resource use, package provenance, HBSS review | Stress and malformed-input tests; limitations documented |
| 0.9.0 | Feature freeze and release candidates | Independent fresh Hurd install where feasible; documented manual acceptance |
| 1.0.0 | First stable native release | Owner approval, no significant known release-blocking defects, verifiable source/package/checksums |

Each milestone has a dedicated prompt under .github/prompts/. Finish only the current milestone, commit focused changes locally, document native versus host testing, and stop at the approval gate. Do not tag, publish, merge or promote a release without explicit authorization. Never change a published tag. Integration is optional; lack of full upstream parity is not a defect. If a network feature cannot be qualified safely on Hurd, defer it explicitly rather than blocking an otherwise usable native 1.0.

## Release gate

Record exact source commit, compiler/target, commands and actual test results, package contents/dependencies/hash, upgrade/clean-install result, regular-user GUI checks and any limitations. Validate the exact candidate on Hurd. Keep build outputs and private logs outside tracked files. Use separate development branch and review diffs against the latest public main. Require owner acceptance for user-visible graphical behavior. Keep a recoverable installed version. Publish only after specific permission, verify uploaded assets by downloading and comparing their digest, then verify latest release and docs links.
