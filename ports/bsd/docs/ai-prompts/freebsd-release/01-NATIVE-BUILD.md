# Gate 1 — Native build and test

The connected guest is FreeBSD 15.1-RELEASE amd64 under QEMU (single emulated CPU), SSH from the Mac:
    ssh -p 2223 -o BatchMode=yes -o StrictHostKeyChecking=yes root@127.0.0.1
Existing key authentication works. Never change SSH configuration or host keys merely for convenience. Confirm uname -m and freebsd-version before changes; other VMs exist. Root access is for package administration; prefer an unprivileged build account for subsequent builds where practical.

Existing source snapshot on guest: /root/tessera-0.1.0-aa96f30/tessera-grid-rs
Existing log: /root/tessera-build-logs/build-0.1.0-aa96f30.log
Existing command: cargo build --release --locked --jobs 1
Build was running at handoff, with crate downloads complete and compilation underway. Observe tail of log, ps, disk, BUILD_EXIT and artifact; no concurrent cargo build against same target. Official /usr/ports clone completed with PORTS_EXIT=0, log /root/tessera-build-logs/ports-tree.log. Rust 1.98.1 installed (minimum 1.95). Dependency install log ended INSTALL_EXIT=0.

If build fails, diagnose exact compiler/linker/dependency error, implement minimal source fix in canonical Mac checkout, add regression tests as appropriate, transfer a distinct source snapshot and rerun with locked dependencies. Do not blindly update Cargo.lock. Existing pin-project-lite replacement was committed at 127a4cb. Do not replace a yanked crate with another yanked version. Keep release version aligned in binary, Cargo metadata and docs.

On success record binary path, SHA256, file/ELF architecture and dynamic dependencies. Inspect CLI --help and run documented deterministic headless smoke tests; run native tests (locked, single job), formatting and relevant lints with actual outputs. Check exit codes rather than grepping only. Save logs outside git and commit concise redacted evidence. Distinguish amd64 results from older ARM64 6.5.1 records. Qualify current 0.1.0 on aarch64 separately if the existing guest can be safely identified and accessed; otherwise document that it is pending. No claim of cross-architecture validation based on old binaries.

