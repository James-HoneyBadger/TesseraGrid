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

## Detailed prerequisites

- **Rust 1.95 or newer** — the MSRV declared in `Cargo.toml` and required by
  egui 0.37. `rustup` installs it via [rust-toolchain.toml](../rust-toolchain.toml).
- A C linker (`gcc` or `clang`).
- A display server (X11 or Wayland) **only for the GUI**; the CLI is headless.
- Linux build libraries:

  ```bash
  sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev \
      libudev-dev libgl1-mesa-dev pkg-config build-essential
  ```

  macOS needs Xcode Command Line Tools; Windows needs the MSVC build tools.

## Detailed controls and file handling

### Mouse

| Action | Input |
|--------|-------|
| Paint | Left-click / drag (respects brush size and paint state) |
| Erase | Right-click / drag |
| Zoom | Mouse wheel (centred on the cursor) |
| Pan | Middle-click drag, or arrow keys |
| Select a region | Select tool, then left-drag |
| Clear selection | Right-click (Select tool) |

### Keyboard

`Ctrl` below is `Cmd` on macOS.

| Action | Shortcut |
|--------|----------|
| Play / pause | `Space` |
| Step one generation | `S` |
| Reset to selected pattern | `R` |
| Randomize (current seed) | `N` |
| Toggle grid lines | `G` |
| Cycle color theme | `T` |
| Zoom to fit | `F` or `Ctrl+0` |
| Toggle isometric 3-D | `V` |
| Zoom in / out | `+` / `-` |
| Undo | `Ctrl+Z` |
| Redo | `Ctrl+Y` or `Ctrl+Shift+Z` |
| Copy / cut / paste selection | `Ctrl+C` / `Ctrl+X` / `Ctrl+V` |
| Clear selected cells | `Delete` |
| Deselect | `Escape` |
| Close a dialog | `Escape` |
| Save / open state | `Ctrl+S` / `Ctrl+O` |
| Export PNG | `Ctrl+E` |
| Pattern editor | `Ctrl+P` |
| Shortcut reference | `H` or `F1` |

### Themes

Choose a theme from **View → Theme** or the sidebar **View** section, or press
`T` to cycle. The nine themes are Contemporary Classic (the default for new
installations — warm ivory surfaces, charcoal text and honey accents), Dark,
Light, Nord, Solarized Dark, Gruvbox, Dracula, High Contrast and Paper. Your
choice is saved, so an existing selection is never overwritten by the default.

### Custom rules

Choose **Custom Rules** and type B/S notation, for example:

- `B36/S23` — High Life
- `B2/S` — Seeds
- `B3/S23` — Conway's Game of Life

### Saving and exporting

- **State files** (`.tessera`) are versioned JSON containing the mode, rules,
  boundary conditions, generation, size, cell buffer, and automaton state that
  lives outside the grid (Langton's Ant position and heading). Only canonical
  cell states are written — render-only markers never reach a file. Legacy
  `.lifegrid` files use default evolution settings with a warning; invalid cell
  states or auxiliary data are rejected rather than silently repaired.
- **RLE** uses standard Golly/LifeWiki syntax and carries the active rule in the
  header (`B36/S23`, `B2/S34H`, `WireWorld`, …). Imported documents are bounded:
  a single run may not exceed 1,000,000 cells and a document is capped at
  8,388,608, so a compact hostile file cannot exhaust memory. Truncation is
  reported in the status bar.
- **State files** are validated before loading: a size outside 1–4096 per side,
  a cell count that disagrees with the declared size, or a file written by a
  newer build is reported as an error rather than allocated.
- **GIF** recording keeps the newest frames within a 256 MB budget so long runs
  cannot exhaust memory.
- **Image export** is capped at 64 megapixels. A 1000×1000 grid at 64 px per cell
  would need about 12 GB of pixels, so the export is refused with a message
  instead of aborting the process.
- **Configuration** is stored at:
  - Linux: `$XDG_CONFIG_HOME/tessera-grid/` or `~/.config/tessera-grid/`
  - macOS: `~/Library/Application Support/tessera-grid/`
  - Windows: `%APPDATA%\tessera-grid\`
  - Override the directory with `TESSERA_CONFIG_DIR` (`LIFEGRID_CONFIG_DIR` is
    still honoured). An existing LifeGrid config is imported automatically.
  - The active theme, panel width, view mode, brush size, interface scale and
    simplified/compact workspace choices are saved here.

### Migrating from LifeGrid

Tessera Grid is the renamed LifeGrid project:

- The command-line binary is now `tessera` (crate `tessera-grid`).
- On first launch, `~/.config/lifegrid/lifegrid_config.json` is imported into
  `~/.config/tessera-grid/config.json`; the old file is left untouched.
- Valid legacy `.lifegrid` grids can still be opened with default evolution
  settings; new saves use `.tessera`.
- `LIFEGRID_CONFIG_DIR` continues to work alongside `TESSERA_CONFIG_DIR`.
