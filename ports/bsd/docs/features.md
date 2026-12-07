# Feature Reference

- **11 automata** — Conway, High Life, Hexagonal Life, Elementary 1D (all 256
  Wolfram rules), Immigration, Rainbow, Langton's Ant, Wireworld, Brian's Brain,
  Generations, and any custom B/S rule.
- **Direct manipulation** — paint with a 1–8 cell brush, interpolated strokes,
  right-click erase, region select/copy/cut/paste, wheel zoom, middle-drag pan.
- **Pattern gallery** — searchable list of every pattern for the current mode,
  with thumbnails and descriptions for the Conway set, plus `Empty` and seeded
  `Randomize` in every mode.
- **Custom rules** — type strings such as `B36/S23` or `B2/S`; the rule is
  applied on every keystroke, and unparseable text keeps the last valid rule
  instead of substituting a default. Neighbour counts above 8 are rejected.
- **Boundary modes** — wrap (toroidal), fixed (dead edges), reflect (mirror).
  Modes that ignore boundaries show the control disabled.
- **Isometric 3-D view** — height-mapped blocks with adjustable block height.
- **Aging overlay** — colour long-lived cells by age.
- **RLE** — import from and copy to the clipboard; exports carry the correct
  per-mode rule header and multi-state letters.
- **Export** — PNG snapshot or animated GIF (frames buffered to a 256 MB budget).
- **Timeline scrubbing** — step back through the last 512 generations (64 MB
  budget) and fork history by playing on from an earlier frame.
- **Pattern editor** — draw a draft pattern on a 16–48 cell canvas, rotate, flip
  or invert it, then stamp it into the grid or copy it as RLE.
- **Guided exercises** — seven reproducible starting points (still lives,
  oscillators, boundary comparisons, Methuselahs, elementary rules, HighLife
  replicators and a Wireworld clock) with explanations and what to watch for.
- **Pattern library** — save the current grid under a name, then load or delete
  it later; the library is a local JSON file next to the configuration, so it
  never leaves the machine.
- **Undo / redo** — 100 snapshots (capped at 128 MB) covering every edit,
  including generation and the ant's position.
- **Live statistics** — population chart with axes, peak/min/average, entropy,
  bounding box, cycle period, and CSV export.
- **Analysis panel** — isolated damage-spreading experiments (two copies one cell
  apart, plotted from generation zero), cancellable, incremental sweeps of all
  256 elementary rules, and a comparison workspace that runs the current grid
  under an alternate rule or boundary in lockstep, reporting population, entropy
  and Hamming distance side by side. None of these change the working grid.
- **Universal computation** — Rule 110 (Turing complete), plus the Game of Life,
  Wireworld (with a circulating-signal clock) and Langton's Ant, with the tooling
  to study them: seeded runs, cycle detection, parameter sweeps and
  sensitivity-to-perturbation experiments.
- **Session state** — version-3 `.tessera` JSON stores cells, auxiliary state,
  rules and boundary conditions for reproducible continuation. Legacy files use
  default settings with an explicit warning; UI preferences persist separately.
- **Multi-threaded stepping** — neighbour counting and cell updates run on all
  cores via Rayon.
- **Headless CLI** — drive the same engine from scripts and CI.
- **Simplified workspace** — hide the Statistics and Export cards with one
  toggle, leaving a focused Configure/Simulate view; re-enable them any time.
- **Interface scaling** — enlarge or shrink the whole UI from 75% to 200%,
  persisted across restarts, for high-DPI displays and low-vision users.
- **9 color themes** — Contemporary Classic (default), Dark, Light, Nord,
  Solarized Dark, Gruvbox, Dracula, High Contrast, and Paper.
- **Cross-platform** — Linux, macOS, and Windows.

## Screenshots

| Main window | Isometric 3-D |
|-------------|---------------|
| ![Main window](screenshots/main-window.png) | ![Isometric view](screenshots/isometric-3d.png) |

| Pattern gallery | Statistics |
|-----------------|------------|
| ![Pattern gallery](screenshots/pattern-gallery.png) | ![Population chart](screenshots/statistics.png) |

![Keyboard shortcuts](screenshots/shortcuts.png)

![Themes](screenshots/themes.png)

*Contemporary Classic, Dark, Light, Nord, Solarized Dark, Gruvbox, Dracula, High Contrast and Paper.*

## Supported Automata

| Mode | Rule | Boundary control |
|------|------|------------------|
| Conway's Game of Life | `B3/S23` | wrap / fixed / reflect |
| High Life | `B36/S23` | wrap / fixed / reflect |
| Hexagonal Life | `B2/S34H` (odd-r hex) | ignored (always wraps) |
| Elementary 1D | `W0`–`W255` (Wolfram code) | wrap / fixed / reflect |
| Immigration Game | three-colour Life; newborns take the majority colour | wrap / fixed / reflect |
| Rainbow Game | six-colour Life; newborns blend the average colour | wrap / fixed / reflect |
| Langton's Ant | `LangtonsAnt` | ignored (always wraps) |
| Wireworld | `WireWorld` | wrap / fixed / reflect |
| Brian's Brain | `Brian'sBrain` | wrap / fixed / reflect |
| Generations | `B3/S23/C8` | wrap / fixed / reflect |
| Custom Rules | any `B…/S…` | wrap / fixed / reflect |
