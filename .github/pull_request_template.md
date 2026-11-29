## Summary

<!-- Describe what changes and why; link related issues. -->

## Validation

Report results of relevant checks and explain any checks not run.

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all-targets`
- [ ] `cargo test --all-targets --release`
- [ ] `cargo build --release --locked`
- [ ] `cargo +1.95 check --all-targets` (where applicable)
- [ ] `cargo deny check` (dependency changes)
- [ ] `cargo bench --no-fail-fast` (performance changes)

## Engineering Checklist

- [ ] Changes are focused and regression tests are included where appropriate.
- [ ] The engine remains independent of egui; GUI and CLI behaviour remain consistent.
- [ ] State and experiment compatibility has been considered.
- [ ] Keyboard/menu text stays in sync with `SHORTCUTS` in `src/app/dialogs/help.rs`.
- [ ] CLI reference documentation reflects argument changes.
- [ ] Documentation and CHANGELOG.md are updated where applicable.

## Evidence

<!-- Screenshots, reproducible examples or before/after performance measurements. -->

## Known Limitations and Notes

<!-- Outstanding limitations or follow-up work. -->
