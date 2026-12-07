# An Introduction to Cellular Automata with Tessera Grid

A guide for students, educators, hobbyists and independent researchers. Every
exercise runs entirely offline in Tessera Grid; no account, network or external
AI is involved.

## What is a cellular automaton?

A cellular automaton (CA) is a grid of cells where each cell holds one of a
small set of states. Time advances in discrete *generations*: every cell looks
at its neighbours and applies the same local rule to decide its next state.

Three ingredients define a CA:

1. **The grid** — usually a square lattice (Tessera Grid also supports
   hexagonal and one-dimensional diagrams).
2. **The neighbourhood** — which nearby cells a rule examines. Conway's Life
   uses the eight surrounding cells (the Moore neighbourhood); elementary rules
   use a cell and its two horizontal neighbours.
3. **The rule** — a function from a cell's neighbourhood to its next state.
   The same rule is applied everywhere, every generation.

## Rules and neighbourhoods

A rule is *local*: no cell can see beyond its neighbourhood. That locality is
exactly what makes CAs interesting — simple, local rules can produce global
patterns that look designed.

- Conway's Game of Life (`B3/S23`): a live cell survives with 2 or 3 live
  neighbours; a dead cell is born with exactly 3. Everything else dies.
- HighLife (`B36/S23`) adds birth on 6 neighbours, which lets a small pattern
  copy itself.
- Elementary automata use one row, three neighbours and an 8-bit rule number;
  Wolfram's rule 110 is one of the simplest systems known to be Turing complete.

## Boundary conditions

A finite grid has edges, and a rule must say what happens there:

- **Wrap** joins opposite edges into a torus.
- **Fixed** treats everything outside as dead.
- **Reflect** mirrors the interior at the edge.

The same rule can behave very differently under each boundary, so a scientific
description of a run always states the boundary condition.

## Emergence

Emergence is the appearance of large-scale structure that is not written into
the rule. No instruction in Conway's rules says "form a glider"; gliders,
oscillators and guns are *consequences* of the rule. That gap between local
rules and global behaviour is the heart of the subject.

## Stable configurations

- **Still life** — a pattern that never changes (e.g. the Block).
- **Oscillator** — a pattern that cycles through states and returns (e.g. the
  Blinker, period 2).
- **Spaceship** — a pattern that translates itself across the grid (e.g. the
  Glider).

## Elementary cellular automata

Stephen Wolfram studied 256 rules on a one-dimensional binary grid where the
next state of a cell depends on it and its two neighbours. The Wolfram code is
just the rule's output column read as an 8-bit number. Rule 30 looks chaotic,
rule 90 makes nested triangles, and rule 110 is Turing complete. Tessera Grid
draws these as space-time diagrams and can sweep all 256 rules.

## Computational universality

A system is *computationally universal* if it can simulate any computation,
given the right encoding and enough space. Conway's Life, Wireworld and
elementary rule 110 are all universal in this idealized sense. Universality is
a statement about what a system *could* compute with a suitable encoding — it
is not a claim that any particular finite pattern is "intelligent", "conscious"
or complex. A small finite grid is a bounded approximation, not a universal
machine.

## Experimental reproducibility

A run is reproducible when the same configuration produces the same sequence of
states. Tessera Grid makes this concrete:

- Random soups take an explicit seed; the same seed gives the same soup.
- `--save-experiment` writes a versioned definition (automaton, rule, geometry,
  boundary, seed, exact starting state and step count) that `--experiment`
  re-runs bit-for-bit on the same build.
- Cycle detection, entropy, bounds and population are reported with their
  definitions, so a number is never a bare claim.

Across *different software versions*, results may change if the engine changes;
the definition records the version that wrote it.

## Limits of interpretation

- **Entropy** here is Shannon entropy of the *state distribution* (bits per
  cell). It is not spatial complexity, and it is not intelligence.
- **Cycle detection** is exact within a bounded memory window; "no cycle
  observed" means none was retained, not that the system is aperiodic. Every
  finite deterministic CA must eventually repeat.
- **Damage spreading** measures how a one-cell perturbation grows over a finite
  time. It is a descriptive finite-time number, not a proof of chaos.
- A single run is an anecdote; `--replicates` reports mean and spread over many
  seeds.

## Exercises

Open **Help → Guided exercises** in Tessera Grid for seven ready-to-run
starting points, or drive them from the CLI:

```bash
# A still life
tessera --pattern "Block" --steps 2 --stats

# An oscillator
tessera --pattern "Blinker" --steps 4 --analyze

# A Methuselah (R-pentomino settles after 1103 generations)
tessera --pattern "R-Pentomino" --steps 200 --stats

# Elementary rules as space-time diagrams
tessera --rule W30 --width 160 --height 80 --steps 79 --analyze
tessera --rule W90 --width 160 --height 80 --steps 79 --analyze

# Compare boundary conditions on a glider
tessera --pattern "Glider" --boundary fixed --steps 30 --stats
tessera --pattern "Glider" --boundary wrap  --steps 30 --stats

# A HighLife replicator
tessera --mode "High Life" --pattern "Replicator" --steps 48 --stats

# A Wireworld clock (one circulating electron)
tessera --mode "Wireworld" --pattern "Clock" --steps 64 --stats
```

For each one, ask: what is stable, what oscillates, what moves, and what changes
when the boundary condition changes?
