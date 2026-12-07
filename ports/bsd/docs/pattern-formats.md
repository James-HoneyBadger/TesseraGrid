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
[experiments.md](experiments.md)) capturing the exact initial state. Schema v2
stores the cells as **exact-state RLE**: the document spans the full grid so
every cell keeps its absolute coordinate, and the header `x`/`y` must match the
grid dimensions. Schema v1 stored portable (cropped) RLE, so its spatial offset
was lost when it was written; those files still load with the documented
top-left placement.

## Pattern library

The File-menu pattern library stores user patterns as a local JSON file
(`patterns.json`) next to the configuration. New entries are written with the
same exact-state RLE-plus-aux encoding as schema-v2 experiments and carry a
`version` field; older entries without the field keep the legacy portable-RLE
behavior.

## Conversion loss

Converting a multi-state automaton to 2-state RLE is lossy; Tessera Grid only
exports in the active automaton's own rule, and importing a multi-state RLE
into a 2-state mode clamps states to the mode maximum (reported, not silent).

Exact-state RLE is not portable in the Golly/LifeWiki sense: it is written by
and for Tessera Grid to reproduce an exact simulation state, and it encodes
empty margins that a portable exporter would crop away. The clipboard and
`--rle` export continue to write portable, cropped RLE.
