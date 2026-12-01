# Phase 05 — 7.0 optional GPU stepping (separate approval)

After recording release approval, prototype wgpu compute on one deterministic
mode and bounded grids. Keep CPU authoritative fallback. Compare exact state
for many generations and boundaries, odd dimensions, multiple patterns and
seeded cases; include readback and transfer overhead in benchmarks. Handle
adapter absence, device loss, resource limits and errors without data loss.
Do not promise all modes or browser GPU support. Expand only on evidence.
Default remains CPU until tested and justified. Document hardware and
driver-specific limitations and qualify a separate candidate.
