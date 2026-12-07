# Native Hurd version

This is the Rust 1.85 version of TesseraGrid for Hurd. It has no external Rust crates. The original 6.5.1 source is unchanged.

## Build and test

From this directory:

```sh
cargo test --locked --offline --features x11
cargo run --locked --offline --bin tesseragrid-hurd -- --steps 10
```

All 31 core/CLI tests (23 library, 8 CLI) pass on macOS using Rust 1.85.0 without the x11 feature. On Debian GNU/Hurd 13 (trixie) with `--features x11`, all 38 tests pass (23 library, 8 CLI, 7 X11 frontend logic). The Hurd compiler target is `i686-unknown-hurd-gnu`. See the [test notes](../docs/hurd-engineering/03-native-validation.md).

## Command line

```text
tesseragrid-hurd [STEPS] [OPTIONS]

  --steps N        Generations to simulate (default 10, max 100000)
  --width W        Grid width in cells (default 64)
  --height H       Grid height in cells (default 64)
  --rule R         Birth/survival rule, e.g. B3/S23, life, highlife, seeds, daynight
  --boundary MODE  wrap (default), fixed or reflect
  --seed N         Fill from a deterministic seed instead of the glider
  --density P      Live-cell percentage for --seed (default 30)
  --rle PATH       Import a two-state RLE pattern
  --export PATH    Write the final state as RLE
  --print          Print the final grid (# alive, . dead)
```

With no arguments, it runs a Conway glider on a 64x64 wrapping grid for 10 generations.

A few details worth knowing:

- The grid is limited to 4,194,304 cells and the step count to 100,000.
- The random seed uses SplitMix64, so the same seed and density work identically on 32-bit and 64-bit hosts.
- RLE import and export use the original two-state format. Multi-state tokens aren't supported. The `:T` rule suffix is ignored.
- Invalid RLE tokens, dimensions, run counts and trailing data are rejected rather than silently truncated.
- Reflect mode repeats the nearest edge cell, just as in the original version. A 1x1 grid therefore counts itself eight times.
- Empty patterns export as `x = 0, y = 0` and can't be imported as a grid.

## X11

You'll need libX11.so.6 and a working X server. No X11 development headers are needed.

```sh
cargo build --release --locked --offline --features x11 --bin tessera-x11
./target/release/tessera-x11
```

From a text console:

```sh
startx "$PWD/target/release/tessera-x11" -- :0 -nolisten tcp
```

An optional argument specifies the RLE filename (default `tessera.rle`). Saving won't overwrite an existing file.

| Key | Action |
| --- | --- |
| Space | Play/pause |
| N | Step |
| C / R | Clear / randomize |
| D / F | Slower / faster |
| Minus / plus | Zoom |
| Arrows / Enter | Move cell cursor / toggle cell |
| L / S | Load / save using editable RLE path |
| H | Adjust grid dimensions |
| U | Cycle six rules |
| B | Cycle wrap, fixed and reflect boundaries |
| G | Cycle Glider, Block, Blinker, Toad and R-pentomino |
| Q | Quit |

Left and right mouse buttons draw and erase cells. The default rule is Conway with wrapping boundaries.

The GUI was built and tried on Hurd on December 4, 2026. Keyboard controls and mouse editing worked, though the pointer under QEMU on Apple Silicon was erratic with relative PS/2 input. Loopback VNC helped, but there is still some lag.

Version 0.3.0 has a resizable viewport, bounded grid dimensions, and an unobtrusive keyboard cursor. Grid areas beyond the visible viewport remain clipped; panning and a graphical file browser are not implemented. This version doesn't have all the features of the original TesseraGrid.

Version 0.3.1 renders each frame into an offscreen Xlib pixmap at the window depth and presents it with a single XCopyArea, so the visible window is never cleared between paints. Backbuffer allocation is bounded, reallocated only on real size changes, freed on every exit path, and falls back to direct drawing only when the server cannot provide a pixmap.

Version 0.2.0 batches X11 rectangle drawing and no longer polls the pointer synchronously. The Debian package built and installed successfully; all 31 core and CLI tests passed.

Honey Badger Universe LLC
