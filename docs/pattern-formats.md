# Pattern Formats

## RLE (Golly/LifeWiki)

Standard 2-state (`b`, `o`, `.`) plus the multi-state extension (`A`–`X` for
states 1–24). Import accepts optional comments and the `x = …, y = …, rule = …`
header. Import is bounded: a run may not exceed 1,000,000 cells and a document
is capped at 8,388,608 cells, so a hostile file cannot exhaust memory. Ignored
characters, malformed header fields and undersized declared dimensions are
reported as warnings without breaking valid imports. Export always writes the
active rule header and multi-state letters.

## `.tessera` state files

Versioned JSON storing the mode, rule, boundary, generation, dimensions, cell
buffer and automaton state outside the grid (ant position/heading, elementary
row). Only canonical cell states are written — render-only markers never reach
a file. Legacy `.lifegrid` files load with documented defaults and a warning;
newer files are rejected rather than reinterpreted.

## Experiment definitions

`--save-experiment` writes a versioned JSON definition (see
[experiments.md](experiments.md)) capturing the exact initial state as RLE plus
hex-encoded auxiliary state.

## Pattern library

The File-menu pattern library stores user patterns as a local JSON file
(`patterns.json`) next to the configuration, with the same RLE-plus-aux
encoding, so saved patterns survive restarts and never leave the machine.

## Conversion loss

Converting a multi-state automaton to 2-state RLE is lossy; Tessera Grid only
exports in the active automaton's own rule, and importing a multi-state RLE
into a 2-state mode clamps states to the mode maximum (reported, not silent).
