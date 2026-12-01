# Tessera Grid refinement — implementation kickoff

You are the engineering agent for this worktree, branch feature/browser-edition.
Read AGENTS.md, HBSS.md, docs/refinement-plan.md and the phase files in order.
Preserve stable 6.5.1, the native CLI, native GUI, offline operation, MIT licence
and scientific reproducibility. No mass-market growth targets. Work in small
reviewable changes. Do not push, tag, deploy or publish without maintainer approval.
Do not use unrelated checkouts or change global editor settings or credentials.

Execute phase 01 first, then 02 and 03 only if their gates pass. Stop at a
failed gate, fix it or record the blocker. Do not begin 6.7 or 7.0 until
6.6 is separately approved. Record actual commands, counts, failures and
remaining limitations in docs/refinement-evidence.md. Never claim a build,
browser test or release that was not performed.

Current candidate has a bounded Rust WASM bridge, native dependency separation
and serial browser stepping. Treat it as a prototype, not a qualified release.
The first WASM check failed because core config imports theme; the initial
correction keeps the egui-only theme module available. Re-run and verify.
Use the pinned Rust 1.95.0 and Cargo.lock. Keep any build logs outside tracked files.
