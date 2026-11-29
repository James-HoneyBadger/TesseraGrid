# User Guide

## Quick start

```bash
git clone https://github.com/James-HoneyBadger/TesseraGrid.git
cd TesseraGrid
./run-simulation.sh            # build a release binary and open the GUI
```

Or work in the crate directly:

```bash
cd tessera-grid-rs
cargo run --release
cargo run --release -- --steps 250 --png growth.png --stats   # headless
```

## The canvas

- **Paint**: left-click/drag (respects brush size and paint state).
- **Erase**: right-click/drag.
- **Zoom**: mouse wheel, centred on the cursor.
- **Pan**: middle-drag or arrow keys.
- **Select**: choose the Select tool, then left-drag; copy/cut/paste with the
  usual shortcuts.

## Running and exploring

- `Space` plays/pauses; `S` steps one generation; `R` resets to the selected
  pattern; `N` randomizes with the current seed.
- The timeline scrubber under the canvas steps back through the recent past;
  stepping from a scrubbed position forks the history.
- The Statistics card shows population, entropy, bounds and cycle period.
- The Analysis menu runs damage-spreading, elementary-rule sweeps and a
  configuration comparison (same grid, alternate rule or boundary) without
  touching the working grid.

## Saving and exporting

- **State** (`Ctrl+S`/`Ctrl+O`): `.tessera` JSON with mode, rules, boundary and
  cells.
- **RLE**: copy to/from the clipboard via the File menu.
- **PNG/GIF**: File menu export, capped by the documented pixel and memory
  budgets.
- **Pattern library**: File → Save Pattern to Library… stores the current grid
  locally; File → Pattern Library… loads or deletes it.

## Workspace and themes

The View card (or View menu) switches themes, scales the interface, toggles the
simplified workspace, grid lines, rounded cells and aging. Themes are saved
with the rest of the configuration; new installs start on Contemporary Classic.

## Where settings live

- Linux: `$XDG_CONFIG_HOME/tessera-grid/` or `~/.config/tessera-grid/`
- macOS: `~/Library/Application Support/tessera-grid/`
- Windows: `%APPDATA%\tessera-grid\`

`TESSERA_CONFIG_DIR` (and legacy `LIFEGRID_CONFIG_DIR`) override the location.
