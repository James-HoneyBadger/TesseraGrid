# Gate 3 — Installed application QA

Once the revised native package is produced, verify install in the identified guest. Preserve existing configuration; inspect installed version before replacing. Use a disposable test home or backup, not destructive removal of owner data. Confirm package integrity and dependencies using pkg, executable version/help, CLI deterministic simulation and export, GUI launch with normal non-root desktop user. If display access is unavailable, request one concise owner action only after automated checks pass.

Exercise start/stop/step, edit cells, clear/reset, grid resizing, rule/pattern selection, import/export, 2D/3D views where supported, input, resize, desktop menu icon/launcher, About/version and branding, file dialogs/portals, accessibility and graceful exit. Capture concise evidence for features actually tested; record graphics limitations from emulation separately. Verify uninstall/reinstall in test context, config persistence, no orphaned installed files. Do not substitute earlier 6.5.1 ARM64 evidence for current amd64 0.1.0. Test native aarch64 0.1.0 where safely accessible; preserve its previous installation.

Document defects and fixes, rebuild and rerun affected checks. Mark human-only tests as pending until confirmed. Do not run GUI as root.

