# Known Limitations

These are intentional, documented boundaries rather than silent surprises.

- **Finite grids** — all runs are bounded; a small grid is an approximation,
  not a demonstration of arbitrary computation.
- **Cycle detection window** — retention is capped at 250,000 entries / 32 MiB;
  "not observed" means no repeat was retained.
- **Entropy** — Shannon state-frequency entropy only; it is not spatial
  complexity or a chaos classifier.
- **Damage spreading** — a descriptive finite-time separation, not a Lyapunov
  exponent.
- **Export caps** — images are capped at 64 megapixels; GIF frames at 256 MiB.
- **Wireworld gates** — the diode/AND/OR gate library is not yet implemented;
  `Clock` and `Junction` are verified, the rest is future work.
- **GPU backend** — `wgpu` compute stepping is on the roadmap, not shipped.
- **Plugin loading** — runtime loading of custom automata is on the roadmap.
- **Video export** — MP4/WebM export is on the roadmap; GIF is supported.
- **Experiment GUI** — experiment save/load/rerun is CLI-only today; the GUI
  saves/loads `.tessera` state files.
- **Packaging** — Arch inputs are prepared but unvalidated; macOS and Windows
  packages are not yet built.
- **Notarization** — no macOS notarization is claimed; unnotarized builds
  require the documented Gatekeeper override.
- **Browser preview** — an experimental WebAssembly build with three validated
  modes (Conway, Langton&rsquo;s Ant, Wireworld), grids bounded to 16&ndash;128
  cells per side, serial stepping, and at most 32 generations per animation
  frame. Painting, custom rules, RLE import/export, analysis, persistence,
  timeline and the other automata are omitted; see
  [browser preview](browser-preview.md).

See [roadmap in README](../README.md#roadmap).
