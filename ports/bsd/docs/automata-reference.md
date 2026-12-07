# Automata Reference

| Mode | Rule | States | Boundary |
|---|---|---|---|
| Conway's Game of Life | `B3/S23` | 2 | wrap / fixed / reflect |
| High Life | `B36/S23` | 2 | wrap / fixed / reflect |
| Hexagonal Life | `B2/S34H` (odd-r hex) | 2 | always wraps |
| Elementary 1D | `W0`–`W255` | 2 | wrap / fixed / reflect |
| Immigration Game | three-colour Life | 4 | wrap / fixed / reflect |
| Rainbow Game | six-colour Life | 7 | wrap / fixed / reflect |
| Langton's Ant | `LangtonsAnt` | 2 (+ marker) | always wraps |
| Wireworld | `WireWorld` | 4 | wrap / fixed / reflect |
| Brian's Brain | `Brian'sBrain` | 3 | wrap / fixed / reflect |
| Generations | `B3/S23/C8` | 9 | wrap / fixed / reflect |
| Custom Rules | any `B…/S…` | 2 | wrap / fixed / reflect |

## Conway's Game of Life

`B3/S23` on the eight-neighbour Moore neighbourhood. Universality has been
demonstrated through explicit gate, counter and universal-machine constructions
from gliders.

## HighLife

`B36/S23`; birth on six neighbours enables the replicator.

## Hexagonal Life

`B2/S34` on a hex (odd-r) neighbourhood. The neighbour-counting pass uses the
same engine but a six-neighbour window.

## Elementary 1D

All 256 Wolfram rules as a space-time diagram. Only the newest row is active
state; older rows are history. Rule 110 is Turing complete (Cook, 2004).

## Immigration and Rainbow

Multi-state Life variants: newborns inherit the majority colour (Immigration)
or blend the average colour (Rainbow). The underlying rule is Life; colour is
auxiliary state carried in the cell value.

## Langton's Ant

A single ant flips cells and turns according to the flipped state. The ant is a
render-only marker — saved files and undo snapshots carry its position and
heading as auxiliary state, never as a cell.

## Wireworld

Four states (empty, conductor, electron head, electron tail) model electronic
logic. The built-in `Clock` and `Junction` patterns are verified by simulation
tests.

## Brian's Brain

Three states (off, firing, refractory) with a two-neighbour birth rule.

## Generations

A Life-like rule with a decaying "refractory" tail (`C8` = 8 decay states).

## Custom Rules

Any Life-like `B…/S…` rule, validated and applied on every keystroke; counts
above 8 are rejected.

## Wireworld devices

Two patterns are verified by simulation tests:

- **Clock** — a diamond ring of conductors with one electron. Exactly one head
  and one tail circulate forever, one cell per generation, returning to the
  starting state after `4 × radius` steps. Square corners would put a conductor
  diagonally next to the head and spawn a second signal, which is why the ring is
  a diamond.
- **Junction** — one stem wire meeting two diagonal branches. A pulse on the stem
  splits into both branches; a pulse on either branch reaches the stem. It needs
  at least 12×7 cells; smaller grids leave the pattern empty.

This junction is bidirectional. The requested diode/AND/OR library is not yet
implemented; future circuits need verified truth tables and pulse-timing tests.
