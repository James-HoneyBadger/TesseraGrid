# Scientific Methodology

All metrics are computed over **active cells**. In Elementary 1D mode this
means the newest row only, excluding space-time history.

## Definitions

- **Population** — the number of non-zero active cells.
- **Density** — population divided by the active-cell count.
- **Entropy** — Shannon entropy of the state distribution, in bits per cell.
  A balanced two-state grid scores 1.0; a uniform grid scores 0.0. This is
  state-frequency entropy, **not** spatial complexity, intelligence or a chaos
  measure.
- **Bounds** — the inclusive bounding box of non-zero active cells.
- **Hamming distance** — the number of cells that differ between two buffers;
  unmatched lengths count as differences.
- **Damage spreading** — `--divergence N` copies the configured initial state,
  changes one active cell, and reports distance and normalized fraction at every
  elapsed step including zero. `ln(final distance) / N` is a descriptive
  finite-time log separation, not a Lyapunov exponent or proof of chaos.
- **Configuration comparison** — the Analysis panel runs the current grid under
  an alternate rule or boundary in lockstep and reports population, entropy and
  Hamming distance per generation. Hamming distance is only reported when both
  sides use the same state set and dimensions; otherwise it is suppressed.
- **Cycle** — exact equality of evolution states (including auxiliary state)
  verified after a hash match. Generation zero is observed. Retention is bounded
  to 250,000 entries and 32 MiB of state payloads; "not observed" means no
  repeat was retained, not that the system is aperiodic. Every finite
  deterministic CA must eventually repeat.

## Replication

`--replicates N` repeats a randomized run over `N` seeds and reports mean and
population standard deviation of population and entropy, plus the distribution
of cycle periods. The standard deviation divides by N; it describes these runs,
it is not a confidence interval or significance test.

## What the numbers do not mean

- Entropy does not classify Wolfram rules, measure intelligence, complexity or
  computational universality.
- A single run is an anecdote; replicates and sweeps exist precisely so one run
  is not mistaken for evidence.
- Sweep outcomes depend on width, boundary and observation duration.

The GUI and the CLI share one engine and one set of definitions, so a number
means the same thing everywhere it is reported.
