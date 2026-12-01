# Refinement plan

Tessera Grid is a specialist, open-source cellular automata laboratory. Mass
appeal and star counts are not goals or release gates. Reduce barriers for
interested learners, researchers and hobbyists while preserving the native
scientific engine, reproducibility and offline operation.

## 6.6 candidate: access and presentation

- Build an experimental WebAssembly viewer from the same Rust simulation
  engine, initially with bounded single-threaded grids and no server.
- Qualify deterministic native/browser equivalence before claiming parity.
- Add browser-local import/export and settings only after bounded input and
  storage handling are tested. Native GUI and CLI remain supported.
- Deploy through GitHub Pages only after browser startup and interaction tests.
- Add actual engine-generated animations with source commands and version
  provenance; keep README download size small and provide static alternatives.
- Wireworld currently has Clock and Junction, not a verified logic-gate
  library. Do not advertise full logic gates or 3D simulation as shipped.

## 6.7 candidate: video export

Prototype deterministic frame sampling and bounded streaming MP4/WebM output.
Evaluate optional FFmpeg integration, codec portability, errors and atomic
output; do not introduce mandatory online services or a bundled opaque binary.
Test resolution, frame rate, frame count and cancellation.

## 7.0 candidate: optional GPU stepping

Prototype wgpu compute for selected modes with CPU fallback and bit-for-bit
state parity across supported rules and boundaries. Benchmark transfer overhead
and memory use at multiple grid sizes before enabling acceleration by default.

## Later

Multistate RLE authoring; runtime extensions only after a separate security and
compatibility review. Version numbers are provisional, not deadlines.
