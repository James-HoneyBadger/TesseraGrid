# Phase 01 — baseline and browser engine

Audit existing changes and preserve uncommitted work. Run native cargo fmt,
cargo test --locked --all-targets and cargo clippy --locked --all-targets --
-D warnings from tessera-grid-rs. Record any pre-existing failures separately.
Run cargo check --locked --lib --target wasm32-unknown-unknown and a release
library build. Ensure target-specific dependencies and randomness work on WASM;
do not call filesystem, process, native clipboard or native dialogs in browser.
Use a serial engine path; no JS reimplementation of automata.

Add deterministic native/WASM parity tests for Conway, Langton and Wireworld:
canonical cells, auxiliary state, generation, several seeds/patterns and
boundary cases. Verify Langton marker stays out of canonical state. Exercise
grid and step bounds, malformed input, reset and repeated instantiation.
Only expose validated modes and patterns. Verify actual browser execution,
not just compilation. Keep native CLI behavior unchanged. No release bump yet.
