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

## Computation and Analysis

Four built-in rules support universal computation in their idealized settings,
with suitable encodings and enough space. Finite grids are bounded
approximations, not demonstrations of arbitrary computation:

| System | Why it is universal | How to explore it |
|--------|--------------------|-------------------|
| Elementary 1D, rule 110 | Cook (2004) proved rule 110 simulates a universal Turing machine | `--rule W110`, or pick Elementary 1D and set rule 110 |
| Conway's Game of Life | Logic gates, counters and a universal machine have been built from gliders | Draw gates or import RLE from LifeWiki |
| Wireworld | Designed as an electronic-logic CA; gate libraries exist | The four states map directly onto wires, heads and tails |
| Langton's Ant | Supports universal computation with suitable encoded configurations | Explore trajectories; the familiar empty-plane highway is not a universal-machine encoding |

Rule 110 is a compact rule to explore: one binary row, three neighbours and an
8-bit rule number. [Cook's proof](https://www.complex-systems.com/abstracts/v15_i01_a01/)
establishes universality; a single-cell cone does not reproduce that encoding.
`tessera --rule W110 --width 160 --height 80 --steps 79 --analyze` prints
measurements of the newest row, while the GUI draws the space-time history.

### Measuring what you see

`--analyze` and the **Statistics** card measure active cells. In Elementary mode
this means the newest row, excluding diagram history; its bounds use y = 0.

- **Entropy** (`bits/cell`) — Shannon state-frequency entropy. A balanced
  checkerboard and balanced random binary grid both score one bit: this is not
  spatial complexity or a chaos classifier. A completely full binary grid scores
  zero, just like an empty one.
- **Bounds** — the bounding box of nonzero active cells.
- **Cycle** — exact equality of evolution states, including ant position and
  heading, is checked after hash matches. Generation zero is observed. Retention
  is bounded to 250,000 entries and 32 MiB of state payloads, plus entry overhead;
  "not observed" does not mean aperiodic. Finite deterministic systems eventually
  repeat, but that repeat may lie outside the retained window or run duration.
  The first retained occurrence is an upper bound on the transient when earlier
  states were discarded, not a claim about an unobserved part of the run.
- **Damage spreading** — `--divergence N` copies the configured initial state
  before `--steps`, changes one active cell, and prints every elapsed step
  including zero: distance, normalized damage fraction and source metadata.
  `ln(final distance) / N` is a descriptive finite-time log separation, not a
  rigorous Lyapunov exponent or proof of chaos. Extinction makes it undefined;
  one dying perturbation does not establish stability of the rule.

```bash
# Time series a scientist can plot
tessera --rule W110 --width 200 --height 100 --steps 99 \
    --analysis-csv rule110.csv --analyze

# Damage spreading for one initial state and one perturbation
tessera --pattern "Random Soup" --steps 0 --divergence 100 --seed 7

# All 256 elementary rules: measured outcomes, not inferred Wolfram classes
tessera --sweep-elementary --width 128 --height 96 --steps 95 \
    --analysis-csv elementary-sweep.csv
```

```bash
# Is the difference between two rules bigger than run-to-run noise?
tessera --replicates 20 --steps 200 --seed 1 --analysis-csv replicates.csv
```

The sweep uses a single-cell seed and reports fixed points, detected periods or
no observed repeat. Outcomes depend on width, boundary and observation duration.
Rules 30, 90 and 110 are useful comparisons, but state-frequency entropy alone
cannot assign a Wolfram class. All finite-grid runs eventually repeat.

Single runs are anecdotes. `--replicates N` runs the same configuration over `N`
seeds and reports the mean and standard deviation of population and entropy, plus
how many cycles were observed and with which periods. The reported standard
deviation divides by N; it is a description of these runs, not a confidence
interval or significance test. Replicates run one at a time to bound memory.

Time series, sweeps and replicates share a CSV schema: measurements, cycle
status, mode, rule, boundary, dimensions, initialization, seed, application
version and `metric_scope=active_cells`. Unknown periods are blank, not zero.
Time-series files contain N+1 samples for N steps. Random soups always report
their seed, including automatically generated seeds. Damage CSV uses a separate
shared GUI/CLI schema with the initial generation, snapshot hash, perturbation
coordinates and evolution settings; save the source state to replay GUI experiments.

Sweeps and replicates require positive `--steps`; divergence requires a positive
count. Incompatible flags are rejected instead of ignored: sweeps accept only
geometry, boundary, steps and CSV output; replicates additionally accept mode,
rule, seed and randomize, but not a pattern, divergence or media exports.
Langton's Ant has no randomized initializer, so randomization/replicates are
rejected for that mode. Invalid dimensions and export settings are errors rather
than silently clamped. Closed stdout pipes are harmless; other output failures
produce a nonzero exit status.

The GUI's damage experiment operates on independent copies, so editing or
playing the working simulation cannot contaminate its results. Stop or close the
Analysis window to cancel; partial observations remain available. Sweeps also
advance in short slices and can be stopped without blocking on all 256 rules.
